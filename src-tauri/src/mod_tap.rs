//! Pure Rust Mod-Tap ステートマシン（Tapping Term / Permissive Hold / MOレイヤー対応）
//! Win32 API に依存しないため、cargo test で決定的に単体テスト可能。

use crate::config::{ActionType, AppLaunchConfig, MacroStep, Profile};
use crate::keycode::{parse_binding_action, ParsedAction, ParsedMacroStep};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// 出力アクション（OS層で SendInput / マクロ / アプリ起動へ変換）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputAction {
    KeyDown(u16),
    KeyUp(u16),
    TapCombo { modifiers: Vec<u16>, key: u16 },
    RunMacro(Vec<ParsedMacroStep>),
    LaunchApp { path: String, args: String },
}

/// パス末尾から拡張子（.exe / .lnk）を除いた短いアプリ表示名を取得する
fn extract_app_stem(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return "アプリ".to_string();
    }
    let file_name = trimmed.rsplit(['\\', '/']).next().unwrap_or(trimmed);
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".exe") || lower.ends_with(".lnk") {
        file_name[..file_name.len() - 4].to_string()
    } else {
        file_name.to_string()
    }
}

/// 種別に応じたUI表示ラベルを返す
fn format_action_label(
    action_type: ActionType,
    fallback_text: &str,
    macro_steps: &[MacroStep],
    app_cfg: Option<&AppLaunchConfig>,
    is_hold: bool,
) -> String {
    match action_type {
        ActionType::Macro => {
            if macro_steps.is_empty() {
                if is_hold {
                    "なし".to_string()
                } else {
                    "未設定".to_string()
                }
            } else {
                format!("マクロ ({}手順)", macro_steps.len())
            }
        }
        ActionType::LaunchApp => {
            let path = app_cfg.map(|c| c.path.trim()).unwrap_or("");
            if path.is_empty() {
                if is_hold {
                    "なし".to_string()
                } else {
                    "未設定".to_string()
                }
            } else {
                format!("起動: {}", extract_app_stem(path))
            }
        }
        ActionType::Shortcut => {
            if fallback_text.trim().is_empty() || fallback_text.eq_ignore_ascii_case("none") {
                if is_hold {
                    "なし".to_string()
                } else {
                    "未設定".to_string()
                }
            } else {
                fallback_text.to_string()
            }
        }
    }
}

/// UIライブフィードバック用イベント
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStateEvent {
    pub key_id: String,
    /// "holding" | "tap" | "hold" | "release"
    pub phase: String,
    pub action_label: String,
    pub duration_ms: u32,
    pub term_ms: u32,
    pub active_layer: u8,
    pub base_layer: u8,
}

/// エンジン処理結果
#[derive(Debug, Default)]
pub struct EngineOutput {
    pub actions: Vec<OutputAction>,
    pub ui_events: Vec<KeyStateEvent>,
    pub active_layer: u8,
    pub base_layer: u8,
}

/// 保留中またはアクティブな物理キー状態
#[derive(Debug, Clone)]
struct PendingKey {
    key_id: String,
    down_at: Instant,
    term_ms: u32,
    permissive_hold: bool,
    tap_label: String,
    tap_parsed: ParsedAction,
    hold_label: String,
    hold_parsed: ParsedAction,
    /// まだ Tap / Hold が確定していないか
    decided: bool,
    /// Hold として確定したか
    is_hold: bool,
    /// 押下中に別のキーが押されて離された（Permissive Hold判定用）
    other_key_tapped: bool,
    /// このキーによって一時的に切り替えたレイヤー
    activated_layer: Option<u8>,
    /// このキーによって押下状態にした修飾キーVK
    held_modifier: Option<u16>,
    /// Tap が即時確定したキーで、物理KeyUp時にKeyUpを送る場合
    immediate_combo_key: Option<u16>,
}

/// Mod-Tap エンジン本体
#[derive(Debug)]
pub struct ModTapEngine {
    base_layer: u8,
    /// 一時レイヤー（MO）のスタック（末尾が現在有効）
    mo_stack: Vec<(String, u8)>,
    /// 物理キーIDごとの状態（押下中のみ保持）
    pressed: HashMap<String, PendingKey>,
    /// 押下順を保持するキーIDリスト
    order: Vec<String>,
    /// 現在論理的に押下中の修飾キー集合
    held_modifiers: HashSet<u16>,
}

impl Default for ModTapEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ModTapEngine {
    pub fn new() -> Self {
        Self {
            base_layer: 0,
            mo_stack: Vec::new(),
            pressed: HashMap::new(),
            order: Vec::new(),
            held_modifiers: HashSet::new(),
        }
    }

    /// ベースレイヤーを設定する（UIからの切替時）
    pub fn set_base_layer(&mut self, layer: u8) {
        self.base_layer = layer.min(2);
    }

    /// 現在有効なレイヤー番号を返す
    pub fn active_layer(&self) -> u8 {
        self.mo_stack
            .last()
            .map(|(_, l)| *l)
            .unwrap_or(self.base_layer)
    }

    /// 指定キーがエンジン内で押下中（保留中または確定済み）か返す
    pub fn is_key_pressed(&self, key_id: &str) -> bool {
        self.pressed.contains_key(key_id)
    }

    /// 出力に確定後のレイヤー番号を全UIイベントへ反映する
    fn finalize_output(&self, mut out: EngineOutput) -> EngineOutput {
        let active = self.active_layer();
        let base = self.base_layer;
        out.active_layer = active;
        out.base_layer = base;
        for ev in &mut out.ui_events {
            ev.active_layer = active;
            ev.base_layer = base;
        }
        out
    }

    /// 物理キー押下イベント
    pub fn on_key_down(&mut self, key_id: &str, profile: &Profile, now: Instant) -> EngineOutput {
        let mut out = EngineOutput::default();

        // キーリピート（既に押下中の同じキー）は無視
        if self.pressed.contains_key(key_id) {
            return self.finalize_output(out);
        }

        let layer_idx = self.active_layer() as usize;
        let binding = profile
            .layers
            .get(layer_idx)
            .and_then(|l| l.keys.get(key_id));

        let Some(binding) = binding else {
            return self.finalize_output(out);
        };

        let tap_parsed = parse_binding_action(
            binding.tap_type,
            &binding.tap_action,
            &binding.tap_macro,
            binding.tap_app.as_ref(),
        );
        let hold_parsed = parse_binding_action(
            binding.hold_type,
            &binding.hold_action,
            &binding.hold_macro,
            binding.hold_app.as_ref(),
        );
        let term_ms = binding.tapping_term_ms;
        let tap_label = if binding.tap_label.trim().is_empty() {
            format_action_label(
                binding.tap_type,
                &binding.tap_action,
                &binding.tap_macro,
                binding.tap_app.as_ref(),
                false,
            )
        } else {
            binding.tap_label.clone()
        };
        let hold_label = format_action_label(
            binding.hold_type,
            &binding.hold_action,
            &binding.hold_macro,
            binding.hold_app.as_ref(),
            true,
        );

        // Holdが未設定の場合は遅延ゼロでTapを即時確定させる
        if hold_parsed == ParsedAction::None {
            let mut immediate_combo_key = None;
            match &tap_parsed {
                ParsedAction::LayerCycle => {
                    self.base_layer = (self.base_layer + 1) % 3;
                }
                ParsedAction::LayerToggle(target) | ParsedAction::LayerMomentary(target) => {
                    self.base_layer = (*target).min(2);
                }
                ParsedAction::Modifier(vk) => {
                    if self.held_modifiers.insert(*vk) {
                        out.actions.push(OutputAction::KeyDown(*vk));
                    }
                }
                ParsedAction::KeyCombo { modifiers, key } => {
                    if modifiers.is_empty() {
                        out.actions.push(OutputAction::KeyDown(*key));
                        immediate_combo_key = Some(*key);
                    } else {
                        out.actions.push(OutputAction::TapCombo {
                            modifiers: modifiers.clone(),
                            key: *key,
                        });
                    }
                }
                ParsedAction::Macro(steps) => {
                    out.actions.push(OutputAction::RunMacro(steps.clone()));
                }
                ParsedAction::LaunchApp { path, args } => {
                    out.actions.push(OutputAction::LaunchApp {
                        path: path.clone(),
                        args: args.clone(),
                    });
                }
                ParsedAction::None => {}
            }

            out.ui_events.push(KeyStateEvent {
                key_id: key_id.to_string(),
                phase: "tap".to_string(),
                action_label: tap_label.clone(),
                duration_ms: 0,
                term_ms,
                active_layer: 0,
                base_layer: 0,
            });

            self.pressed.insert(
                key_id.to_string(),
                PendingKey {
                    key_id: key_id.to_string(),
                    down_at: now,
                    term_ms,
                    permissive_hold: binding.permissive_hold,
                    tap_label,
                    tap_parsed,
                    hold_label,
                    hold_parsed,
                    decided: true,
                    is_hold: false,
                    other_key_tapped: false,
                    activated_layer: None,
                    held_modifier: None,
                    immediate_combo_key,
                },
            );
            self.order.push(key_id.to_string());
            return self.finalize_output(out);
        }

        // Hold設定がある場合は保留状態にしてタイマー開始
        self.pressed.insert(
            key_id.to_string(),
            PendingKey {
                key_id: key_id.to_string(),
                down_at: now,
                term_ms,
                permissive_hold: binding.permissive_hold,
                tap_label: tap_label.clone(),
                tap_parsed,
                hold_label,
                hold_parsed,
                decided: false,
                is_hold: false,
                other_key_tapped: false,
                activated_layer: None,
                held_modifier: None,
                immediate_combo_key: None,
            },
        );
        self.order.push(key_id.to_string());

        out.ui_events.push(KeyStateEvent {
            key_id: key_id.to_string(),
            phase: "holding".to_string(),
            action_label: tap_label,
            duration_ms: 0,
            term_ms,
            active_layer: 0,
            base_layer: 0,
        });
        self.finalize_output(out)
    }

    /// 物理キー解放イベント
    pub fn on_key_up(&mut self, key_id: &str, now: Instant) -> EngineOutput {
        let mut out = EngineOutput::default();

        // まず先行している未確定キーに対して Permissive Hold 昇格をチェック
        let prior_candidates: Vec<String> = self
            .order
            .iter()
            .take_while(|id| id.as_str() != key_id)
            .cloned()
            .collect();

        let Some(mut state) = self.pressed.remove(key_id) else {
            return self.finalize_output(out);
        };
        self.order.retain(|id| id != key_id);

        // 別キーが押下中に解放されたら、先行する未確定キーのうち permissive_hold=true を即Hold昇格
        for prior_id in prior_candidates {
            if let Some(prior) = self.pressed.get_mut(&prior_id) {
                if !prior.decided && prior.permissive_hold {
                    prior.other_key_tapped = true;
                    Self::activate_hold(
                        prior,
                        &mut self.base_layer,
                        &mut self.mo_stack,
                        &mut self.held_modifiers,
                        &mut out,
                        now,
                    );
                }
            }
        }

        let elapsed = now.saturating_duration_since(state.down_at).as_millis() as u32;

        if !state.decided {
            // Tapping Term 以内の解放 → Tap 発火
            if elapsed >= state.term_ms {
                Self::activate_hold(
                    &mut state,
                    &mut self.base_layer,
                    &mut self.mo_stack,
                    &mut self.held_modifiers,
                    &mut out,
                    now,
                );
                Self::deactivate_hold(
                    &state,
                    &mut self.mo_stack,
                    &mut self.held_modifiers,
                    &mut out,
                );
            } else {
                state.decided = true;
                state.is_hold = false;
                match &state.tap_parsed {
                    ParsedAction::LayerCycle => {
                        self.base_layer = (self.base_layer + 1) % 3;
                    }
                    ParsedAction::LayerToggle(target) | ParsedAction::LayerMomentary(target) => {
                        self.base_layer = (*target).min(2);
                    }
                    ParsedAction::Modifier(vk) => {
                        out.actions.push(OutputAction::TapCombo {
                            modifiers: Vec::new(),
                            key: *vk,
                        });
                    }
                    ParsedAction::KeyCombo { modifiers, key } => {
                        out.actions.push(OutputAction::TapCombo {
                            modifiers: modifiers.clone(),
                            key: *key,
                        });
                    }
                    ParsedAction::Macro(steps) => {
                        out.actions.push(OutputAction::RunMacro(steps.clone()));
                    }
                    ParsedAction::LaunchApp { path, args } => {
                        out.actions.push(OutputAction::LaunchApp {
                            path: path.clone(),
                            args: args.clone(),
                        });
                    }
                    ParsedAction::None => {}
                }
                out.ui_events.push(KeyStateEvent {
                    key_id: state.key_id.clone(),
                    phase: "tap".to_string(),
                    action_label: state.tap_label.clone(),
                    duration_ms: elapsed,
                    term_ms: state.term_ms,
                    active_layer: 0,
                    base_layer: 0,
                });
            }
        } else if state.is_hold {
            Self::deactivate_hold(
                &state,
                &mut self.mo_stack,
                &mut self.held_modifiers,
                &mut out,
            );
            out.ui_events.push(KeyStateEvent {
                key_id: state.key_id.clone(),
                phase: "release".to_string(),
                action_label: state.hold_label.clone(),
                duration_ms: elapsed,
                term_ms: state.term_ms,
                active_layer: 0,
                base_layer: 0,
            });
        } else {
            // 即時確定キーの解放
            if let Some(vk) = state.immediate_combo_key {
                out.actions.push(OutputAction::KeyUp(vk));
            } else if let ParsedAction::Modifier(vk) = state.tap_parsed {
                if self.held_modifiers.remove(&vk) {
                    out.actions.push(OutputAction::KeyUp(vk));
                }
            }
            out.ui_events.push(KeyStateEvent {
                key_id: state.key_id.clone(),
                phase: "release".to_string(),
                action_label: state.tap_label.clone(),
                duration_ms: elapsed,
                term_ms: state.term_ms,
                active_layer: 0,
                base_layer: 0,
            });
        }

        self.finalize_output(out)
    }

    /// 定期ティック（Tapping Term 到達で未確定キーを Hold 昇格）
    pub fn on_tick(&mut self, now: Instant) -> EngineOutput {
        let mut out = EngineOutput::default();
        let ids: Vec<String> = self.order.clone();
        for id in ids {
            if let Some(state) = self.pressed.get_mut(&id) {
                if !state.decided {
                    let elapsed = now.saturating_duration_since(state.down_at);
                    if elapsed >= Duration::from_millis(state.term_ms as u64) {
                        Self::activate_hold(
                            state,
                            &mut self.base_layer,
                            &mut self.mo_stack,
                            &mut self.held_modifiers,
                            &mut out,
                            now,
                        );
                    }
                }
            }
        }
        self.finalize_output(out)
    }

    /// 緊急停止・一時停止・終了時に全修飾キーを安全に解放する
    pub fn release_all(&mut self) -> EngineOutput {
        let mut out = EngineOutput::default();
        for vk in self.held_modifiers.drain() {
            out.actions.push(OutputAction::KeyUp(vk));
        }
        for (_, state) in self.pressed.drain() {
            if let Some(vk) = state.immediate_combo_key {
                out.actions.push(OutputAction::KeyUp(vk));
            }
            out.ui_events.push(KeyStateEvent {
                key_id: state.key_id,
                phase: "release".to_string(),
                action_label: String::new(),
                duration_ms: 0,
                term_ms: state.term_ms,
                active_layer: 0,
                base_layer: 0,
            });
        }
        self.order.clear();
        self.mo_stack.clear();
        self.finalize_output(out)
    }

    fn activate_hold(
        state: &mut PendingKey,
        base_layer: &mut u8,
        mo_stack: &mut Vec<(String, u8)>,
        held_modifiers: &mut HashSet<u16>,
        out: &mut EngineOutput,
        now: Instant,
    ) {
        if state.decided {
            return;
        }
        state.decided = true;
        state.is_hold = true;
        let elapsed = now.saturating_duration_since(state.down_at).as_millis() as u32;

        match &state.hold_parsed {
            ParsedAction::LayerCycle => {
                *base_layer = (*base_layer + 1) % 3;
            }
            ParsedAction::LayerToggle(target) => {
                *base_layer = (*target).min(2);
            }
            ParsedAction::LayerMomentary(target) => {
                let layer = (*target).min(2);
                mo_stack.push((state.key_id.clone(), layer));
                state.activated_layer = Some(layer);
            }
            ParsedAction::Modifier(vk) => {
                if held_modifiers.insert(*vk) {
                    out.actions.push(OutputAction::KeyDown(*vk));
                }
                state.held_modifier = Some(*vk);
            }
            ParsedAction::KeyCombo { modifiers, key } => {
                out.actions.push(OutputAction::TapCombo {
                    modifiers: modifiers.clone(),
                    key: *key,
                });
            }
            ParsedAction::Macro(steps) => {
                out.actions.push(OutputAction::RunMacro(steps.clone()));
            }
            ParsedAction::LaunchApp { path, args } => {
                out.actions.push(OutputAction::LaunchApp {
                    path: path.clone(),
                    args: args.clone(),
                });
            }
            ParsedAction::None => {}
        }

        out.ui_events.push(KeyStateEvent {
            key_id: state.key_id.clone(),
            phase: "hold".to_string(),
            action_label: state.hold_label.clone(),
            duration_ms: elapsed,
            term_ms: state.term_ms,
            active_layer: 0,
            base_layer: 0,
        });
    }

    fn deactivate_hold(
        state: &PendingKey,
        mo_stack: &mut Vec<(String, u8)>,
        held_modifiers: &mut HashSet<u16>,
        out: &mut EngineOutput,
    ) {
        if state.activated_layer.is_some() {
            mo_stack.retain(|(id, _)| id != &state.key_id);
        }
        if let Some(vk) = state.held_modifier {
            if held_modifiers.remove(&vk) {
                out.actions.push(OutputAction::KeyUp(vk));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AppConfig, KeyBinding};
    use crate::keycode::{VK_CONTROL, VK_SHIFT};

    fn test_profile() -> Profile {
        let mut p = AppConfig::default().profiles.remove(0);
        // 7: Tap=B, Hold=Ctrl, term=200ms, permissive=true
        p.layers[0].keys.insert(
            "7".into(),
            KeyBinding::new("B", "B", "Ctrl", 200, true),
        );
        // 8: Tap=P, Hold=None (即Tap)
        p.layers[0].keys.insert(
            "8".into(),
            KeyBinding::new("P", "P", "None", 200, true),
        );
        // 0: Tap=C, Hold=MO(1)
        p.layers[0].keys.insert(
            "0".into(),
            KeyBinding::new("C", "C", "MO(1)", 180, true),
        );
        // Layer1 の 4: Tap=Ctrl+A, Hold=None
        p.layers[1].keys.insert(
            "4".into(),
            KeyBinding::new("全選択", "Ctrl+A", "None", 200, true),
        );
        p
    }

    #[test]
    fn test_short_tap_fires_tap_combo() {
        let mut eng = ModTapEngine::new();
        let profile = test_profile();
        let t0 = Instant::now();

        let d = eng.on_key_down("7", &profile, t0);
        assert!(d.actions.is_empty());

        let u = eng.on_key_up("7", t0 + Duration::from_millis(90));
        assert_eq!(
            u.actions,
            vec![OutputAction::TapCombo {
                modifiers: vec![],
                key: b'B' as u16
            }]
        );
        assert_eq!(u.ui_events[0].phase, "tap");
    }

    #[test]
    fn test_hold_fires_on_tick_and_releases_on_up() {
        let mut eng = ModTapEngine::new();
        let profile = test_profile();
        let t0 = Instant::now();

        eng.on_key_down("7", &profile, t0);
        let tick = eng.on_tick(t0 + Duration::from_millis(210));
        assert_eq!(tick.actions, vec![OutputAction::KeyDown(VK_CONTROL)]);
        assert_eq!(tick.ui_events[0].phase, "hold");

        let up = eng.on_key_up("7", t0 + Duration::from_millis(300));
        assert_eq!(up.actions, vec![OutputAction::KeyUp(VK_CONTROL)]);
    }

    #[test]
    fn test_permissive_hold_promotes_prior_key() {
        let mut eng = ModTapEngine::new();
        let profile = test_profile();
        let t0 = Instant::now();

        // 7を押して200ms未満で8を押して離す → 7が即Ctrl Holdへ昇格する
        eng.on_key_down("7", &profile, t0);
        let d8 = eng.on_key_down("8", &profile, t0 + Duration::from_millis(40));
        assert_eq!(d8.actions, vec![OutputAction::KeyDown(b'P' as u16)]);

        let u8 = eng.on_key_up("8", t0 + Duration::from_millis(80));
        assert!(u8.actions.contains(&OutputAction::KeyDown(VK_CONTROL)));
        assert!(u8.actions.contains(&OutputAction::KeyUp(b'P' as u16)));

        let u7 = eng.on_key_up("7", t0 + Duration::from_millis(120));
        assert_eq!(u7.actions, vec![OutputAction::KeyUp(VK_CONTROL)]);
    }

    #[test]
    fn test_no_hold_fires_immediately() {
        let mut eng = ModTapEngine::new();
        let profile = test_profile();
        let t0 = Instant::now();

        let d = eng.on_key_down("8", &profile, t0);
        assert_eq!(d.actions, vec![OutputAction::KeyDown(b'P' as u16)]);
        let u = eng.on_key_up("8", t0 + Duration::from_millis(30));
        assert_eq!(u.actions, vec![OutputAction::KeyUp(b'P' as u16)]);
    }

    #[test]
    fn test_momentary_layer_mo_switches_and_restores() {
        let mut eng = ModTapEngine::new();
        let profile = test_profile();
        let t0 = Instant::now();

        eng.on_key_down("0", &profile, t0);
        let tick = eng.on_tick(t0 + Duration::from_millis(200));
        assert_eq!(tick.active_layer, 1);

        // Layer 1 のキー 4（Ctrl+A）を押す
        let d4 = eng.on_key_down("4", &profile, t0 + Duration::from_millis(220));
        assert_eq!(
            d4.actions,
            vec![OutputAction::TapCombo {
                modifiers: vec![VK_CONTROL],
                key: b'A' as u16
            }]
        );
        eng.on_key_up("4", t0 + Duration::from_millis(250));

        // 0 を離すと Layer 0 へ復帰
        let u0 = eng.on_key_up("0", t0 + Duration::from_millis(300));
        assert_eq!(u0.active_layer, 0);
    }

    #[test]
    fn test_release_all_clears_modifiers() {
        let mut eng = ModTapEngine::new();
        let mut profile = test_profile();
        profile.layers[0].keys.insert(
            "9".into(),
            KeyBinding::new("I", "I", "Shift", 100, true),
        );
        let t0 = Instant::now();

        eng.on_key_down("7", &profile, t0);
        eng.on_key_down("9", &profile, t0);
        eng.on_tick(t0 + Duration::from_millis(250));

        let rel = eng.release_all();
        assert!(rel.actions.contains(&OutputAction::KeyUp(VK_CONTROL)));
        assert!(rel.actions.contains(&OutputAction::KeyUp(VK_SHIFT)));
        assert_eq!(rel.active_layer, 0);
    }

    #[test]
    fn test_layer_cycle_and_toggle() {
        let mut eng = ModTapEngine::new();
        let mut profile = test_profile();
        profile.layers[0].keys.insert(
            "num".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "MO(2)", 200, true),
        );
        profile.layers[1].keys.insert(
            "num".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "TO(0)", 200, true),
        );
        profile.layers[2].keys.insert(
            "num".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "TO(0)", 200, true),
        );
        let t0 = Instant::now();

        // L0 -> L1 -> L2 -> L0
        eng.on_key_down("num", &profile, t0);
        let r1 = eng.on_key_up("num", t0 + Duration::from_millis(60));
        assert_eq!(r1.active_layer, 1);
        assert_eq!(r1.base_layer, 1);

        eng.on_key_down("num", &profile, t0 + Duration::from_millis(100));
        let r2 = eng.on_key_up("num", t0 + Duration::from_millis(160));
        assert_eq!(r2.active_layer, 2);
        assert_eq!(r2.base_layer, 2);

        eng.on_key_down("num", &profile, t0 + Duration::from_millis(200));
        let r3 = eng.on_key_up("num", t0 + Duration::from_millis(260));
        assert_eq!(r3.active_layer, 0);
        assert_eq!(r3.base_layer, 0);

        // Holdで TO(0) 固定切替のテスト（まず L1 へ移してから TO(0)）
        eng.set_base_layer(1);
        eng.on_key_down("num", &profile, t0 + Duration::from_millis(300));
        let hold = eng.on_tick(t0 + Duration::from_millis(550));
        assert_eq!(hold.base_layer, 0);
        assert_eq!(hold.active_layer, 0);
    }

    #[test]
    fn test_macro_tap_and_hold_fire() {
        let mut eng = ModTapEngine::new();
        let mut profile = test_profile();

        // 1: Tap=マクロ（Holdなし → 0ms即時実行）
        let mut b1 = KeyBinding::new("", "None", "None", 200, true);
        b1.tap_type = ActionType::Macro;
        b1.tap_macro = vec![
            MacroStep::Key { action: "Ctrl+C".into() },
            MacroStep::Delay { ms: 100 },
            MacroStep::Text { text: "OK".into() },
        ];
        profile.layers[0].keys.insert("1".into(), b1);

        // 2: Tap=A, Hold=マクロ（Tapping Term 到達で実行）
        let mut b2 = KeyBinding::new("A", "A", "None", 180, true);
        b2.hold_type = ActionType::Macro;
        b2.hold_macro = vec![MacroStep::Text { text: "HOLD".into() }];
        profile.layers[0].keys.insert("2".into(), b2);

        let t0 = Instant::now();
        let d1 = eng.on_key_down("1", &profile, t0);
        assert_eq!(
            d1.actions,
            vec![OutputAction::RunMacro(vec![
                ParsedMacroStep::TapCombo {
                    modifiers: vec![VK_CONTROL],
                    key: b'C' as u16,
                },
                ParsedMacroStep::DelayMs(100),
                ParsedMacroStep::Text("OK".into()),
            ])]
        );
        assert_eq!(d1.ui_events[0].action_label, "マクロ (3手順)");
        eng.on_key_up("1", t0 + Duration::from_millis(50));

        eng.on_key_down("2", &profile, t0 + Duration::from_millis(100));
        let tick = eng.on_tick(t0 + Duration::from_millis(300));
        assert_eq!(
            tick.actions,
            vec![OutputAction::RunMacro(vec![ParsedMacroStep::Text("HOLD".into())])]
        );
        assert_eq!(tick.ui_events[0].action_label, "マクロ (1手順)");
        eng.on_key_up("2", t0 + Duration::from_millis(350));
    }

    #[test]
    fn test_launch_app_and_empty_hold_fallback() {
        let mut eng = ModTapEngine::new();
        let mut profile = test_profile();

        // 3: Tap=アプリ起動、Hold=空マクロ（Hold未設定扱いで0ms即時Tapになる）
        let mut b3 = KeyBinding::new("", "None", "None", 200, true);
        b3.tap_type = ActionType::LaunchApp;
        b3.tap_app = Some(AppLaunchConfig {
            path: r"C:\Windows\System32\notepad.exe".into(),
            args: "note.txt".into(),
        });
        b3.hold_type = ActionType::Macro;
        b3.hold_macro = vec![];
        profile.layers[0].keys.insert("3".into(), b3);

        // 4: Tap=B、Hold=アプリ起動（空パスではなく有効パス）
        let mut b4 = KeyBinding::new("B", "B", "None", 150, true);
        b4.hold_type = ActionType::LaunchApp;
        b4.hold_app = Some(AppLaunchConfig {
            path: r"C:\Windows\System32\calc.exe".into(),
            args: String::new(),
        });
        profile.layers[0].keys.insert("4".into(), b4);

        // 5: Tap=X、Hold=アプリ起動（空パス → 0ms即時Tapになる）
        let mut b5 = KeyBinding::new("X", "X", "None", 200, true);
        b5.hold_type = ActionType::LaunchApp;
        b5.hold_app = Some(AppLaunchConfig::default());
        profile.layers[0].keys.insert("5".into(), b5);

        let t0 = Instant::now();
        let d3 = eng.on_key_down("3", &profile, t0);
        assert_eq!(
            d3.actions,
            vec![OutputAction::LaunchApp {
                path: r"C:\Windows\System32\notepad.exe".into(),
                args: "note.txt".into(),
            }]
        );
        assert_eq!(d3.ui_events[0].action_label, "起動: notepad");
        eng.on_key_up("3", t0 + Duration::from_millis(50));

        eng.on_key_down("4", &profile, t0 + Duration::from_millis(100));
        let tick = eng.on_tick(t0 + Duration::from_millis(260));
        assert_eq!(
            tick.actions,
            vec![OutputAction::LaunchApp {
                path: r"C:\Windows\System32\calc.exe".into(),
                args: String::new(),
            }]
        );
        assert_eq!(tick.ui_events[0].action_label, "起動: calc");
        eng.on_key_up("4", t0 + Duration::from_millis(300));

        let d5 = eng.on_key_down("5", &profile, t0 + Duration::from_millis(400));
        assert_eq!(d5.actions, vec![OutputAction::KeyDown(b'X' as u16)]);
        eng.on_key_up("5", t0 + Duration::from_millis(430));
    }
}
