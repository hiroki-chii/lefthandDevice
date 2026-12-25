//! 物理テンキーキー識別（スキャンコード + 拡張フラグ E0）およびアクション文字列パーサー

use crate::config::{
    ActionType, AppLaunchConfig, MacroStep, MAX_MACRO_DELAY_MS, MIN_MACRO_DELAY_MS,
};

/// テンキー物理キー定義
#[derive(Debug, Clone, Copy)]
pub struct PhysicalKey {
    pub id: &'static str,
    pub label: &'static str,
    pub scan_code: u16,
    pub is_e0: bool,
}

/// 18キー標準Bluetoothテンキー配列（「Num」「00」はUI・設定から除外）
pub const NUMPAD_KEYS: &[PhysicalKey] = &[
    PhysicalKey { id: "div", label: "/", scan_code: 0x35, is_e0: true },
    PhysicalKey { id: "mul", label: "*", scan_code: 0x37, is_e0: false },
    PhysicalKey { id: "bs", label: "BS", scan_code: 0x0E, is_e0: false },
    PhysicalKey { id: "7", label: "7", scan_code: 0x47, is_e0: false },
    PhysicalKey { id: "8", label: "8", scan_code: 0x48, is_e0: false },
    PhysicalKey { id: "9", label: "9", scan_code: 0x49, is_e0: false },
    PhysicalKey { id: "sub", label: "-", scan_code: 0x4A, is_e0: false },
    PhysicalKey { id: "4", label: "4", scan_code: 0x4B, is_e0: false },
    PhysicalKey { id: "5", label: "5", scan_code: 0x4C, is_e0: false },
    PhysicalKey { id: "6", label: "6", scan_code: 0x4D, is_e0: false },
    PhysicalKey { id: "add", label: "+", scan_code: 0x4E, is_e0: false },
    PhysicalKey { id: "1", label: "1", scan_code: 0x4F, is_e0: false },
    PhysicalKey { id: "2", label: "2", scan_code: 0x50, is_e0: false },
    PhysicalKey { id: "3", label: "3", scan_code: 0x51, is_e0: false },
    PhysicalKey { id: "ent", label: "Enter", scan_code: 0x1C, is_e0: true },
    PhysicalKey { id: "0", label: "0", scan_code: 0x52, is_e0: false },
    PhysicalKey { id: "dot", label: ".", scan_code: 0x53, is_e0: false },
    PhysicalKey { id: "tab", label: "Tab", scan_code: 0x0F, is_e0: false },
];

/// スキャンコードと拡張フラグ（E0）からテンキーの物理キーIDを逆引きする
/// NumLockのON/OFF状態に依存せずテンキーを識別できる
pub fn scancode_to_key_id(scan_code: u16, is_e0: bool) -> Option<&'static str> {
    match (scan_code, is_e0) {
        (0x35, true) => Some("div"),
        (0x37, false) => Some("mul"),
        (0x0E, false) => Some("bs"),
        (0x47, false) => Some("7"),
        (0x48, false) => Some("8"),
        (0x49, false) => Some("9"),
        (0x4A, false) => Some("sub"),
        (0x4B, false) => Some("4"),
        (0x4C, false) => Some("5"),
        (0x4D, false) => Some("6"),
        (0x4E, false) => Some("add"),
        (0x4F, false) => Some("1"),
        (0x50, false) => Some("2"),
        (0x51, false) => Some("3"),
        (0x1C, true) => Some("ent"),
        // 一部テンキーは Enter / / を非拡張で送出するため、対象テンキー専用ならフォールバック識別
        (0x1C, false) => Some("ent"),
        (0x35, false) => Some("div"),
        (0x52, false) => Some("0"),
        (0x53, false) => Some("dot"),
        (0x0F, false) => Some("tab"),
        _ => None,
    }
}

/// テンキー固有の仮想キーコード（NumLock OFF時の VK_CLEAR 含む）をキーIDへ変換する
fn numpad_vk_to_key_id(vk: u16) -> Option<&'static str> {
    match vk {
        0x6F => Some("div"), // VK_DIVIDE
        0x6A => Some("mul"), // VK_MULTIPLY
        0x6D => Some("sub"), // VK_SUBTRACT
        0x6B => Some("add"), // VK_ADD
        0x6E => Some("dot"), // VK_DECIMAL
        0x60 => Some("0"),   // VK_NUMPAD0
        0x61 => Some("1"),   // VK_NUMPAD1
        0x62 => Some("2"),   // VK_NUMPAD2
        0x63 => Some("3"),   // VK_NUMPAD3
        0x64 => Some("4"),   // VK_NUMPAD4
        0x65 => Some("5"),   // VK_NUMPAD5
        0x66 => Some("6"),   // VK_NUMPAD6
        0x67 => Some("7"),   // VK_NUMPAD7
        0x68 => Some("8"),   // VK_NUMPAD8
        0x69 => Some("9"),   // VK_NUMPAD9
        0x0C => Some("5"),   // VK_CLEAR（NumLock OFF時のテンキー5）
        _ => None,
    }
}

/// 上段数字（0〜9）のスキャンコードまたは仮想キーコードをキーIDへ変換する
fn top_row_digit_to_key_id(scan_code: u16, is_e0: bool, vk: u16) -> Option<&'static str> {
    match (scan_code, is_e0) {
        (0x02, false) => Some("1"),
        (0x03, false) => Some("2"),
        (0x04, false) => Some("3"),
        (0x05, false) => Some("4"),
        (0x06, false) => Some("5"),
        (0x07, false) => Some("6"),
        (0x08, false) => Some("7"),
        (0x09, false) => Some("8"),
        (0x0A, false) => Some("9"),
        (0x0B, false) => Some("0"),
        _ => match vk {
            0x31 => Some("1"),
            0x32 => Some("2"),
            0x33 => Some("3"),
            0x34 => Some("4"),
            0x35 => Some("5"),
            0x36 => Some("6"),
            0x37 => Some("7"),
            0x38 => Some("8"),
            0x39 => Some("9"),
            0x30 => Some("0"),
            _ => None,
        },
    }
}

/// テンキー固有キーを0ms待機なしで即時判定する（メインキーボード完全保護）
/// - 対象17キー（Num, /, *, -, +, Enter(E0), 0〜9, .）はメインキーボードと物理コードが分離されている
/// - メインキーボードの独立矢印・Home/End/Ins/Del は is_e0 == true のため除外される
/// - メインキーボードの BS / Tab / 非拡張Enter は include_shared_keys == true の場合のみ対象に含める
/// - 薄型・Mac両用テンキーの上段数字（0〜9）は include_top_row_digits == true の場合のみ対象に含める
pub fn match_numpad_key(
    scan_code: u16,
    is_e0: bool,
    vk: u16,
    include_shared_keys: bool,
    include_top_row_digits: bool,
) -> Option<&'static str> {
    // Pause キー（scan_code 0x45 / VK_PAUSE）を NumLock と誤判定しない
    if vk == VK_PAUSE {
        return None;
    }

    // 1. 物理スキャンコード優先（NumLock ON/OFF に依存しない、NumLock自体は誤作動防止のため無効）
    let by_scan = match (scan_code, is_e0) {
        (0x35, true) => Some("div"),
        (0x37, false) => Some("mul"),
        (0x47, false) => Some("7"),
        (0x48, false) => Some("8"),
        (0x49, false) => Some("9"),
        (0x4A, false) => Some("sub"),
        (0x4B, false) => Some("4"),
        (0x4C, false) => Some("5"),
        (0x4D, false) => Some("6"),
        (0x4E, false) => Some("add"),
        (0x4F, false) => Some("1"),
        (0x50, false) => Some("2"),
        (0x51, false) => Some("3"),
        (0x1C, true) => Some("ent"), // メインEnter (0x1C, false) は対象外
        (0x52, false) => Some("0"),
        (0x53, false) => Some("dot"),
        _ => None,
    };
    if by_scan.is_some() {
        return by_scan;
    }

    // 2. テンキー固有の仮想キーコードフォールバック（スキャンコード非標準のBluetoothテンキー対策）
    if let Some(id) = numpad_vk_to_key_id(vk) {
        return Some(id);
    }

    // 3. 非拡張Enterのみユーザーが明示的に有効化した場合に対象にする（Tab / BS は本体共有のため常に通常入力固定）
    if include_shared_keys && scan_code == 0x1C && !is_e0 {
        return Some("ent");
    }

    // 4. 薄型・Mac両用テンキー向け：上段数字（0〜9）をテンキーとして扱うオプション
    if include_top_row_digits {
        return top_row_digit_to_key_id(scan_code, is_e0, vk);
    }

    None
}

/// 対象テンキー由来と確定した後に呼ぶキー識別関数
/// スキャンコード優先で判定し、一致しない場合はテンキー系・NumLock OFF時の仮想キーコードへフォールバックする
pub fn identify_numpad_key(scan_code: u16, is_e0: bool, vk: u16) -> Option<&'static str> {
    if let Some(id) = scancode_to_key_id(scan_code, is_e0) {
        return Some(id);
    }
    if let Some(id) = numpad_vk_to_key_id(vk) {
        return Some(id);
    }
    match vk {
        VK_BACK => Some("bs"),
        VK_TAB => Some("tab"),
        VK_RETURN => Some("ent"),
        // NumLock OFF 時に一部テンキーが送出するナビゲーション系仮想キーコード
        VK_INSERT => Some("0"),
        VK_END => Some("1"),
        VK_DOWN => Some("2"),
        VK_NEXT => Some("3"),
        VK_LEFT => Some("4"),
        VK_RIGHT => Some("6"),
        VK_HOME => Some("7"),
        VK_UP => Some("8"),
        VK_PRIOR => Some("9"),
        VK_DELETE => Some("dot"),
        _ => None,
    }
}

/// 外付けテンキー由来と確定した入力（WM_INPUT）向けに、上段数字フォールバック込みでキーIDを特定する
pub fn identify_numpad_key_with_top_row(scan_code: u16, is_e0: bool, vk: u16) -> Option<&'static str> {
    identify_numpad_key(scan_code, is_e0, vk)
        .or_else(|| top_row_digit_to_key_id(scan_code, is_e0, vk))
}

/// パース済みマクロ手順
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedMacroStep {
    TapCombo { modifiers: Vec<u16>, key: u16 },
    DelayMs(u32),
    Text(String),
}

/// パース済みアクション定義（OS非依存の仮想キーコード表現）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedAction {
    /// 何もしない
    None,
    /// 一時レイヤー切替 MO(layer_index)
    LayerMomentary(u8),
    /// ベースレイヤー固定切替 TO(layer_index)
    LayerToggle(u8),
    /// ベースレイヤー循環切替 LAYER_NEXT (0 -> 1 -> 2 -> 0)
    LayerCycle,
    /// 単一の修飾キー（Hold向け）
    Modifier(u16),
    /// 単キーまたは修飾キー付きショートカット
    KeyCombo { modifiers: Vec<u16>, key: u16 },
    /// 連続マクロ実行
    Macro(Vec<ParsedMacroStep>),
    /// アプリ起動
    LaunchApp { path: String, args: String },
}

/// ActionType に応じてキー割り当てを ParsedAction へ変換する
pub fn parse_binding_action(
    action_type: ActionType,
    action_str: &str,
    macro_steps: &[MacroStep],
    app_cfg: Option<&AppLaunchConfig>,
) -> ParsedAction {
    match action_type {
        ActionType::Shortcut => parse_action(action_str),
        ActionType::Macro => {
            let mut parsed = Vec::new();
            for step in macro_steps {
                match step {
                    MacroStep::Key { action } => match parse_action(action) {
                        ParsedAction::KeyCombo { modifiers, key } => {
                            parsed.push(ParsedMacroStep::TapCombo { modifiers, key });
                        }
                        ParsedAction::Modifier(vk) => {
                            parsed.push(ParsedMacroStep::TapCombo {
                                modifiers: Vec::new(),
                                key: vk,
                            });
                        }
                        _ => {}
                    },
                    MacroStep::Delay { ms } => {
                        parsed.push(ParsedMacroStep::DelayMs(
                            (*ms).clamp(MIN_MACRO_DELAY_MS, MAX_MACRO_DELAY_MS),
                        ));
                    }
                    MacroStep::Text { text } => {
                        if !text.is_empty() {
                            parsed.push(ParsedMacroStep::Text(text.clone()));
                        }
                    }
                }
            }
            if parsed.is_empty() {
                ParsedAction::None
            } else {
                ParsedAction::Macro(parsed)
            }
        }
        ActionType::LaunchApp => {
            if let Some(cfg) = app_cfg {
                let path = cfg.path.trim();
                if !path.is_empty() {
                    return ParsedAction::LaunchApp {
                        path: path.to_string(),
                        args: cfg.args.trim().to_string(),
                    };
                }
            }
            ParsedAction::None
        }
    }
}

/// 指定アクション文字列がレイヤー切替系（LAYER_NEXT / TO(n) / MO(n)）かどうか判定する
pub fn is_layer_action(action: &str) -> bool {
    matches!(
        parse_action(action),
        ParsedAction::LayerCycle | ParsedAction::LayerToggle(_) | ParsedAction::LayerMomentary(_)
    )
}

// 主要な Windows 仮想キーコード定数（テスト時も非Windowsで共通利用）
pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12; // Alt
pub const VK_PAUSE: u16 = 0x13;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21; // PageUp
pub const VK_NEXT: u16 = 0x22;  // PageDown
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_DELETE: u16 = 0x2E;
pub const VK_LWIN: u16 = 0x5B;
pub const VK_OEM_PLUS: u16 = 0xBB;   // +/=
pub const VK_OEM_COMMA: u16 = 0xBC;  // ,
pub const VK_OEM_MINUS: u16 = 0xBD;  // -
pub const VK_OEM_PERIOD: u16 = 0xBE; // .
pub const VK_OEM_2: u16 = 0xBF;      // /
pub const VK_OEM_4: u16 = 0xDB;      // [
pub const VK_OEM_6: u16 = 0xDD;      // ]

/// トークン文字列を仮想キーコードに変換する
pub fn token_to_vk(token: &str) -> Option<u16> {
    let t = token.trim().to_ascii_lowercase();
    if t.is_empty() {
        return None;
    }

    // 英字 1文字 (A-Z)
    if t.len() == 1 {
        let ch = t.as_bytes()[0];
        if ch.is_ascii_lowercase() {
            return Some((ch - b'a' + b'A') as u16);
        }
        if ch.is_ascii_digit() {
            return Some(ch as u16);
        }
    }

    // ファンクションキー (F1-F12)
    if let Some(num_str) = t.strip_prefix('f') {
        if let Ok(n) = num_str.parse::<u16>() {
            if (1..=12).contains(&n) {
                return Some(0x70 + (n - 1));
            }
        }
    }

    match t.as_str() {
        "ctrl" | "control" => Some(VK_CONTROL),
        "shift" => Some(VK_SHIFT),
        "alt" => Some(VK_MENU),
        "win" | "meta" | "super" => Some(VK_LWIN),
        "space" | "spc" => Some(VK_SPACE),
        "enter" | "return" => Some(VK_RETURN),
        "esc" | "escape" => Some(VK_ESCAPE),
        "tab" => Some(VK_TAB),
        "bs" | "backspace" => Some(VK_BACK),
        "del" | "delete" => Some(VK_DELETE),
        "ins" | "insert" => Some(VK_INSERT),
        "home" => Some(VK_HOME),
        "end" => Some(VK_END),
        "pgup" | "pageup" => Some(VK_PRIOR),
        "pgdn" | "pagedown" => Some(VK_NEXT),
        "left" => Some(VK_LEFT),
        "right" => Some(VK_RIGHT),
        "up" => Some(VK_UP),
        "down" => Some(VK_DOWN),
        "pause" => Some(VK_PAUSE),
        "plus" | "+" | "=" => Some(VK_OEM_PLUS),
        "minus" | "-" => Some(VK_OEM_MINUS),
        "," | "comma" => Some(VK_OEM_COMMA),
        "." | "period" => Some(VK_OEM_PERIOD),
        "/" | "slash" => Some(VK_OEM_2),
        "[" | "lbracket" => Some(VK_OEM_4),
        "]" | "rbracket" => Some(VK_OEM_6),
        _ => None,
    }
}

/// 指定VKが修飾キーかどうか判定する
pub fn is_modifier_vk(vk: u16) -> bool {
    matches!(vk, VK_CONTROL | VK_SHIFT | VK_MENU | VK_LWIN)
}

/// アクション文字列（例: "Ctrl+Z", "Ctrl+Shift+S", "Ctrl", "MO(1)", "B", "None"）をパースする
pub fn parse_action(raw: &str) -> ParsedAction {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return ParsedAction::None;
    }

    // レイヤー循環切替 / 固定切替 / 一時切替
    let upper = trimmed.to_ascii_uppercase();
    if upper == "LAYER_NEXT" {
        return ParsedAction::LayerCycle;
    }
    if let Some(rest) = upper.strip_prefix("TO(") {
        if let Some(num_str) = rest.strip_suffix(')') {
            if let Ok(layer_idx) = num_str.trim().parse::<u8>() {
                if layer_idx <= 2 {
                    return ParsedAction::LayerToggle(layer_idx);
                }
            }
        }
        return ParsedAction::None;
    }
    if let Some(rest) = upper.strip_prefix("MO(") {
        if let Some(num_str) = rest.strip_suffix(')') {
            if let Ok(layer_idx) = num_str.trim().parse::<u8>() {
                if layer_idx <= 2 {
                    return ParsedAction::LayerMomentary(layer_idx);
                }
            }
        }
        return ParsedAction::None;
    }

    // 記号 "+" 単体のみの場合は VK_OEM_PLUS として扱う
    if trimmed == "+" {
        return ParsedAction::KeyCombo {
            modifiers: Vec::new(),
            key: VK_OEM_PLUS,
        };
    }

    // "Ctrl++" や "Ctrl+-" を安全に分割する
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = trimmed.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '+' {
            if current.is_empty() && !parts.is_empty() {
                // 連続した '+' は記号プラスキーを意味する
                parts.push("+".to_string());
                i += 1;
                continue;
            }
            if !current.trim().is_empty() {
                parts.push(current.trim().to_string());
            }
            current.clear();
        } else {
            current.push(chars[i]);
        }
        i += 1;
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }

    if parts.is_empty() {
        return ParsedAction::None;
    }

    // 単一トークンが修飾キーなら Modifier として返す（Holdでの修飾キー動作）
    if parts.len() == 1 {
        if let Some(vk) = token_to_vk(&parts[0]) {
            if is_modifier_vk(vk) {
                return ParsedAction::Modifier(vk);
            }
            return ParsedAction::KeyCombo {
                modifiers: Vec::new(),
                key: vk,
            };
        }
        return ParsedAction::None;
    }

    let mut modifiers = Vec::new();
    let mut main_key: Option<u16> = None;

    for (idx, part) in parts.iter().enumerate() {
        if let Some(vk) = token_to_vk(part) {
            if idx + 1 < parts.len() && is_modifier_vk(vk) {
                if !modifiers.contains(&vk) {
                    modifiers.push(vk);
                }
            } else {
                main_key = Some(vk);
            }
        }
    }

    match main_key {
        Some(key) => ParsedAction::KeyCombo { modifiers, key },
        None => ParsedAction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scancode_mapping() {
        assert_eq!(scancode_to_key_id(0x47, false), Some("7"));
        assert_eq!(scancode_to_key_id(0x35, true), Some("div"));
        assert_eq!(scancode_to_key_id(0x1C, true), Some("ent"));
        assert_eq!(scancode_to_key_id(0x52, false), Some("0"));
        assert_eq!(scancode_to_key_id(0x1E, false), None); // Aキーは対象外
    }

    #[test]
    fn test_match_numpad_key_protects_main_keyboard() {
        // テンキー固有キー（NumLock ON / OFF どちらでも識別、NumLock自体は完全無効化）
        assert_eq!(match_numpad_key(0x45, false, 0x90, false, false), None);
        assert_eq!(match_numpad_key(0x35, true, 0x6F, false, false), Some("div"));
        assert_eq!(match_numpad_key(0x37, false, 0x6A, false, false), Some("mul"));
        assert_eq!(match_numpad_key(0x47, false, 0x67, false, false), Some("7"));
        assert_eq!(match_numpad_key(0x47, false, VK_HOME, false, false), Some("7"));
        assert_eq!(match_numpad_key(0x48, false, VK_UP, false, false), Some("8"));
        assert_eq!(match_numpad_key(0x4A, false, 0x6D, false, false), Some("sub"));
        assert_eq!(match_numpad_key(0x4E, false, 0x6B, false, false), Some("add"));
        assert_eq!(match_numpad_key(0x1C, true, VK_RETURN, false, false), Some("ent"));
        assert_eq!(match_numpad_key(0x52, false, 0x60, false, false), Some("0"));
        assert_eq!(match_numpad_key(0x53, false, VK_DELETE, false, false), Some("dot"));
        // スキャンコードが0でもテンキー専用VKなら識別
        assert_eq!(match_numpad_key(0x00, false, 0x65, false, false), Some("5"));
        // NumLock OFF 時の VK_CLEAR もテンキー固有キーとして識別
        assert_eq!(match_numpad_key(0x00, false, 0x0C, false, false), Some("5"));

        // メインキーボード固有キーは絶対に誤遮断しない
        assert_eq!(match_numpad_key(0x47, true, VK_HOME, false, false), None);
        assert_eq!(match_numpad_key(0x48, true, VK_UP, false, false), None);
        assert_eq!(match_numpad_key(0x53, true, VK_DELETE, false, false), None);
        assert_eq!(match_numpad_key(0x1C, false, VK_RETURN, false, false), None);
        assert_eq!(match_numpad_key(0x45, false, VK_PAUSE, false, false), None);
        assert_eq!(match_numpad_key(0x1E, false, b'A' as u16, false, false), None);

        // BS / Tab は本体キーボード共有のため常に素通し固定、非拡張Enterのみオプション有効化時に対象
        assert_eq!(match_numpad_key(0x0E, false, VK_BACK, false, false), None);
        assert_eq!(match_numpad_key(0x0F, false, VK_TAB, false, false), None);
        assert_eq!(match_numpad_key(0x0E, false, VK_BACK, true, false), None);
        assert_eq!(match_numpad_key(0x0F, false, VK_TAB, true, false), None);
        assert_eq!(match_numpad_key(0x1C, false, VK_RETURN, false, false), None);
        assert_eq!(match_numpad_key(0x1C, false, VK_RETURN, true, false), Some("ent"));

        // 上段数字（0〜9）はデフォルトOFF、有効化時のみ対象
        assert_eq!(match_numpad_key(0x08, false, b'7' as u16, false, false), None);
        assert_eq!(match_numpad_key(0x0B, false, b'0' as u16, false, false), None);
        assert_eq!(match_numpad_key(0x08, false, b'7' as u16, false, true), Some("7"));
        assert_eq!(match_numpad_key(0x0B, false, b'0' as u16, false, true), Some("0"));
        assert_eq!(match_numpad_key(0x00, false, b'3' as u16, false, true), Some("3"));
    }

    #[test]
    fn test_identify_numpad_key_fallbacks() {
        // スキャンコード優先
        assert_eq!(identify_numpad_key(0x47, false, VK_HOME), Some("7"));
        // 特殊スキャンコード + 標準テンキーVK（NumLockは無効）
        assert_eq!(identify_numpad_key(0x00, false, 0x90), None);
        assert_eq!(identify_numpad_key(0x00, false, 0x6F), Some("div"));
        assert_eq!(identify_numpad_key(0x00, false, 0x60), Some("0"));
        // NumLock OFF 時のナビゲーションVKフォールバック
        assert_eq!(identify_numpad_key(0x00, true, VK_CLEAR_TEST), Some("5"));
        assert_eq!(identify_numpad_key(0x00, true, VK_INSERT), Some("0"));
        assert_eq!(identify_numpad_key(0x00, true, VK_DELETE), Some("dot"));
        assert_eq!(identify_numpad_key(0x00, true, VK_END), Some("1"));
        // 未対応キーは None（ただしフック側では遮断対象）
        assert_eq!(identify_numpad_key(0x00, false, 0xB7), None);
    }

    #[test]
    fn test_identify_numpad_key_with_top_row() {
        assert_eq!(identify_numpad_key_with_top_row(0x47, false, VK_HOME), Some("7"));
        assert_eq!(identify_numpad_key_with_top_row(0x08, false, b'7' as u16), Some("7"));
        assert_eq!(identify_numpad_key_with_top_row(0x00, false, b'0' as u16), Some("0"));
        assert_eq!(identify_numpad_key_with_top_row(0x1E, false, b'A' as u16), None);
    }

    const VK_CLEAR_TEST: u16 = 0x0C;

    #[test]
    fn test_parse_action_variants() {
        assert_eq!(parse_action(""), ParsedAction::None);
        assert_eq!(parse_action("None"), ParsedAction::None);
        assert_eq!(parse_action("MO(1)"), ParsedAction::LayerMomentary(1));
        assert_eq!(parse_action("mo(2)"), ParsedAction::LayerMomentary(2));
        assert_eq!(parse_action("MO(9)"), ParsedAction::None);
        assert_eq!(parse_action("TO(1)"), ParsedAction::LayerToggle(1));
        assert_eq!(parse_action("to(2)"), ParsedAction::LayerToggle(2));
        assert_eq!(parse_action("TO(5)"), ParsedAction::None);
        assert_eq!(parse_action("LAYER_NEXT"), ParsedAction::LayerCycle);
        assert_eq!(parse_action("layer_next"), ParsedAction::LayerCycle);
        assert_eq!(parse_action("Ctrl"), ParsedAction::Modifier(VK_CONTROL));
        assert_eq!(parse_action("Shift"), ParsedAction::Modifier(VK_SHIFT));
        assert_eq!(
            parse_action("Ctrl+Z"),
            ParsedAction::KeyCombo {
                modifiers: vec![VK_CONTROL],
                key: b'Z' as u16
            }
        );
        assert_eq!(
            parse_action("Ctrl+Shift+S"),
            ParsedAction::KeyCombo {
                modifiers: vec![VK_CONTROL, VK_SHIFT],
                key: b'S' as u16
            }
        );
        assert_eq!(
            parse_action("Ctrl++"),
            ParsedAction::KeyCombo {
                modifiers: vec![VK_CONTROL],
                key: VK_OEM_PLUS
            }
        );
    }

    #[test]
    fn test_is_layer_action() {
        assert!(is_layer_action("LAYER_NEXT"));
        assert!(is_layer_action("TO(1)"));
        assert!(is_layer_action("MO(2)"));
        assert!(!is_layer_action("None"));
        assert!(!is_layer_action("Tab"));
        assert!(!is_layer_action("Ctrl+Z"));
    }

    #[test]
    fn test_parse_binding_action_variants() {
        // Shortcut
        assert_eq!(
            parse_binding_action(ActionType::Shortcut, "Ctrl+C", &[], None),
            ParsedAction::KeyCombo {
                modifiers: vec![VK_CONTROL],
                key: b'C' as u16,
            }
        );

        // Macro（修飾キー単体はタップ化、無効キー・空テキストは除外、待機時間はクランプ）
        let steps = vec![
            MacroStep::Key { action: "Ctrl+C".into() },
            MacroStep::Key { action: "Shift".into() },
            MacroStep::Key { action: "INVALID".into() },
            MacroStep::Delay { ms: 2 },
            MacroStep::Text { text: "Hello".into() },
            MacroStep::Text { text: "".into() },
        ];
        assert_eq!(
            parse_binding_action(ActionType::Macro, "", &steps, None),
            ParsedAction::Macro(vec![
                ParsedMacroStep::TapCombo {
                    modifiers: vec![VK_CONTROL],
                    key: b'C' as u16,
                },
                ParsedMacroStep::TapCombo {
                    modifiers: vec![],
                    key: VK_SHIFT,
                },
                ParsedMacroStep::DelayMs(MIN_MACRO_DELAY_MS),
                ParsedMacroStep::Text("Hello".into()),
            ])
        );

        // 空マクロ -> None
        assert_eq!(
            parse_binding_action(ActionType::Macro, "Ctrl+Z", &[], None),
            ParsedAction::None
        );

        // LaunchApp
        let app_cfg = AppLaunchConfig {
            path: r" C:\Windows\System32\notepad.exe ".into(),
            args: " test.txt ".into(),
        };
        assert_eq!(
            parse_binding_action(ActionType::LaunchApp, "", &[], Some(&app_cfg)),
            ParsedAction::LaunchApp {
                path: r"C:\Windows\System32\notepad.exe".into(),
                args: "test.txt".into(),
            }
        );

        // 空パス -> None
        let empty_app = AppLaunchConfig::default();
        assert_eq!(
            parse_binding_action(ActionType::LaunchApp, "Ctrl+Z", &[], Some(&empty_app)),
            ParsedAction::None
        );
        assert_eq!(
            parse_binding_action(ActionType::LaunchApp, "Ctrl+Z", &[], None),
            ParsedAction::None
        );
    }
}
