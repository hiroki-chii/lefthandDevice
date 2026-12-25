//! アプリ設定の永続化・スキーマ検証・破損時自動バックアップ

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 設定ファイルサイズ上限（1MB）
const MAX_CONFIG_BYTES: u64 = 1024 * 1024;
/// プロファイル件数上限
const MAX_PROFILES: usize = 32;
/// 文字列フィールドの最大文字数
const MAX_STRING_LEN: usize = 64;
/// 判定時間の許容範囲（ミリ秒）
pub const MIN_TAPPING_TERM_MS: u32 = 50;
pub const MAX_TAPPING_TERM_MS: u32 = 1000;
pub const DEFAULT_TAPPING_TERM_MS: u32 = 200;
/// マクロ・アプリ起動の上限設定
pub const MAX_MACRO_STEPS: usize = 32;
pub const MIN_MACRO_DELAY_MS: u32 = 10;
pub const MAX_MACRO_DELAY_MS: u32 = 5000;
pub const MAX_MACRO_TEXT_LEN: usize = 200;
pub const MAX_APP_PATH_LEN: usize = 512;
pub const MAX_APP_ARGS_LEN: usize = 256;

/// テーマモード（ライト / ダーク / システム連動）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl Default for ThemeMode {
    fn default() -> Self {
        ThemeMode::Light
    }
}

/// アクション種別（ショートカット／マクロ／アプリ起動）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum ActionType {
    #[default]
    Shortcut,
    Macro,
    LaunchApp,
}

/// マクロの1手順
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MacroStep {
    Key { action: String },
    Delay { ms: u32 },
    Text { text: String },
}

/// アプリ起動設定
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppLaunchConfig {
    pub path: String,
    #[serde(default)]
    pub args: String,
}

/// 個別キーのMod-Tap設定
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyBinding {
    pub tap_label: String,
    pub tap_action: String,
    pub hold_action: String,
    pub tapping_term_ms: u32,
    pub permissive_hold: bool,
    #[serde(default)]
    pub tap_type: ActionType,
    #[serde(default)]
    pub tap_macro: Vec<MacroStep>,
    #[serde(default)]
    pub tap_app: Option<AppLaunchConfig>,
    #[serde(default)]
    pub hold_type: ActionType,
    #[serde(default)]
    pub hold_macro: Vec<MacroStep>,
    #[serde(default)]
    pub hold_app: Option<AppLaunchConfig>,
}

impl KeyBinding {
    pub fn new(tap_label: &str, tap_action: &str, hold_action: &str, term: u32, perm: bool) -> Self {
        Self {
            tap_label: tap_label.to_string(),
            tap_action: tap_action.to_string(),
            hold_action: hold_action.to_string(),
            tapping_term_ms: term,
            permissive_hold: perm,
            tap_type: ActionType::Shortcut,
            tap_macro: Vec::new(),
            tap_app: None,
            hold_type: ActionType::Shortcut,
            hold_macro: Vec::new(),
            hold_app: None,
        }
    }
}

/// レイヤー設定（L0〜L2）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerConfig {
    pub name: String,
    pub keys: HashMap<String, KeyBinding>,
}

/// 用途別プロファイル
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// フォアグラウンド自動切替用の実行ファイル名（例: "CLIPStudioPaint.exe"）
    pub target_app: String,
    pub layers: Vec<LayerConfig>,
}

fn default_true() -> bool {
    true
}

/// アプリ全体設定
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub version: u32,
    pub theme: ThemeMode,
    pub selected_device_path: Option<String>,
    pub selected_device_name: Option<String>,
    /// メインキーボードと共通コードの BS / Tab / 非拡張Enter もテンキー対象に含めるか（既定: false）
    #[serde(default)]
    pub include_shared_keys: bool,
    /// 薄型・Mac両用テンキー向け：上段数字（0〜9）もテンキーとして扱うか（既定: false）
    #[serde(default)]
    pub include_top_row_digits: bool,
    /// 右下ミニレイヤー表示オーバーレイを表示するか（既定: true）
    #[serde(default = "default_true")]
    pub show_mini_overlay: bool,
    /// ミニ画面でキーマップ一覧を展開表示するか（既定: false）
    #[serde(default)]
    pub mini_overlay_expanded: bool,
    pub active_profile_id: String,
    pub profiles: Vec<Profile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            theme: ThemeMode::Light,
            selected_device_path: None,
            selected_device_name: None,
            include_shared_keys: false,
            include_top_row_digits: false,
            show_mini_overlay: true,
            mini_overlay_expanded: false,
            active_profile_id: "illust".to_string(),
            profiles: vec![
                default_illust_profile(),
                default_video_profile(),
                default_vscode_profile(),
                default_general_profile(),
            ],
        }
    }
}

/// ベースとなる16キー（Layer 0、Tab / BS は本体共有のため通常入力固定）
fn base_layer_0() -> HashMap<String, KeyBinding> {
    let mut m = HashMap::new();
    // 共有キー Tab との二重発動を避け、テンキー固有キー「/」(div) をレイヤー切替にする
    m.insert("div".into(), KeyBinding::new("レイヤー切替", "LAYER_NEXT", "None", 200, true));
    m.insert("mul".into(), KeyBinding::new("全体表示", "Ctrl+0", "None", 200, true));

    m.insert("7".into(), KeyBinding::new("ブラシ (B)", "B", "Ctrl", 190, true));
    m.insert("8".into(), KeyBinding::new("鉛筆 (P)", "P", "Shift", 190, true));
    m.insert("9".into(), KeyBinding::new("スポイト", "I", "Alt", 180, true));
    m.insert("sub".into(), KeyBinding::new("Undo", "Ctrl+Z", "Ctrl+Shift+Z", 200, true));

    m.insert("4".into(), KeyBinding::new("消しゴム", "E", "Ctrl", 200, true));
    m.insert("5".into(), KeyBinding::new("なげなわ", "M", "Space", 180, true));
    m.insert("6".into(), KeyBinding::new("塗りつぶし", "G", "Ctrl+D", 200, true));
    m.insert("add".into(), KeyBinding::new("Redo", "Ctrl+Y", "None", 200, true));

    m.insert("1".into(), KeyBinding::new("ブラシ小 [", "[", "None", 170, true));
    m.insert("2".into(), KeyBinding::new("ブラシ大 ]", "]", "None", 170, true));
    m.insert("3".into(), KeyBinding::new("回転 (R)", "R", "Space", 180, true));
    m.insert("ent".into(), KeyBinding::new("保存", "Ctrl+S", "Ctrl+Shift+S", 240, false));

    m.insert("0".into(), KeyBinding::new("透明色 (C)", "C", "MO(1)", 180, true));
    m.insert("dot".into(), KeyBinding::new("解除 Esc", "Esc", "H", 200, true));
    m
}

fn base_layer_1() -> HashMap<String, KeyBinding> {
    let mut m = HashMap::new();
    m.insert("div".into(), KeyBinding::new("レイヤー切替", "LAYER_NEXT", "None", 200, true));
    m.insert("mul".into(), KeyBinding::new("結合", "Ctrl+E", "None", 220, true));
    m.insert("7".into(), KeyBinding::new("変形", "Ctrl+T", "None", 200, true));
    m.insert("8".into(), KeyBinding::new("コピー", "Ctrl+C", "Ctrl+Shift+C", 200, true));
    m.insert("9".into(), KeyBinding::new("貼付", "Ctrl+V", "None", 200, true));
    m.insert("sub".into(), KeyBinding::new("縮小", "Ctrl+-", "None", 180, true));
    m.insert("4".into(), KeyBinding::new("全選択", "Ctrl+A", "None", 200, true));
    m.insert("5".into(), KeyBinding::new("選択解除", "Ctrl+D", "None", 200, true));
    m.insert("6".into(), KeyBinding::new("反転選択", "Ctrl+Shift+I", "None", 200, true));
    m.insert("add".into(), KeyBinding::new("拡大", "Ctrl++", "None", 180, true));
    m.insert("1".into(), KeyBinding::new("左へ", "Left", "None", 180, true));
    m.insert("2".into(), KeyBinding::new("右へ", "Right", "None", 180, true));
    m.insert("3".into(), KeyBinding::new("反転", "H", "None", 200, true));
    m.insert("ent".into(), KeyBinding::new("確定", "Enter", "Ctrl+S", 230, false));
    m.insert("0".into(), KeyBinding::new("L0へ", "None", "MO(2)", 180, true));
    m.insert("dot".into(), KeyBinding::new("取消 Esc", "Esc", "None", 200, true));
    m
}

fn base_layer_2() -> HashMap<String, KeyBinding> {
    let mut m = HashMap::new();
    m.insert("div".into(), KeyBinding::new("レイヤー切替", "LAYER_NEXT", "None", 200, true));
    m.insert("mul".into(), KeyBinding::new("F2", "F2", "None", 200, true));
    m.insert("7".into(), KeyBinding::new("F7", "F7", "Ctrl", 200, true));
    m.insert("8".into(), KeyBinding::new("F8", "F8", "Shift", 200, true));
    m.insert("9".into(), KeyBinding::new("F9", "F9", "Alt", 200, true));
    m.insert("sub".into(), KeyBinding::new("PageUp", "PageUp", "Home", 200, true));
    m.insert("4".into(), KeyBinding::new("F4", "F4", "None", 200, true));
    m.insert("5".into(), KeyBinding::new("F5", "F5", "None", 200, true));
    m.insert("6".into(), KeyBinding::new("F6", "F6", "None", 200, true));
    m.insert("add".into(), KeyBinding::new("PageDn", "PageDown", "End", 200, true));
    m.insert("1".into(), KeyBinding::new("←", "Left", "Home", 180, true));
    m.insert("2".into(), KeyBinding::new("↓", "Down", "PageDown", 180, true));
    m.insert("3".into(), KeyBinding::new("→", "Right", "End", 180, true));
    m.insert("ent".into(), KeyBinding::new("Enter", "Enter", "F11", 230, false));
    m.insert("0".into(), KeyBinding::new("MO(1)", "None", "MO(1)", 180, true));
    m.insert("dot".into(), KeyBinding::new("Esc", "Esc", "F11", 200, true));
    m
}

fn make_layers(layer0: HashMap<String, KeyBinding>) -> Vec<LayerConfig> {
    vec![
        LayerConfig {
            name: "Layer 0".to_string(),
            keys: layer0,
        },
        LayerConfig {
            name: "Layer 1".to_string(),
            keys: base_layer_1(),
        },
        LayerConfig {
            name: "Layer 2".to_string(),
            keys: base_layer_2(),
        },
    ]
}

fn default_illust_profile() -> Profile {
    Profile {
        id: "illust".to_string(),
        name: "イラスト制作".to_string(),
        target_app: "CLIPStudioPaint.exe".to_string(),
        layers: make_layers(base_layer_0()),
    }
}

fn default_video_profile() -> Profile {
    let mut l0 = base_layer_0();
    l0.insert("7".into(), KeyBinding::new("先頭へ", "Home", "Ctrl", 190, true));
    l0.insert("8".into(), KeyBinding::new("分割", "Ctrl+B", "Shift", 190, true));
    l0.insert("9".into(), KeyBinding::new("削除", "Delete", "Alt", 180, true));
    l0.insert("4".into(), KeyBinding::new("逆再生 (J)", "J", "None", 190, true));
    l0.insert("5".into(), KeyBinding::new("停止 (K)", "K", "Left", 190, true));
    l0.insert("6".into(), KeyBinding::new("再生 (L)", "L", "Right", 190, true));
    l0.insert("1".into(), KeyBinding::new("In点 (I)", "I", "Alt+I", 180, true));
    l0.insert("2".into(), KeyBinding::new("Out点 (O)", "O", "Alt+O", 180, true));
    l0.insert("3".into(), KeyBinding::new("マーカー", "M", "None", 180, true));
    Profile {
        id: "video".to_string(),
        name: "動画編集".to_string(),
        target_app: "Resolve.exe".to_string(),
        layers: make_layers(l0),
    }
}

fn default_vscode_profile() -> Profile {
    let mut l0 = base_layer_0();
    l0.insert("7".into(), KeyBinding::new("定義移動", "F12", "Ctrl", 190, true));
    l0.insert("8".into(), KeyBinding::new("参照検索", "Shift+F12", "Shift", 190, true));
    l0.insert("9".into(), KeyBinding::new("整形", "Shift+Alt+F", "Alt", 180, true));
    l0.insert("4".into(), KeyBinding::new("コメント", "Ctrl+/", "Ctrl", 190, true));
    l0.insert("5".into(), KeyBinding::new("ファイル検索", "Ctrl+P", "Space", 190, true));
    l0.insert("6".into(), KeyBinding::new("ターミナル", "Ctrl+Shift+P", "None", 190, true));
    l0.insert("1".into(), KeyBinding::new("ステップイン", "F11", "F5", 180, true));
    l0.insert("2".into(), KeyBinding::new("オーバ", "F10", "Shift+F5", 180, true));
    l0.insert("3".into(), KeyBinding::new("ブレーク点", "F9", "None", 180, true));
    Profile {
        id: "code".to_string(),
        name: "VS Code".to_string(),
        target_app: "Code.exe".to_string(),
        layers: make_layers(l0),
    }
}

fn default_general_profile() -> Profile {
    let mut l0 = base_layer_0();
    l0.insert("7".into(), KeyBinding::new("前タブ", "Ctrl+Shift+Tab", "Ctrl", 190, true));
    l0.insert("8".into(), KeyBinding::new("次タブ", "Ctrl+Tab", "Shift", 190, true));
    l0.insert("9".into(), KeyBinding::new("タブ閉", "Ctrl+W", "Ctrl+Shift+T", 180, true));
    l0.insert("4".into(), KeyBinding::new("コピー", "Ctrl+C", "Ctrl+X", 190, true));
    l0.insert("5".into(), KeyBinding::new("貼付", "Ctrl+V", "Ctrl+Shift+V", 190, true));
    l0.insert("6".into(), KeyBinding::new("検索", "Ctrl+F", "Ctrl+H", 190, true));
    l0.insert("1".into(), KeyBinding::new("左寄せ", "Win+Left", "None", 180, true));
    l0.insert("2".into(), KeyBinding::new("最大化", "Win+Up", "None", 180, true));
    l0.insert("3".into(), KeyBinding::new("右寄せ", "Win+Right", "None", 180, true));
    Profile {
        id: "general".to_string(),
        name: "汎用".to_string(),
        target_app: String::new(),
        layers: make_layers(l0),
    }
}

/// キー配置初期化の対象範囲
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResetKeysScope {
    CurrentLayer,
    AllLayers,
    ClearCurrentLayer,
}

/// プロファイルIDに応じた初期レイヤー配列を返す（カスタムプロファイルは汎用）
fn default_layers_for_profile(profile_id: &str) -> Vec<LayerConfig> {
    match profile_id {
        "illust" => default_illust_profile().layers,
        "video" => default_video_profile().layers,
        "code" => default_vscode_profile().layers,
        _ => default_general_profile().layers,
    }
}

/// 設定可能な16キーを未設定状態にしたマップを返す（Tab / BS は本体共有のため除外）
fn empty_layer_keys() -> HashMap<String, KeyBinding> {
    const ALL_KEYS: [&str; 16] = [
        "div", "mul", "7", "8", "9", "sub", "4", "5", "6", "add", "1", "2", "3", "ent", "0", "dot",
    ];
    let mut map = HashMap::new();
    for id in ALL_KEYS {
        map.insert(
            id.to_string(),
            KeyBinding::new("未設定", "None", "None", DEFAULT_TAPPING_TERM_MS, true),
        );
    }
    map
}

/// 指定プロファイルのキー配置を初期化する（デバイス・テーマ等の設定は保持）
pub fn reset_profile_key_layout(
    cfg: &mut AppConfig,
    profile_id: &str,
    scope: ResetKeysScope,
    layer_index: usize,
) -> Result<(), String> {
    let idx = layer_index.min(2);
    let defaults = default_layers_for_profile(profile_id);
    let Some(profile) = cfg.profiles.iter_mut().find(|p| p.id == profile_id) else {
        return Err("指定されたプロファイルが見つかりません。".to_string());
    };
    while profile.layers.len() < 3 {
        let next_idx = profile.layers.len();
        profile.layers.push(defaults[next_idx].clone());
    }
    match scope {
        ResetKeysScope::CurrentLayer => {
            profile.layers[idx] = defaults[idx].clone();
        }
        ResetKeysScope::AllLayers => {
            profile.layers = defaults;
        }
        ResetKeysScope::ClearCurrentLayer => {
            profile.layers[idx].keys = empty_layer_keys();
        }
    }
    validate_and_sanitize(cfg);
    Ok(())
}

/// 初期状態の設定を生成する（検証・サニタイズ済み）
pub fn create_default_config() -> AppConfig {
    let mut cfg = AppConfig::default();
    validate_and_sanitize(&mut cfg);
    cfg
}

/// 文字列長を安全に切り詰める
fn clamp_str(s: &mut String, max_chars: usize) {
    if s.chars().count() > max_chars {
        *s = s.chars().take(max_chars).collect();
    }
}

/// マクロ手順配列をサニタイズする
fn sanitize_macro_steps(steps: &mut Vec<MacroStep>) {
    if steps.len() > MAX_MACRO_STEPS {
        steps.truncate(MAX_MACRO_STEPS);
    }
    for step in steps.iter_mut() {
        match step {
            MacroStep::Key { action } => {
                action.retain(|c| !c.is_control());
                clamp_str(action, MAX_STRING_LEN);
            }
            MacroStep::Delay { ms } => {
                *ms = (*ms).clamp(MIN_MACRO_DELAY_MS, MAX_MACRO_DELAY_MS);
            }
            MacroStep::Text { text } => {
                text.retain(|c| !c.is_control() || matches!(c, '\n' | '\t'));
                clamp_str(text, MAX_MACRO_TEXT_LEN);
            }
        }
    }
}

/// アプリ起動設定をサニタイズする
fn sanitize_app_config(app_cfg: &mut Option<AppLaunchConfig>) {
    if let Some(cfg) = app_cfg {
        cfg.path.retain(|c| !matches!(c, '\0' | '\r' | '\n'));
        let mut p = cfg.path.trim().to_string();
        if p.len() >= 2 && p.starts_with('"') && p.ends_with('"') {
            p = p[1..p.len() - 1].trim().to_string();
        }
        clamp_str(&mut p, MAX_APP_PATH_LEN);
        cfg.path = p;

        cfg.args.retain(|c| !matches!(c, '\0' | '\r' | '\n'));
        let mut a = cfg.args.trim().to_string();
        clamp_str(&mut a, MAX_APP_ARGS_LEN);
        cfg.args = a;
    }
}

/// 設定値のバリデーションとサニタイズ
pub fn validate_and_sanitize(cfg: &mut AppConfig) {
    cfg.version = 1;
    if let Some(p) = &mut cfg.selected_device_path {
        clamp_str(p, 512);
    }
    if let Some(n) = &mut cfg.selected_device_name {
        clamp_str(n, 128);
    }

    if cfg.profiles.is_empty() {
        cfg.profiles = AppConfig::default().profiles;
    }
    if cfg.profiles.len() > MAX_PROFILES {
        cfg.profiles.truncate(MAX_PROFILES);
    }

    for profile in &mut cfg.profiles {
        clamp_str(&mut profile.id, MAX_STRING_LEN);
        clamp_str(&mut profile.name, MAX_STRING_LEN);
        clamp_str(&mut profile.target_app, MAX_STRING_LEN);
        if profile.name.trim().is_empty() {
            profile.name = "無題プロファイル".to_string();
        }
        // レイヤー数を3に揃える
        if profile.layers.is_empty() {
            profile.layers = make_layers(base_layer_0());
        } else if profile.layers.len() > 3 {
            profile.layers.truncate(3);
        }
        while profile.layers.len() < 3 {
            let idx = profile.layers.len();
            let fallback = if idx == 1 {
                LayerConfig { name: "Layer 1".into(), keys: base_layer_1() }
            } else {
                LayerConfig { name: "Layer 2".into(), keys: base_layer_2() }
            };
            profile.layers.push(fallback);
        }

        // 全3レイヤーで num / tab / bs / 00 を除去し、旧初期値 div (/) と旧レイヤー名称を自動マイグレーション
        for (layer_idx, layer) in profile.layers.iter_mut().enumerate() {
            // 旧デフォルトのレイヤー名称（ベース / 編集 / ツール）や空文字を「Layer X」へ自動移行
            if matches!(
                layer.name.trim(),
                "" | "Layer 0: ベース" | "Layer 1: 編集" | "Layer 2: ツール"
            ) {
                layer.name = format!("Layer {}", layer_idx);
            }
            layer.keys.remove("num");
            layer.keys.remove("tab");
            layer.keys.remove("bs");
            layer.keys.remove("00");
            if let Some(div_key) = layer.keys.get_mut("div") {
                let is_legacy_div = div_key.hold_action.eq_ignore_ascii_case("none")
                    && ((layer_idx == 0
                        && div_key.tap_label == "縮小"
                        && div_key.tap_action.eq_ignore_ascii_case("ctrl+-"))
                        || (layer_idx == 1
                            && div_key.tap_label == "新規レイヤ"
                            && div_key.tap_action.eq_ignore_ascii_case("ctrl+shift+n"))
                        || (layer_idx == 2
                            && div_key.tap_label == "F1"
                            && div_key.tap_action.eq_ignore_ascii_case("f1")));
                if is_legacy_div {
                    div_key.tap_label = "レイヤー切替".to_string();
                    div_key.tap_action = "LAYER_NEXT".to_string();
                    div_key.hold_action = "None".to_string();
                }
            }
        }

        for layer in &mut profile.layers {
            clamp_str(&mut layer.name, MAX_STRING_LEN);
            for binding in layer.keys.values_mut() {
                clamp_str(&mut binding.tap_label, MAX_STRING_LEN);
                clamp_str(&mut binding.tap_action, MAX_STRING_LEN);
                clamp_str(&mut binding.hold_action, MAX_STRING_LEN);
                binding.tapping_term_ms = binding
                    .tapping_term_ms
                    .clamp(MIN_TAPPING_TERM_MS, MAX_TAPPING_TERM_MS);
                sanitize_macro_steps(&mut binding.tap_macro);
                sanitize_macro_steps(&mut binding.hold_macro);
                sanitize_app_config(&mut binding.tap_app);
                sanitize_app_config(&mut binding.hold_app);
            }
        }
    }

    // active_profile_id が存在しない場合は先頭へフォールバック
    if !cfg.profiles.iter().any(|p| p.id == cfg.active_profile_id) {
        cfg.active_profile_id = cfg.profiles[0].id.clone();
    }
}

/// 設定ファイルパスを返す（%APPDATA%\LeftHandNumpad\config.json）
pub fn config_file_path() -> Result<PathBuf, String> {
    let base = dirs::config_dir()
        .ok_or_else(|| "設定フォルダの場所を確認できませんでした。".to_string())?;
    Ok(base.join("LeftHandNumpad").join("config.json"))
}

/// 設定読込（破損時は自動バックアップして初期設定へ復旧）
pub fn load_config() -> (AppConfig, Option<String>) {
    let path = match config_file_path() {
        Ok(p) => p,
        Err(msg) => return (AppConfig::default(), Some(msg)),
    };
    load_config_from(&path)
}

/// 指定パスからの設定読込（テストからも直接利用可能）
pub fn load_config_from(path: &Path) -> (AppConfig, Option<String>) {
    if !path.exists() {
        let def = AppConfig::default();
        let _ = save_config_to(path, &def);
        return (def, None);
    }

    // サイズ上限チェック（過大なファイルによるメモリ消費を防止）
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(_) => {
            return (
                AppConfig::default(),
                Some("設定ファイルを確認できなかったため、初期設定で起動しました。".to_string()),
            );
        }
    };

    if meta.len() > MAX_CONFIG_BYTES {
        let _ = backup_corrupt_file(path);
        return (
            AppConfig::default(),
            Some("設定ファイルのサイズが大きすぎるため、元のファイルを保護して初期設定で起動しました。".to_string()),
        );
    }

    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => {
            let _ = backup_corrupt_file(path);
            return (
                AppConfig::default(),
                Some("設定ファイルを読み込めなかったため、初期設定で起動しました。".to_string()),
            );
        }
    };

    match serde_json::from_str::<AppConfig>(&raw) {
        Ok(mut cfg) => {
            validate_and_sanitize(&mut cfg);
            (cfg, None)
        }
        Err(_) => {
            let _ = backup_corrupt_file(path);
            (
                AppConfig::default(),
                Some("設定ファイルの形式を確認できなかったため、元のファイルをバックアップして初期設定で起動しました。".to_string()),
            )
        }
    }
}

/// 破損ファイルをタイムスタンプ付きで退避する
fn backup_corrupt_file(path: &Path) -> Result<(), std::io::Error> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let backup = parent.join(format!("config.backup.{}.json", ts));
    fs::rename(path, backup)
}

/// 設定保存（一時ファイル書き出し→リネームで破損を防止）
pub fn save_config(cfg: &AppConfig) -> Result<AppConfig, String> {
    let path = config_file_path()?;
    save_config_to(&path, cfg)
}

/// 指定パスへアトミック保存
pub fn save_config_to(path: &Path, cfg: &AppConfig) -> Result<AppConfig, String> {
    let mut sanitized = cfg.clone();
    validate_and_sanitize(&mut sanitized);

    let parent = path
        .parent()
        .ok_or_else(|| "設定の保存先を確認できませんでした。".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|_| "設定フォルダを作成できませんでした。".to_string())?;

    let json = serde_json::to_string_pretty(&sanitized)
        .map_err(|_| "設定データの変換に失敗しました。".to_string())?;

    let tmp_path = parent.join("config.json.tmp");
    fs::write(&tmp_path, json.as_bytes())
        .map_err(|_| "設定ファイルの書き込みに失敗しました。".to_string())?;

    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path)
        .map_err(|_| "設定ファイルの更新に失敗しました。".to_string())?;

    Ok(sanitized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_clamps_term_and_fallback_profile() {
        let mut cfg = AppConfig::default();
        cfg.active_profile_id = "missing".into();
        if let Some(binding) = cfg.profiles[0].layers[0].keys.get_mut("7") {
            binding.tapping_term_ms = 9999;
        }
        // 既存設定に残る "00" キーも検証時に除去されることを確認
        cfg.profiles[0].layers[0]
            .keys
            .insert("00".into(), KeyBinding::new("0×2送信", "None", "None", 220, false));
        validate_and_sanitize(&mut cfg);
        assert_eq!(cfg.active_profile_id, "illust");
        assert!(!cfg.profiles[0].layers[0].keys.contains_key("00"));
        assert_eq!(
            cfg.profiles[0].layers[0].keys["7"].tapping_term_ms,
            MAX_TAPPING_TERM_MS
        );
    }

    #[test]
    fn test_corrupt_config_creates_backup_and_recovers() {
        let dir = std::env::temp_dir().join(format!(
            "lefthand_numpad_test_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let file = dir.join("config.json");
        fs::write(&file, "{ invalid json").unwrap();

        let (cfg, notice) = load_config_from(&file);
        assert!(notice.is_some());
        assert!(!cfg.profiles.is_empty());

        let has_backup = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with("config.backup."));
        assert!(has_backup);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_num_key_migration() {
        let mut cfg = AppConfig::default();
        // num は全レイヤーから除去される
        cfg.profiles[0].layers[0].keys.insert(
            "num".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "MO(2)", 200, true),
        );
        cfg.profiles[0].layers[1].keys.insert(
            "num".into(),
            KeyBinding::new("カスタム", "Ctrl+L", "None", 200, true),
        );
        // 共有キー tab / bs（カスタム割当含む）は全レイヤーから除去される
        cfg.profiles[0].layers[0].keys.insert(
            "tab".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "None", 200, true),
        );
        cfg.profiles[0].layers[1].keys.insert(
            "tab".into(),
            KeyBinding::new("レイヤー切替", "LAYER_NEXT", "None", 200, true),
        );
        cfg.profiles[0].layers[0].keys.insert(
            "bs".into(),
            KeyBinding::new("消去", "Backspace", "Delete", 200, true),
        );
        // 旧初期値の div (/) は全レイヤーで LAYER_NEXT へ自動移行される
        cfg.profiles[0].layers[0].keys.insert(
            "div".into(),
            KeyBinding::new("縮小", "Ctrl+-", "None", 200, true),
        );
        cfg.profiles[0].layers[1].keys.insert(
            "div".into(),
            KeyBinding::new("新規レイヤ", "Ctrl+Shift+N", "None", 200, true),
        );
        cfg.profiles[0].layers[2].keys.insert(
            "div".into(),
            KeyBinding::new("F1", "F1", "None", 200, true),
        );
        // ユーザーがカスタムした div は保持され、tab / bs は別プロファイルでも除去される
        cfg.profiles[1].layers[0].keys.insert(
            "div".into(),
            KeyBinding::new("カスタム/", "Ctrl+K", "None", 200, true),
        );
        cfg.profiles[1].layers[0].keys.insert(
            "tab".into(),
            KeyBinding::new("カスタムTab", "Ctrl+T", "None", 200, true),
        );
        cfg.profiles[1].layers[0].keys.insert(
            "bs".into(),
            KeyBinding::new("カスタムBS", "Delete", "None", 200, true),
        );

        validate_and_sanitize(&mut cfg);
        for idx in 0..3 {
            assert!(!cfg.profiles[0].layers[idx].keys.contains_key("num"));
            assert!(!cfg.profiles[0].layers[idx].keys.contains_key("tab"));
            assert!(!cfg.profiles[0].layers[idx].keys.contains_key("bs"));
            assert_eq!(cfg.profiles[0].layers[idx].keys["div"].tap_action, "LAYER_NEXT");
            assert_eq!(cfg.profiles[0].layers[idx].keys["div"].hold_action, "None");
        }
        assert_eq!(cfg.profiles[1].layers[0].keys["div"].tap_action, "Ctrl+K");
        assert!(!cfg.profiles[1].layers[0].keys.contains_key("tab"));
        assert!(!cfg.profiles[1].layers[0].keys.contains_key("bs"));
    }

    #[test]
    fn test_mini_overlay_defaults_on_legacy_json() {
        let legacy_json = r#"{
            "version": 1,
            "theme": "light",
            "selectedDevicePath": null,
            "selectedDeviceName": null,
            "activeProfileId": "illust",
            "profiles": []
        }"#;
        let parsed: AppConfig = serde_json::from_str(legacy_json).expect("legacy json parse");
        assert!(parsed.show_mini_overlay);
        assert!(!parsed.mini_overlay_expanded);
    }

    #[test]
    fn test_reset_profile_key_layout() {
        let mut cfg = AppConfig::default();
        cfg.selected_device_name = Some("テストテンキー".to_string());
        cfg.profiles[0].layers[0].keys.insert(
            "7".into(),
            KeyBinding::new("カスタム7", "Ctrl+K", "Alt", 300, false),
        );
        cfg.profiles[0].layers[1].keys.insert(
            "8".into(),
            KeyBinding::new("カスタム8", "Ctrl+L", "None", 250, true),
        );

        // 1. 現在レイヤーのみ初期化（他レイヤー・メタデータは保持）
        reset_profile_key_layout(&mut cfg, "illust", ResetKeysScope::CurrentLayer, 0).unwrap();
        assert_eq!(cfg.profiles[0].layers[0].keys["7"].tap_action, "B");
        assert_eq!(cfg.profiles[0].layers[1].keys["8"].tap_action, "Ctrl+L");
        assert_eq!(cfg.selected_device_name.as_deref(), Some("テストテンキー"));

        // 2. 全レイヤー初期化（プロファイル名・ターゲットアプリ等は保持）
        cfg.profiles[0].layers[0].keys.insert(
            "7".into(),
            KeyBinding::new("カスタム7", "Ctrl+K", "None", 200, true),
        );
        reset_profile_key_layout(&mut cfg, "illust", ResetKeysScope::AllLayers, 0).unwrap();
        assert_eq!(cfg.profiles[0].layers[0].keys["7"].tap_action, "B");
        assert_eq!(cfg.profiles[0].layers[1].keys["8"].tap_action, "Ctrl+C");
        assert_eq!(cfg.profiles[0].target_app, "CLIPStudioPaint.exe");

        // 3. 現在レイヤーをすべて未設定にする（設定可能な16キーすべて None、tab/bs は含まれない）
        reset_profile_key_layout(&mut cfg, "illust", ResetKeysScope::ClearCurrentLayer, 2).unwrap();
        assert_eq!(cfg.profiles[0].layers[2].keys.len(), 16);
        assert!(!cfg.profiles[0].layers[2].keys.contains_key("tab"));
        assert!(!cfg.profiles[0].layers[2].keys.contains_key("bs"));
        for b in cfg.profiles[0].layers[2].keys.values() {
            assert_eq!(b.tap_label, "未設定");
            assert_eq!(b.tap_action, "None");
            assert_eq!(b.hold_action, "None");
        }

        // 4. カスタムプロファイルIDは汎用初期配置へフォールバック
        let mut custom = cfg.profiles[3].clone();
        custom.id = "custom_1".to_string();
        custom.name = "自作".to_string();
        custom.layers[0].keys.insert(
            "7".into(),
            KeyBinding::new("変更", "X", "None", 200, true),
        );
        cfg.profiles.push(custom);
        reset_profile_key_layout(&mut cfg, "custom_1", ResetKeysScope::CurrentLayer, 0).unwrap();
        assert_eq!(
            cfg.profiles.last().unwrap().layers[0].keys["7"].tap_action,
            "Ctrl+Shift+Tab"
        );

        // 5. 存在しないプロファイルIDはエラー
        assert!(reset_profile_key_layout(&mut cfg, "unknown", ResetKeysScope::CurrentLayer, 0).is_err());
    }

    #[test]
    fn test_create_default_config_resets_all_fields() {
        let cfg = create_default_config();
        assert_eq!(cfg.profiles.len(), 4);
        assert_eq!(cfg.active_profile_id, "illust");
        assert_eq!(cfg.theme, ThemeMode::Light);
        assert!(cfg.selected_device_path.is_none());
        assert!(cfg.selected_device_name.is_none());
        assert!(!cfg.include_shared_keys);
        assert!(!cfg.include_top_row_digits);
        assert!(cfg.show_mini_overlay);
        assert!(!cfg.mini_overlay_expanded);
    }

    #[test]
    fn test_layer_name_migration() {
        let mut cfg = AppConfig::default();
        for profile in &cfg.profiles {
            assert_eq!(profile.layers[0].name, "Layer 0");
            assert_eq!(profile.layers[1].name, "Layer 1");
            assert_eq!(profile.layers[2].name, "Layer 2");
        }

        // 旧デフォルト名と空文字が「Layer X」へ自動移行されることを確認
        cfg.profiles[0].layers[0].name = "Layer 0: ベース".to_string();
        cfg.profiles[0].layers[1].name = "Layer 1: 編集".to_string();
        cfg.profiles[0].layers[2].name = "Layer 2: ツール".to_string();
        cfg.profiles[1].layers[0].name = "   ".to_string();
        cfg.profiles[1].layers[1].name = "".to_string();
        cfg.profiles[1].layers[2].name = "Layer 2: ツール".to_string();

        validate_and_sanitize(&mut cfg);
        assert_eq!(cfg.profiles[0].layers[0].name, "Layer 0");
        assert_eq!(cfg.profiles[0].layers[1].name, "Layer 1");
        assert_eq!(cfg.profiles[0].layers[2].name, "Layer 2");
        assert_eq!(cfg.profiles[1].layers[0].name, "Layer 0");
        assert_eq!(cfg.profiles[1].layers[1].name, "Layer 1");
        assert_eq!(cfg.profiles[1].layers[2].name, "Layer 2");
    }

    #[test]
    fn test_legacy_key_binding_deserialize_defaults() {
        let json = r#"{
            "tapLabel": "コピー",
            "tapAction": "Ctrl+C",
            "holdAction": "None",
            "tappingTermMs": 200,
            "permissiveHold": true
        }"#;
        let binding: KeyBinding = serde_json::from_str(json).expect("legacy binding parse");
        assert_eq!(binding.tap_type, ActionType::Shortcut);
        assert!(binding.tap_macro.is_empty());
        assert!(binding.tap_app.is_none());
        assert_eq!(binding.hold_type, ActionType::Shortcut);
        assert!(binding.hold_macro.is_empty());
        assert!(binding.hold_app.is_none());
    }

    #[test]
    fn test_sanitize_macro_and_app_launch_config() {
        let mut cfg = AppConfig::default();
        let mut steps = vec![
            MacroStep::Key {
                action: format!("Ctrl+C\0{}", "x".repeat(80)),
            },
            MacroStep::Delay { ms: 1 },
            MacroStep::Delay { ms: 99999 },
            MacroStep::Text {
                text: format!("こんにちは\u{0007}\n\t{}", "あ".repeat(220)),
            },
        ];
        for _ in 0..40 {
            steps.push(MacroStep::Delay { ms: 100 });
        }
        let binding = cfg.profiles[0].layers[0].keys.get_mut("7").unwrap();
        binding.tap_type = ActionType::Macro;
        binding.tap_macro = steps;
        binding.tap_app = Some(AppLaunchConfig {
            path: "  \"C:\\Windows\\System32\\notepad.exe\r\n\"  ".to_string(),
            args: format!("  --flag\0{}  ", "a".repeat(300)),
        });

        validate_and_sanitize(&mut cfg);
        let sanitized = &cfg.profiles[0].layers[0].keys["7"];
        assert_eq!(sanitized.tap_macro.len(), MAX_MACRO_STEPS);
        match &sanitized.tap_macro[0] {
            MacroStep::Key { action } => {
                assert!(!action.contains('\0'));
                assert_eq!(action.chars().count(), MAX_STRING_LEN);
            }
            _ => panic!("expected key step"),
        }
        assert_eq!(sanitized.tap_macro[1], MacroStep::Delay { ms: MIN_MACRO_DELAY_MS });
        assert_eq!(sanitized.tap_macro[2], MacroStep::Delay { ms: MAX_MACRO_DELAY_MS });
        match &sanitized.tap_macro[3] {
            MacroStep::Text { text } => {
                assert!(!text.contains('\u{0007}'));
                assert!(text.contains('\n'));
                assert!(text.contains('\t'));
                assert_eq!(text.chars().count(), MAX_MACRO_TEXT_LEN);
            }
            _ => panic!("expected text step"),
        }
        let app = sanitized.tap_app.as_ref().unwrap();
        assert_eq!(app.path, r"C:\Windows\System32\notepad.exe");
        assert!(!app.args.contains('\0'));
        assert_eq!(app.args.chars().count(), MAX_APP_ARGS_LEN);
    }
}
