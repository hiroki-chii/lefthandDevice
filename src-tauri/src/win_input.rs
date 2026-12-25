//! Windows向け Bluetoothテンキー分離エンジン
//! - WH_KEYBOARD_LL が WM_INPUT より先に同期実行される Windows 仕様を踏まえ、
//!   接続中・稼働中はテンキー固有17キーを待機0msで即時遮断してショートカット／Mod-Tap を発動
//! - SendInput には MapVirtualKeyW で取得したスキャンコード（wScan）を付与して互換性を確保
//! - 自動検出（学習モード）と接続状態監視は Raw Input 専用スレッド（WM_INPUT / WM_INPUT_DEVICE_CHANGE）で実行
//! - 緊急解除ホットキー (Ctrl + Alt + Pause) および一時停止・終了時の修飾キー全解放に対応

use crate::config::AppConfig;
use crate::mod_tap::KeyStateEvent;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

/// 現在の UNIX エポックミリ秒を返す
pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// キーボードの接続種別
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectionKind {
    Bluetooth,
    UsbExternal,
    Internal,
    Virtual,
}

impl ConnectionKind {
    /// 一覧の並び順優先度（Bluetooth → USB外付け → 内蔵 → 仮想）
    pub fn sort_rank(self) -> u8 {
        match self {
            ConnectionKind::Bluetooth => 0,
            ConnectionKind::UsbExternal => 1,
            ConnectionKind::Internal => 2,
            ConnectionKind::Virtual => 3,
        }
    }

    /// 外付けデバイスかどうか
    pub fn is_external(self) -> bool {
        matches!(self, ConnectionKind::Bluetooth | ConnectionKind::UsbExternal)
    }
}

/// UIへ公開する入力デバイス情報
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputDeviceInfo {
    pub device_path: String,
    pub display_name: String,
    pub vid_pid: String,
    pub is_bluetooth: bool,
    pub connection_kind: ConnectionKind,
    pub is_external: bool,
    pub connected: bool,
}

/// 接続確認（診断）結果
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionCheckResult {
    pub has_registered_device: bool,
    pub device_name: Option<String>,
    pub connection_kind: Option<ConnectionKind>,
    pub os_connected: bool,
    pub hook_active: bool,
    pub paused: bool,
    pub last_input_at_ms: Option<u64>,
    pub last_input_key: Option<String>,
    pub external_device_count: usize,
    pub summary: String,
}

/// テンキー疎通アクティビティ通知（メモリ上のみ、ディスク非保存）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceActivityEvent {
    pub timestamp_ms: u64,
    pub key_label: String,
    pub key_id: Option<String>,
    pub active_layer: u8,
    pub base_layer: u8,
}

/// リアルタイム入力診断イベント（最新1件をメモリ上でUI表示するのみ、ディスク非保存）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyDebugEvent {
    pub scan_code: u16,
    pub vk_code: u16,
    pub is_e0: bool,
    pub active: bool,
    pub paused: bool,
    pub device_connected: bool,
    pub has_device: bool,
    pub matched_key_id: Option<String>,
    pub active_layer: u8,
    pub base_layer: u8,
    pub from_target_device: bool,
    pub raw_fallback: bool,
    pub hook_missed: bool,
    pub device_name: Option<String>,
    pub device_path: Option<String>,
}

/// 直近150ms以内に WH_KEYBOARD_LL が同じキー・同じ方向（押下/解放）を実際に処理したか判定する
pub fn is_ll_recently_handled(
    last: Option<(std::time::Instant, u16, u16, bool)>,
    now: std::time::Instant,
    scan_code: u16,
    vk_code: u16,
    is_up: bool,
) -> bool {
    let Some((handled_at, sc, vk, last_is_up)) = last else {
        return false;
    };
    last_is_up == is_up
        && now.saturating_duration_since(handled_at).as_millis() <= 150
        && (sc == scan_code || vk == vk_code)
}

/// SendInput 送出時に左右未区別の修飾キーを左修飾キーの明示コードへ正規化する
pub fn normalize_send_vk(vk: u16) -> u16 {
    match vk {
        0x11 => 0xA2, // VK_CONTROL -> VK_LCONTROL
        0x10 => 0xA0, // VK_SHIFT   -> VK_LSHIFT
        0x12 => 0xA4, // VK_MENU    -> VK_LMENU
        other => other,
    }
}

/// アクション列から KeyUp のみ抽出する（フォールバック経路で二重入力を防ぎつつ張り付きを防止）
pub fn extract_key_up_actions(
    actions: &[crate::mod_tap::OutputAction],
) -> Vec<crate::mod_tap::OutputAction> {
    actions
        .iter()
        .filter(|act| matches!(act, crate::mod_tap::OutputAction::KeyUp(_)))
        .cloned()
        .collect()
}

/// パス内に含まれる Bluetooth HID クラス（00001124 / 00001812）を返す
fn extract_bt_hid_class(upper_path: &str) -> Option<&'static str> {
    if upper_path.contains("00001124") {
        Some("00001124")
    } else if upper_path.contains("00001812") {
        Some("00001812")
    } else {
        None
    }
}

/// 候補デバイスが登録済み対象テンキーと同一または再接続後の関連デバイスか判定する
pub fn is_device_match(
    candidate: &InputDeviceInfo,
    target_path: &str,
    all_devices: &[InputDeviceInfo],
) -> bool {
    if target_path.trim().is_empty() {
        return false;
    }
    if candidate.device_path.eq_ignore_ascii_case(target_path) {
        return true;
    }
    if !candidate.is_external {
        return false;
    }
    let target_info = classify_and_format_device(target_path);
    // 双方の VID/PID が非空で一致する場合は再接続でパスが変わっても同一機種と判定
    if !target_info.vid_pid.is_empty()
        && !candidate.vid_pid.is_empty()
        && candidate.vid_pid.eq_ignore_ascii_case(&target_info.vid_pid)
    {
        return true;
    }
    // Bluetooth 3.0 HID (TK-TBP020 等) で VID/PID が欠落するパス・スリープ復帰時の揺らぎ対策
    if candidate.connection_kind == ConnectionKind::Bluetooth
        && target_info.connection_kind == ConnectionKind::Bluetooth
    {
        let bt_count = all_devices
            .iter()
            .filter(|d| d.connection_kind == ConnectionKind::Bluetooth)
            .count();
        if bt_count == 1 {
            return true;
        }
        if target_info.vid_pid.is_empty() {
            let t_upper = target_path.to_ascii_uppercase();
            let c_upper = candidate.device_path.to_ascii_uppercase();
            if let (Some(tc), Some(cc)) = (
                extract_bt_hid_class(&t_upper),
                extract_bt_hid_class(&c_upper),
            ) {
                if tc == cc {
                    return true;
                }
            }
        }
    }
    false
}

/// 対象テンキーが現在接続中かどうかを判定する（完全一致 → VID/PID → Bluetooth フォールバック）
pub fn is_target_device_connected(devices: &[InputDeviceInfo], target_path: Option<&str>) -> bool {
    let Some(target) = target_path else {
        return false;
    };
    if target.trim().is_empty() {
        return false;
    }
    devices.iter().any(|d| is_device_match(d, target, devices))
}

/// レイヤー切替通知（ベースレイヤーと一時レイヤーを正確に同期）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayerChangedEvent {
    pub active_layer: u8,
    pub base_layer: u8,
}

/// エンジン稼働状態（UI同期用）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub paused: bool,
    pub detecting: bool,
    pub device_connected: bool,
    pub active_layer: u8,
    pub base_layer: u8,
    pub hook_active: bool,
}

/// 共有アプリ状態
pub struct SharedEngineState {
    pub config: AppConfig,
    pub paused: bool,
    pub detecting: bool,
    pub device_connected: bool,
    pub base_layer: u8,
    pub active_layer: u8,
    pub hook_active: bool,
    pub hook_error: Option<String>,
    pub last_input_at_ms: Option<u64>,
    pub last_input_key: Option<String>,
    /// 直近で WH_KEYBOARD_LL が実際に処理・遮断した (時刻, scan_code, vk_code, is_up)
    pub ll_last_handled: Option<(std::time::Instant, u16, u16, bool)>,
    pub startup_notice: Option<String>,
    pub stop_flag: bool,
}

impl SharedEngineState {
    pub fn snapshot(&self) -> EngineStatus {
        EngineStatus {
            paused: self.paused,
            detecting: self.detecting,
            device_connected: self.device_connected,
            active_layer: self.active_layer,
            base_layer: self.base_layer,
            hook_active: self.hook_active,
        }
    }
}

/// 指定マーカー直後の16進文字列から末尾4桁を抽出する（BT形式 VID&0204E8_PID&7021 にも対応）
fn extract_hex_id(upper_path: &str, marker: &str) -> Option<String> {
    let idx = upper_path.find(marker)?;
    let rest = &upper_path[idx + marker.len()..];
    let hex: String = rest
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    if hex.len() >= 4 {
        Some(hex[hex.len() - 4..].to_string())
    } else if !hex.is_empty() {
        Some(hex)
    } else {
        None
    }
}

/// 生のデバイスパスから接続種別（Bluetooth / USB外付け / 内蔵 / 仮想）とVID/PIDを分類する
pub fn classify_and_format_device(path: &str) -> InputDeviceInfo {
    let upper = path.to_ascii_uppercase();

    let is_virtual = upper.contains("ROOT#")
        || upper.contains("SWD#")
        || upper.contains("RDP_KBD")
        || upper.contains("TERMINAL_SERVER");

    let is_internal = upper.contains("ACPI#")
        || upper.contains("HID#ACPI")
        || upper.contains("HID#MSFT")
        || upper.contains("HID#ELAN")
        || upper.contains("HID#SYN")
        || upper.contains("HID#INT")
        || upper.contains("HID#DLLK")
        || upper.contains("HID#ITE");

    let is_bt = upper.contains("00001812")
        || upper.contains("00001124")
        || upper.contains("BTHLE")
        || upper.contains("BTHENUM")
        || upper.contains("BLUETOOTH");

    // Bluetooth パスが ACPI/MSFT 等の文字列を含んで内蔵と誤分類されないよう Bluetooth を優先判定
    let connection_kind = if is_virtual {
        ConnectionKind::Virtual
    } else if is_bt {
        ConnectionKind::Bluetooth
    } else if is_internal {
        ConnectionKind::Internal
    } else if upper.contains("HID#") || upper.contains("USB#") {
        ConnectionKind::UsbExternal
    } else {
        ConnectionKind::Internal
    };

    let vid = extract_hex_id(&upper, "VID_").or_else(|| extract_hex_id(&upper, "VID&"));
    let pid = extract_hex_id(&upper, "PID_").or_else(|| extract_hex_id(&upper, "PID&"));
    let vid_pid = match (vid, pid) {
        (Some(v), Some(p)) => format!("{}:{}", v, p),
        _ => String::new(),
    };

    let display_name = match connection_kind {
        ConnectionKind::Bluetooth => {
            if !vid_pid.is_empty() {
                format!("Bluetooth キーボード / テンキー ({})", vid_pid)
            } else {
                "Bluetooth キーボード / テンキー".to_string()
            }
        }
        ConnectionKind::UsbExternal => {
            if !vid_pid.is_empty() {
                format!("USB 外付けキーボード / テンキー ({})", vid_pid)
            } else {
                "USB 外付けキーボード / テンキー".to_string()
            }
        }
        ConnectionKind::Internal => "PC本体内蔵キーボード".to_string(),
        ConnectionKind::Virtual => "仮想 / リモートキーボード".to_string(),
    };

    InputDeviceInfo {
        device_path: path.to_string(),
        display_name,
        vid_pid,
        is_bluetooth: connection_kind == ConnectionKind::Bluetooth,
        connection_kind,
        is_external: connection_kind.is_external(),
        connected: true,
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use crate::keycode::{
        identify_numpad_key_with_top_row, match_numpad_key, ParsedMacroStep, NUMPAD_KEYS,
        VK_CONTROL, VK_MENU, VK_PAUSE, VK_RETURN, VK_TAB,
    };
    use crate::mod_tap::{EngineOutput, ModTapEngine, OutputAction};
    use std::ffi::OsString;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStringExt;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::mpsc::{self, Sender};
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    /// マクロ実行キャンセル用世代番号（一時停止・緊急停止・切断・終了で加算）
    static MACRO_GENERATION: AtomicU64 = AtomicU64::new(0);
    /// マクロ多重実行防止フラグ（文字混在を防止）
    static MACRO_RUNNING: AtomicBool = AtomicBool::new(false);
    /// アプリ起動の連続誤発火防止用タイムスタンプ
    static LAST_LAUNCH: OnceLock<Mutex<Option<(Instant, String)>>> = OnceLock::new();

    /// 実行中のマクロを安全に中断させる
    fn cancel_running_macro() {
        MACRO_GENERATION.fetch_add(1, Ordering::SeqCst);
    }

    /// マクロ実行完了時に必ず実行中フラグを戻すガード
    struct MacroRunGuard;
    impl Drop for MacroRunGuard {
        fn drop(&mut self) {
            MACRO_RUNNING.store(false, Ordering::SeqCst);
        }
    }

    /// NumLock 信号かどうか（Pause キーは除外）
    fn is_numlock_key(scan_code: u16, vk: u16) -> bool {
        vk == 0x90 || (scan_code == 0x45 && vk != VK_PAUSE)
    }
    use tauri::Emitter;
    use windows::core::w;
    use windows::Win32::Foundation::{HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::ProcessStatus::GetProcessImageFileNameW;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
        KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        MAPVK_VK_TO_VSC, VIRTUAL_KEY,
    };
    use windows::Win32::UI::Input::{
        GetRawInputData, GetRawInputDeviceInfoW, GetRawInputDeviceList, RegisterRawInputDevices,
        HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTDEVICELIST, RIDEV_DEVNOTIFY, RIDEV_INPUTSINK,
        RIDI_DEVICENAME, RID_INPUT, RIM_TYPEKEYBOARD,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetForegroundWindow,
        GetMessageW, GetWindowThreadProcessId, PostMessageW, RegisterClassW, SetTimer,
        SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, HHOOK, HWND_MESSAGE,
        KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, LLKHF_UP, MSG, WH_KEYBOARD_LL, WM_APP,
        WM_DESTROY, WM_INPUT, WM_INPUT_DEVICE_CHANGE, WM_QUIT, WM_TIMER, WNDCLASSW,
    };

    /// 自身が送出した SendInput を識別するマジックタグ
    const INJECTED_MAGIC_TAG: usize = 0x4C48_4E50;
    /// Mod-Tap 定期判定タイマーID（10ms間隔）
    const TIMER_MODTAP_ID: usize = 1;
    /// スレッドBへの自動再フック要求メッセージ
    const WM_APP_REHOOK: u32 = WM_APP + 1;
    /// デバイス変化通知定数
    const GIDC_ARRIVAL: usize = 1;
    const GIDC_REMOVAL: usize = 2;

    /// 自動再フックの連打防止タイムスタンプ
    static LAST_REHOOK_AT: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
    /// スレッドBで保持している現在の HHOOK（終了時・再フック時に安全に解除）
    static HOOK_HANDLE: OnceLock<Mutex<Option<isize>>> = OnceLock::new();

    /// Mod-Tap エンジン出力を共有状態へ反映し、ワーカースレッドへ非同期送出する
    fn dispatch_engine_output(
        ctx: &HookContext,
        out: EngineOutput,
        key_up_only: bool,
        fallback_layers: (u8, u8),
        ll_record: Option<(Instant, u16, u16, bool)>,
    ) -> (u8, u8) {
        let (prev_active, prev_base) = if let Ok(mut s) = ctx.shared.lock() {
            let prev = (s.active_layer, s.base_layer);
            s.active_layer = out.active_layer;
            s.base_layer = out.base_layer;
            if let Some(rec) = ll_record {
                s.ll_last_handled = Some(rec);
            }
            prev
        } else {
            fallback_layers
        };

        let actions_to_send = if key_up_only {
            extract_key_up_actions(&out.actions)
        } else {
            out.actions
        };
        if !actions_to_send.is_empty() {
            let _ = ctx.worker_tx.send(WorkerJob::SendActions(actions_to_send));
        }
        if !out.ui_events.is_empty() {
            let _ = ctx.worker_tx.send(WorkerJob::EmitKeyStates(out.ui_events));
        }
        if prev_active != out.active_layer || prev_base != out.base_layer {
            let _ = ctx.worker_tx.send(WorkerJob::EmitLayerChanged {
                active_layer: out.active_layer,
                base_layer: out.base_layer,
            });
        }
        (out.active_layer, out.base_layer)
    }

    /// WH_KEYBOARD_LL を登録する（公式推奨の hmod = NULL を優先し、失敗時のみ hmod 指定で再試行）
    unsafe fn install_ll_hook(hmod: HINSTANCE) -> windows::core::Result<HHOOK> {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), HINSTANCE::default(), 0)
            .or_else(|_| SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hmod, 0))
    }

    /// スレッドBへ自動再フックを非同期要求する（最短3秒間隔でデバウンス）
    fn request_rehook_debounced() {
        let gate = LAST_REHOOK_AT.get_or_init(|| Mutex::new(None));
        let should_post = {
            let Ok(mut last) = gate.lock() else {
                return;
            };
            let now = Instant::now();
            if last.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_secs(3)) {
                false
            } else {
                *last = Some(now);
                true
            }
        };
        if !should_post {
            return;
        }
        if let Some(hwnd_mutex) = HOOK_HWND.get() {
            if let Ok(h) = hwnd_mutex.lock() {
                if *h != 0 {
                    unsafe {
                        let _ = PostMessageW(
                            HWND(*h as *mut _),
                            WM_APP_REHOOK,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                }
            }
        }
    }

    /// フック外ワーカースレッドへ非同期委譲するジョブ（フック遅延・強制解除を完全防止）
    enum WorkerJob {
        SendActions(Vec<OutputAction>),
        EmitKeyStates(Vec<KeyStateEvent>),
        EmitLayerChanged { active_layer: u8, base_layer: u8 },
        EmitDeviceActivity(DeviceActivityEvent),
        EmitKeyDebug(KeyDebugEvent),
        EmitStatus(EngineStatus),
        Stop,
    }

    struct HookContext {
        shared: Arc<Mutex<SharedEngineState>>,
        engine: ModTapEngine,
        worker_tx: Sender<WorkerJob>,
    }

    struct RawContext {
        app: AppHandle,
        shared: Arc<Mutex<SharedEngineState>>,
    }

    static RAW_CTX: OnceLock<Mutex<RawContext>> = OnceLock::new();
    static HOOK_CTX: OnceLock<Mutex<HookContext>> = OnceLock::new();
    static RAW_HWND: OnceLock<Mutex<isize>> = OnceLock::new();
    static HOOK_HWND: OnceLock<Mutex<isize>> = OnceLock::new();

    /// Raw Input デバイスハンドルからデバイスパスを取得する
    unsafe fn get_device_path(hdevice: HANDLE) -> Option<String> {
        let mut len: u32 = 0;
        let res = GetRawInputDeviceInfoW(hdevice, RIDI_DEVICENAME, None, &mut len);
        if res == u32::MAX || len == 0 {
            return None;
        }
        let mut buf: Vec<u16> = vec![0; len as usize];
        let copied = GetRawInputDeviceInfoW(
            hdevice,
            RIDI_DEVICENAME,
            Some(buf.as_mut_ptr() as *mut _),
            &mut len,
        );
        if copied == u32::MAX || copied == 0 {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(OsString::from_wide(&buf[..end]).to_string_lossy().into_owned())
    }

    /// 接続中のキーボード系デバイス一覧を取得する
    pub fn enumerate_keyboard_devices() -> Vec<InputDeviceInfo> {
        let mut result = Vec::new();
        unsafe {
            let mut count: u32 = 0;
            let elem_size = size_of::<RAWINPUTDEVICELIST>() as u32;
            if GetRawInputDeviceList(None, &mut count, elem_size) == u32::MAX || count == 0 {
                return result;
            }
            let mut list: Vec<RAWINPUTDEVICELIST> = vec![
                RAWINPUTDEVICELIST {
                    hDevice: HANDLE::default(),
                    dwType: windows::Win32::UI::Input::RID_DEVICE_INFO_TYPE(0),
                };
                count as usize
            ];
            let filled = GetRawInputDeviceList(Some(list.as_mut_ptr()), &mut count, elem_size);
            if filled == u32::MAX {
                return result;
            }
            for item in list.iter().take(filled as usize) {
                if item.dwType == RIM_TYPEKEYBOARD {
                    if let Some(path) = get_device_path(item.hDevice) {
                        if !result.iter().any(|d: &InputDeviceInfo| d.device_path == path) {
                            result.push(classify_and_format_device(&path));
                        }
                    }
                }
            }
        }
        // Bluetooth → USB外付け → 内蔵 → 仮想 の順に並べる
        result.sort_by_key(|d| d.connection_kind.sort_rank());
        result
    }

    /// 拡張キーフラグが必要かどうか
    fn is_extended_vk(vk: u16) -> bool {
        matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C)
    }

    /// 単一キーの SendInput 送信（修飾キーは左明示VKへ正規化し、wScan を付与して張り付きと反応漏れを防止）
    fn send_vk(vk: u16, up: bool) {
        let target_vk = normalize_send_vk(vk);
        let mut flags = KEYBD_EVENT_FLAGS(0);
        if up {
            flags |= KEYEVENTF_KEYUP;
        }
        if is_extended_vk(target_vk) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        let scan = unsafe { MapVirtualKeyW(target_vk as u32, MAPVK_VK_TO_VSC) as u16 };
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(target_vk),
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: INJECTED_MAGIC_TAG,
                },
            },
        };
        unsafe {
            let _ = SendInput(&[input], size_of::<INPUT>() as i32);
        }
    }

    /// UTF-16 コードユニットを Unicode 入力として送出する（IME状態に依存せず日本語も入力可）
    fn send_unicode_unit(unit: u16, up: bool) {
        let mut flags = KEYEVENTF_UNICODE;
        if up {
            flags |= KEYEVENTF_KEYUP;
        }
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: unit,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: INJECTED_MAGIC_TAG,
                },
            },
        };
        unsafe {
            let _ = SendInput(&[input], size_of::<INPUT>() as i32);
        }
    }

    /// キャンセル世代を確認しつつ20ms単位でスリープする（中断されたら false）
    fn sleep_with_cancel(total_ms: u32, gen: u64) -> bool {
        let mut remaining = total_ms;
        while remaining > 0 {
            if MACRO_GENERATION.load(Ordering::SeqCst) != gen {
                return false;
            }
            let chunk = remaining.min(20);
            std::thread::sleep(Duration::from_millis(chunk as u64));
            remaining -= chunk;
        }
        MACRO_GENERATION.load(Ordering::SeqCst) == gen
    }

    /// 別スレッド上でマクロ手順を順次実行する（中断時は修飾キーを安全に解放）
    fn run_macro_steps(steps: Vec<ParsedMacroStep>, gen: u64) {
        let _guard = MacroRunGuard;
        for step in steps {
            if MACRO_GENERATION.load(Ordering::SeqCst) != gen {
                return;
            }
            match step {
                ParsedMacroStep::TapCombo { modifiers, key } => {
                    for &m in &modifiers {
                        send_vk(m, false);
                    }
                    if !sleep_with_cancel(5, gen) {
                        for &m in modifiers.iter().rev() {
                            send_vk(m, true);
                        }
                        return;
                    }
                    send_vk(key, false);
                    send_vk(key, true);
                    for &m in modifiers.iter().rev() {
                        send_vk(m, true);
                    }
                    if !sleep_with_cancel(15, gen) {
                        return;
                    }
                }
                ParsedMacroStep::DelayMs(ms) => {
                    if !sleep_with_cancel(ms, gen) {
                        return;
                    }
                }
                ParsedMacroStep::Text(text) => {
                    let mut utf16_buf = [0u16; 2];
                    for ch in text.chars() {
                        if MACRO_GENERATION.load(Ordering::SeqCst) != gen {
                            return;
                        }
                        match ch {
                            '\r' => continue,
                            '\n' => {
                                send_vk(VK_RETURN, false);
                                send_vk(VK_RETURN, true);
                            }
                            '\t' => {
                                send_vk(VK_TAB, false);
                                send_vk(VK_TAB, true);
                            }
                            c => {
                                for &mut unit in c.encode_utf16(&mut utf16_buf) {
                                    send_unicode_unit(unit, false);
                                    send_unicode_unit(unit, true);
                                }
                            }
                        }
                        if !sleep_with_cancel(2, gen) {
                            return;
                        }
                    }
                }
            }
        }
    }

    /// 出力アクション列を OS へ送出する（マクロ・アプリ起動は非同期でワーカースレッドをブロックしない）
    fn execute_actions(actions: Vec<OutputAction>, app: &AppHandle) {
        for act in actions {
            match act {
                OutputAction::KeyDown(vk) => send_vk(vk, false),
                OutputAction::KeyUp(vk) => send_vk(vk, true),
                OutputAction::TapCombo { modifiers, key } => {
                    for &m in &modifiers {
                        send_vk(m, false);
                    }
                    send_vk(key, false);
                    send_vk(key, true);
                    for &m in modifiers.iter().rev() {
                        send_vk(m, true);
                    }
                }
                OutputAction::RunMacro(steps) => {
                    if steps.is_empty() {
                        continue;
                    }
                    if MACRO_RUNNING
                        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                        .is_err()
                    {
                        // 既にマクロ実行中の場合は文字混在防止のため多重起動をスキップ
                        continue;
                    }
                    let gen = MACRO_GENERATION.load(Ordering::SeqCst);
                    std::thread::spawn(move || {
                        run_macro_steps(steps, gen);
                    });
                }
                OutputAction::LaunchApp { path, args } => {
                    let gate = LAST_LAUNCH.get_or_init(|| Mutex::new(None));
                    let should_launch = {
                        let Ok(mut last) = gate.lock() else {
                            continue;
                        };
                        let now = Instant::now();
                        let dup = last.as_ref().is_some_and(|(t, p)| {
                            now.saturating_duration_since(*t) < Duration::from_millis(300)
                                && p.eq_ignore_ascii_case(&path)
                        });
                        if dup {
                            false
                        } else {
                            *last = Some((now, path.clone()));
                            true
                        }
                    };
                    if !should_launch {
                        continue;
                    }
                    let app_clone = app.clone();
                    std::thread::spawn(move || {
                        if let Err(msg) = crate::launcher::launch_app(&path, &args) {
                            let _ = app_clone.emit("action-error", msg);
                        }
                    });
                }
            }
        }
    }

    /// UIへイベント群を発行する
    fn emit_ui_events(app: &AppHandle, events: Vec<KeyStateEvent>) {
        for ev in events {
            let _ = app.emit("key-state-event", ev);
        }
    }

    /// WM_INPUT を常時軽量監視し、自動検出登録・接続自動回復・WH_KEYBOARD_LL未処理時のUIフォールバックを行う
    unsafe fn handle_wm_input(lparam: LPARAM) {
        let Some(ctx_mutex) = RAW_CTX.get() else {
            return;
        };

        let mut size: u32 = 0;
        let header_size = size_of::<windows::Win32::UI::Input::RAWINPUTHEADER>() as u32;
        if GetRawInputData(
            HRAWINPUT(lparam.0 as *mut _),
            RID_INPUT,
            None,
            &mut size,
            header_size,
        ) == u32::MAX
            || size == 0
        {
            return;
        }
        let mut buf = vec![0u8; size as usize];
        let copied = GetRawInputData(
            HRAWINPUT(lparam.0 as *mut _),
            RID_INPUT,
            Some(buf.as_mut_ptr() as *mut _),
            &mut size,
            header_size,
        );
        if copied != size {
            return;
        }
        let raw = &*(buf.as_ptr() as *const RAWINPUT);
        if raw.header.dwType != RIM_TYPEKEYBOARD.0 || raw.header.hDevice.is_invalid() {
            return;
        }
        let kb = raw.data.keyboard;
        let is_break = (kb.Flags & 0x01) != 0; // RI_KEY_BREAK
        let is_e0 = (kb.Flags & 0x02) != 0; // RI_KEY_E0
        let scan_code = kb.MakeCode;
        let vk_code = kb.VKey;

        // TK-TBP020 等が裏で自動送信する NumLock 同期信号は完全無視（UI誤選択・誤作動を防止）
        if is_numlock_key(scan_code, vk_code) {
            return;
        }

        let Some(device_path) = get_device_path(raw.header.hDevice) else {
            return;
        };
        let info = classify_and_format_device(&device_path);
        // PC本体内蔵・仮想キーボードは誤登録・誤選択防止のため即スキップ
        if !info.is_external {
            return;
        }

        let (app, shared) = {
            let Ok(ctx) = ctx_mutex.try_lock() else {
                return;
            };
            (ctx.app.clone(), ctx.shared.clone())
        };

        // 1. 自動検出（学習モード）
        let (is_detecting, target_path_opt) = {
            let Ok(s) = shared.lock() else {
                return;
            };
            (s.detecting, s.config.selected_device_path.clone())
        };

        if is_detecting {
            if is_break {
                return;
            }
            let ts = now_epoch_ms();
            let (snapshot, active_layer, base_layer, cfg_to_save) = {
                let Ok(mut s) = shared.lock() else {
                    return;
                };
                if !s.detecting {
                    return;
                }
                s.detecting = false;
                s.device_connected = true;
                s.last_input_at_ms = Some(ts);
                s.last_input_key = Some("登録テスト".to_string());
                s.config.selected_device_path = Some(info.device_path.clone());
                s.config.selected_device_name = Some(info.display_name.clone());
                (
                    s.snapshot(),
                    s.active_layer,
                    s.base_layer,
                    s.config.clone(),
                )
            };
            std::thread::spawn(move || {
                let _ = crate::config::save_config(&cfg_to_save);
            });
            let _ = app.emit("device-detected", info);
            let _ = app.emit(
                "device-activity",
                DeviceActivityEvent {
                    timestamp_ms: ts,
                    key_label: "登録テスト".to_string(),
                    key_id: None,
                    active_layer,
                    base_layer,
                },
            );
            let _ = app.emit("engine-status-changed", snapshot);
            return;
        }

        // 2. 未登録時に外付けキーボードが押された場合はUIへワンクリック登録候補を通知
        let Some(target_path) = target_path_opt else {
            if is_break {
                return;
            }
            let (paused, active_layer, base_layer) = match shared.lock() {
                Ok(s) => (s.paused, s.active_layer, s.base_layer),
                Err(_) => return,
            };
            let matched_key_id =
                identify_numpad_key_with_top_row(scan_code, is_e0, vk_code).map(|id| id.to_string());
            let _ = app.emit(
                "key-debug-event",
                KeyDebugEvent {
                    scan_code,
                    vk_code,
                    is_e0,
                    active: false,
                    paused,
                    device_connected: false,
                    has_device: false,
                    matched_key_id,
                    active_layer,
                    base_layer,
                    from_target_device: false,
                    raw_fallback: true,
                    hook_missed: false,
                    device_name: Some(info.display_name),
                    device_path: Some(info.device_path),
                },
            );
            return;
        };

        // 3. 登録済みテンキーとの照合（完全一致 / VID:PID は高速判定、それ以外は一覧取得してBT判定）
        let fast_match = is_device_match(&info, &target_path, &[]);
        let matched_target = if fast_match {
            true
        } else {
            let devices = enumerate_keyboard_devices();
            is_device_match(&info, &target_path, &devices)
        };
        if !matched_target {
            return;
        }

        let now = Instant::now();
        let ts = now_epoch_ms();
        let matched_key_ref = identify_numpad_key_with_top_row(scan_code, is_e0, vk_code);
        let key_label = matched_key_ref
            .and_then(|kid| NUMPAD_KEYS.iter().find(|k| k.id == kid).map(|k| k.label))
            .unwrap_or("外付けキー")
            .to_string();

        let (
            was_connected,
            path_updated,
            cfg_to_save,
            snapshot,
            cur_active_layer,
            cur_base_layer,
            paused,
            include_shared,
            include_top_row,
            ll_last_handled,
            active_profile,
        ) = {
            let Ok(mut s) = shared.lock() else {
                return;
            };
            let was_conn = s.device_connected;
            s.device_connected = true;
            let mut updated_path = false;
            let mut cfg_opt = None;
            if !s
                .config
                .selected_device_path
                .as_deref()
                .is_some_and(|p| p.eq_ignore_ascii_case(&info.device_path))
            {
                s.config.selected_device_path = Some(info.device_path.clone());
                s.config.selected_device_name = Some(info.display_name.clone());
                updated_path = true;
                cfg_opt = Some(s.config.clone());
            }
            if !is_break {
                s.last_input_at_ms = Some(ts);
                s.last_input_key = Some(key_label.clone());
            }
            let prof = if !s.paused {
                s.config
                    .profiles
                    .iter()
                    .find(|p| p.id == s.config.active_profile_id)
                    .cloned()
            } else {
                None
            };
            (
                was_conn,
                updated_path,
                cfg_opt,
                s.snapshot(),
                s.active_layer,
                s.base_layer,
                s.paused,
                s.config.include_shared_keys,
                s.config.include_top_row_digits,
                s.ll_last_handled,
                prof,
            )
        };

        if let Some(cfg) = cfg_to_save {
            std::thread::spawn(move || {
                let _ = crate::config::save_config(&cfg);
            });
        }
        if !was_connected {
            let _ = app.emit("device-connection-changed", true);
        }
        if !was_connected || path_updated {
            let _ = app.emit("engine-status-changed", snapshot);
        }

        // 直近150ms以内に WH_KEYBOARD_LL が同じキー・同じ方向（押下/解放）を処理した場合のみ重複抑止する
        if is_ll_recently_handled(ll_last_handled, now, scan_code, vk_code, is_break) {
            return;
        }

        let is_expected_ll_key = !paused
            && match_numpad_key(scan_code, is_e0, vk_code, include_shared, include_top_row)
                .is_some();

        if is_expected_ll_key {
            // 本来 WH_KEYBOARD_LL が処理すべきキーが未処理だったため自動再フックを試行
            if !is_break {
                request_rehook_debounced();
            }

            // レイヤー切替＆UIフィードバックをフォールバック実行
            // （KeyDown/TapComboは二重入力防止のため送らないが、KeyUpは張り付き防止のため必ず送出）
            let (mut next_active, mut next_base) = (cur_active_layer, cur_base_layer);
            if let Some(key_id) = matched_key_ref {
                if is_break || active_profile.is_some() {
                    if let Some(hook_mutex) = HOOK_CTX.get() {
                        if let Ok(mut ctx) = hook_mutex.lock() {
                            let out = if is_break {
                                ctx.engine.on_key_up(key_id, now)
                            } else {
                                ctx.engine
                                    .on_key_down(key_id, active_profile.as_ref().unwrap(), now)
                            };
                            (next_active, next_base) = dispatch_engine_output(
                                &ctx,
                                out,
                                true,
                                (cur_active_layer, cur_base_layer),
                                None,
                            );
                        }
                    }
                }
            }

            if is_break {
                return;
            }

            let matched_key_id = matched_key_ref.map(|id| id.to_string());
            let _ = app.emit(
                "device-activity",
                DeviceActivityEvent {
                    timestamp_ms: ts,
                    key_label,
                    key_id: matched_key_id.clone(),
                    active_layer: next_active,
                    base_layer: next_base,
                },
            );
            let _ = app.emit(
                "key-debug-event",
                KeyDebugEvent {
                    scan_code,
                    vk_code,
                    is_e0,
                    active: true,
                    paused: false,
                    device_connected: true,
                    has_device: true,
                    matched_key_id,
                    active_layer: next_active,
                    base_layer: next_base,
                    from_target_device: true,
                    raw_fallback: true,
                    hook_missed: true,
                    device_name: Some(info.display_name),
                    device_path: None,
                },
            );
            return;
        }

        // 一時停止直後や設定変更直後などで素通し側へ落ちた場合も、エンジン内に残る押下キーは確実に解放
        if is_break {
            if let Some(key_id) = matched_key_ref {
                if let Some(hook_mutex) = HOOK_CTX.get() {
                    if let Ok(mut ctx) = hook_mutex.lock() {
                        if ctx.engine.is_key_pressed(key_id) {
                            let out = ctx.engine.on_key_up(key_id, now);
                            dispatch_engine_output(
                                &ctx,
                                out,
                                true,
                                (cur_active_layer, cur_base_layer),
                                None,
                            );
                        }
                    }
                }
            }
            return;
        }
        let matched_key_id = matched_key_ref.map(|id| id.to_string());
        let _ = app.emit(
            "device-activity",
            DeviceActivityEvent {
                timestamp_ms: ts,
                key_label,
                key_id: matched_key_id.clone(),
                active_layer: cur_active_layer,
                base_layer: cur_base_layer,
            },
        );
        let _ = app.emit(
            "key-debug-event",
            KeyDebugEvent {
                scan_code,
                vk_code,
                is_e0,
                active: !paused,
                paused,
                device_connected: true,
                has_device: true,
                matched_key_id,
                active_layer: cur_active_layer,
                base_layer: cur_base_layer,
                from_target_device: true,
                raw_fallback: true,
                hook_missed: false,
                device_name: Some(info.display_name),
                device_path: None,
            },
        );
    }

    /// フォアグラウンドウィンドウの実行ファイル名を取得する
    unsafe fn get_foreground_exe_name() -> Option<String> {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let len = GetProcessImageFileNameW(handle, &mut buf);
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if len == 0 {
            return None;
        }
        let full = OsString::from_wide(&buf[..len as usize])
            .to_string_lossy()
            .into_owned();
        full.rsplit('\\').next().map(|s| s.to_string())
    }

    /// 低レベルキーボードフックコールバック（待機0msでテンキー固有キーを即時遮断・変換）
    unsafe extern "system" fn ll_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code < 0 {
            return CallNextHookEx(None, code, wparam, lparam);
        }

        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);

        // 自身または他ツールの注入入力は素通し（無限ループ防止）
        if (kb.flags.0 & LLKHF_INJECTED.0) != 0 || kb.dwExtraInfo == INJECTED_MAGIC_TAG {
            return CallNextHookEx(None, code, wparam, lparam);
        }

        let is_up = (kb.flags.0 & LLKHF_UP.0) != 0;
        let is_e0 = (kb.flags.0 & LLKHF_EXTENDED.0) != 0;
        let vk = kb.vkCode as u16;
        let scan_code = kb.scanCode as u16;
        let now = Instant::now();

        // NumLock 信号は完全無視（診断イベント非発行・そのままOSへ素通し）
        if is_numlock_key(scan_code, vk) {
            return CallNextHookEx(None, code, wparam, lparam);
        }

        // 緊急解除ホットキー: Ctrl + Alt + Pause
        if !is_up && vk == VK_PAUSE {
            let ctrl_down = (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
            let alt_down = (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0;
            if ctrl_down && alt_down {
                cancel_running_macro();
                if let Some(ctx_mutex) = HOOK_CTX.get() {
                    if let Ok(mut ctx) = ctx_mutex.lock() {
                        let rel = ctx.engine.release_all();
                        if !rel.actions.is_empty() {
                            let _ = ctx.worker_tx.send(WorkerJob::SendActions(rel.actions));
                        }
                        if !rel.ui_events.is_empty() {
                            let _ = ctx.worker_tx.send(WorkerJob::EmitKeyStates(rel.ui_events));
                        }
                        if let Ok(mut s) = ctx.shared.lock() {
                            s.paused = true;
                            s.active_layer = rel.active_layer;
                            s.base_layer = rel.base_layer;
                            let _ = ctx.worker_tx.send(WorkerJob::EmitStatus(s.snapshot()));
                            let _ = ctx.worker_tx.send(WorkerJob::EmitLayerChanged {
                                active_layer: rel.active_layer,
                                base_layer: rel.base_layer,
                            });
                        }
                    }
                }
                return LRESULT(1);
            }
        }

        let Some(ctx_mutex) = HOOK_CTX.get() else {
            return CallNextHookEx(None, code, wparam, lparam);
        };
        // KeyUp は競合で取りこぼさないよう必ず lock() で待機する（ロック内は純粋メモリ処理のみ）
        let mut ctx = if is_up {
            match ctx_mutex.lock() {
                Ok(g) => g,
                Err(_) => return CallNextHookEx(None, code, wparam, lparam),
            }
        } else {
            match ctx_mutex.try_lock() {
                Ok(g) => g,
                Err(_) => return CallNextHookEx(None, code, wparam, lparam),
            }
        };

        let (
            active,
            paused,
            device_connected,
            has_device,
            include_shared_keys,
            include_top_row_digits,
            active_profile,
            cur_active_layer,
            cur_base_layer,
        ) = {
            let Ok(s) = ctx.shared.lock() else {
                return CallNextHookEx(None, code, wparam, lparam);
            };
            let has_dev = s.config.selected_device_path.is_some();
            let is_active = !s.paused && !s.detecting && has_dev && s.device_connected;
            let prof = if is_active {
                s.config
                    .profiles
                    .iter()
                    .find(|p| p.id == s.config.active_profile_id)
                    .cloned()
            } else {
                None
            };
            (
                is_active,
                s.paused,
                s.device_connected,
                has_dev,
                s.config.include_shared_keys,
                s.config.include_top_row_digits,
                prof,
                s.active_layer,
                s.base_layer,
            )
        };

        let matched_key_id = match_numpad_key(
            scan_code,
            is_e0,
            vk,
            include_shared_keys,
            include_top_row_digits,
        );

        if !active {
            // 非アクティブ化直後でも、押下中に残っているキーの KeyUp は必ず解放する
            if is_up {
                if let Some(key_id) = matched_key_id {
                    if ctx.engine.is_key_pressed(key_id) {
                        let out = ctx.engine.on_key_up(key_id, now);
                        dispatch_engine_output(
                            &ctx,
                            out,
                            false,
                            (cur_active_layer, cur_base_layer),
                            Some((now, scan_code, vk, true)),
                        );
                    }
                }
            } else {
                let _ = ctx.worker_tx.send(WorkerJob::EmitKeyDebug(KeyDebugEvent {
                    scan_code,
                    vk_code: vk,
                    is_e0,
                    active: false,
                    paused,
                    device_connected,
                    has_device,
                    matched_key_id: matched_key_id.map(|id| id.to_string()),
                    active_layer: cur_active_layer,
                    base_layer: cur_base_layer,
                    from_target_device: false,
                    raw_fallback: false,
                    hook_missed: false,
                    device_name: None,
                    device_path: None,
                }));
            }
            return CallNextHookEx(None, code, wparam, lparam);
        }

        // テンキー固有キーを0msで即時判定（メインキーボードのキーは None になり素通し）
        let Some(key_id) = matched_key_id else {
            if !is_up {
                let _ = ctx.worker_tx.send(WorkerJob::EmitKeyDebug(KeyDebugEvent {
                    scan_code,
                    vk_code: vk,
                    is_e0,
                    active: true,
                    paused,
                    device_connected,
                    has_device,
                    matched_key_id: None,
                    active_layer: cur_active_layer,
                    base_layer: cur_base_layer,
                    from_target_device: false,
                    raw_fallback: false,
                    hook_missed: false,
                    device_name: None,
                    device_path: None,
                }));
            }
            return CallNextHookEx(None, code, wparam, lparam);
        };

        // 実測処理記録（WM_INPUT 側での重複抑止用、押下/解放を区別）
        if let Ok(mut s) = ctx.shared.lock() {
            s.ll_last_handled = Some((now, scan_code, vk, is_up));
        }

        // 先に Mod-Tap エンジンを実行し、確定後の最新レイヤー番号を全イベントに載せて巻き戻りを防ぐ
        // KeyUp はプロファイル有無に依存せず必ず実行して修飾キーの張り付きを防ぐ
        let (next_active_layer, next_base_layer) = if is_up || active_profile.is_some() {
            let out = if is_up {
                ctx.engine.on_key_up(key_id, now)
            } else {
                ctx.engine.on_key_down(key_id, active_profile.as_ref().unwrap(), now)
            };

            let fallback_layers = (out.active_layer, out.base_layer);
            dispatch_engine_output(&ctx, out, false, fallback_layers, None)
        } else {
            (cur_active_layer, cur_base_layer)
        };

        // 疎通時刻・キーラベル・診断イベントを確定後レイヤーとともに非同期送信（フック内ブロックゼロ）
        if !is_up {
            let key_label = NUMPAD_KEYS
                .iter()
                .find(|k| k.id == key_id)
                .map(|k| k.label.to_string())
                .unwrap_or_else(|| key_id.to_string());
            let ts = now_epoch_ms();
            if let Ok(mut s) = ctx.shared.lock() {
                s.last_input_at_ms = Some(ts);
                s.last_input_key = Some(key_label.clone());
            }
            let _ = ctx.worker_tx.send(WorkerJob::EmitDeviceActivity(DeviceActivityEvent {
                timestamp_ms: ts,
                key_label,
                key_id: Some(key_id.to_string()),
                active_layer: next_active_layer,
                base_layer: next_base_layer,
            }));
            let _ = ctx.worker_tx.send(WorkerJob::EmitKeyDebug(KeyDebugEvent {
                scan_code,
                vk_code: vk,
                is_e0,
                active: true,
                paused,
                device_connected,
                has_device,
                matched_key_id: Some(key_id.to_string()),
                active_layer: next_active_layer,
                base_layer: next_base_layer,
                from_target_device: true,
                raw_fallback: false,
                hook_missed: false,
                device_name: None,
                device_path: None,
            }));
        }

        // 元のテンキー入力を即座に遮断し、ショートカット／Mod-Tap のみ通す
        LRESULT(1)
    }

    /// Raw Input & デバイス着脱監視専用ウィンドウのプロシージャ（スレッドA）
    unsafe extern "system" fn raw_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_INPUT => {
                handle_wm_input(lparam);
                LRESULT(0)
            }
            WM_INPUT_DEVICE_CHANGE => {
                if wparam.0 == GIDC_ARRIVAL || wparam.0 == GIDC_REMOVAL {
                    let result = RAW_CTX.get().and_then(|ctx_mutex| {
                        let ctx = ctx_mutex.try_lock().ok()?;
                        let devices = enumerate_keyboard_devices();
                        let connected = if let Ok(mut s) = ctx.shared.lock() {
                            let is_conn = is_target_device_connected(
                                &devices,
                                s.config.selected_device_path.as_deref(),
                            );
                            s.device_connected = is_conn;
                            is_conn
                        } else {
                            false
                        };
                        Some((ctx.app.clone(), connected))
                    });
                    if let Some((app_handle, connected)) = result {
                        if !connected {
                            release_all_keys();
                        }
                        let _ = app_handle.emit("device-connection-changed", connected);
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// タイマー・自動再フック受信用ウィンドウのプロシージャ（スレッドB：超軽量専用）
    unsafe extern "system" fn hook_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TIMER => {
                if wparam.0 == TIMER_MODTAP_ID {
                    if let Some(ctx_mutex) = HOOK_CTX.get() {
                        if let Ok(mut ctx) = ctx_mutex.try_lock() {
                            let out = ctx.engine.on_tick(Instant::now());
                            if !out.actions.is_empty() || !out.ui_events.is_empty() {
                                let fallback_layers = (out.active_layer, out.base_layer);
                                dispatch_engine_output(&ctx, out, false, fallback_layers, None);
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            WM_APP_REHOOK => {
                // 既存フックを解除し、同一メッセージループスレッド上で再登録する
                if let Some(slot) = HOOK_HANDLE.get() {
                    if let Ok(mut h) = slot.lock() {
                        if let Some(raw) = h.take() {
                            let _ = UnhookWindowsHookEx(HHOOK(raw as *mut _));
                        }
                    }
                }
                let hmod = GetModuleHandleW(None)
                    .map(|m| HINSTANCE(m.0))
                    .unwrap_or_default();
                let new_hook = install_ll_hook(hmod);
                let ok = new_hook.is_ok();
                if let Ok(hook) = new_hook {
                    let slot = HOOK_HANDLE.get_or_init(|| Mutex::new(None));
                    if let Ok(mut h) = slot.lock() {
                        *h = Some(hook.0 as isize);
                    }
                }
                if let Some(ctx_mutex) = HOOK_CTX.get() {
                    if let Ok(ctx) = ctx_mutex.try_lock() {
                        let snap = if let Ok(mut s) = ctx.shared.lock() {
                            s.hook_active = ok;
                            s.hook_error = if ok {
                                None
                            } else {
                                Some("Windows の入力監視フックの再登録に失敗しました。管理者権限やセキュリティソフトの設定をご確認ください。".to_string())
                            };
                            Some(s.snapshot())
                        } else {
                            None
                        };
                        if let Some(st) = snap {
                            let _ = ctx.worker_tx.send(WorkerJob::EmitStatus(st));
                        }
                    }
                }
                LRESULT(0)
            }
            WM_DESTROY => LRESULT(0),
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    /// Raw Input 専用スレッド（スレッドA）とフック専用スレッド（スレッドB）を起動する
    pub fn start_input_thread(app: AppHandle, shared: Arc<Mutex<SharedEngineState>>) {
        // スレッドA: Raw Input（自動検出）& デバイス着脱監視
        let app_raw = app.clone();
        let shared_raw = shared.clone();
        std::thread::spawn(move || unsafe {
            let class_name = w!("LeftHandNumpadRawInputOnly");
            let hmod = match GetModuleHandleW(None) {
                Ok(m) => HINSTANCE(m.0),
                Err(_) => return,
            };

            let wc = WNDCLASSW {
                lpfnWndProc: Some(raw_wnd_proc),
                hInstance: hmod,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let Ok(hwnd) = CreateWindowExW(
                Default::default(),
                class_name,
                w!("LeftHandNumpadRawMsg"),
                Default::default(),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                None,
                hmod,
                None,
            ) else {
                return;
            };

            let _ = RAW_HWND.set(Mutex::new(hwnd.0 as isize));
            let _ = RAW_CTX.set(Mutex::new(RawContext {
                app: app_raw,
                shared: shared_raw.clone(),
            }));

            let rid = RAWINPUTDEVICE {
                usUsagePage: 0x01, // Generic Desktop
                usUsage: 0x06,     // Keyboard
                dwFlags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY,
                hwndTarget: hwnd,
            };
            let _ = RegisterRawInputDevices(&[rid], size_of::<RAWINPUTDEVICE>() as u32);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if let Ok(s) = shared_raw.lock() {
                    if s.stop_flag {
                        break;
                    }
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });

        // 専用ワーカースレッド（SendInput と Tauri emit をフック外で非同期実行）
        let (worker_tx, worker_rx) = mpsc::channel::<WorkerJob>();
        let app_worker = app.clone();
        std::thread::spawn(move || {
            while let Ok(job) = worker_rx.recv() {
                match job {
                    WorkerJob::SendActions(actions) => execute_actions(actions, &app_worker),
                    WorkerJob::EmitKeyStates(events) => emit_ui_events(&app_worker, events),
                    WorkerJob::EmitLayerChanged {
                        active_layer,
                        base_layer,
                    } => {
                        let _ = app_worker.emit(
                            "layer-changed",
                            LayerChangedEvent {
                                active_layer,
                                base_layer,
                            },
                        );
                    }
                    WorkerJob::EmitDeviceActivity(ev) => {
                        let _ = app_worker.emit("device-activity", ev);
                    }
                    WorkerJob::EmitKeyDebug(ev) => {
                        let _ = app_worker.emit("key-debug-event", ev);
                    }
                    WorkerJob::EmitStatus(st) => {
                        let _ = app_worker.emit("engine-status-changed", st);
                    }
                    WorkerJob::Stop => break,
                }
            }
        });

        // スレッドC: 定期OS接続確認（5秒間隔）＆フォアグラウンドアプリ監視（500ms間隔）
        // フックスレッドBから重いI/Oを完全分離してタイムアウト解除を防ぐ
        let app_watch = app.clone();
        let shared_watch = shared.clone();
        std::thread::spawn(move || {
            let mut ticks: u32 = 0;
            let mut last_fg_exe = String::new();
            loop {
                std::thread::sleep(Duration::from_millis(500));
                if shared_watch.lock().map(|s| s.stop_flag).unwrap_or(true) {
                    break;
                }
                ticks = ticks.wrapping_add(1);
                if ticks % 10 == 0 {
                    let devices = enumerate_keyboard_devices();
                    let conn_changed = if let Ok(mut s) = shared_watch.lock() {
                        let is_conn = is_target_device_connected(
                            &devices,
                            s.config.selected_device_path.as_deref(),
                        );
                        if s.device_connected != is_conn {
                            s.device_connected = is_conn;
                            Some(is_conn)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if let Some(is_conn) = conn_changed {
                        if !is_conn {
                            release_all_keys();
                        }
                        let _ = app_watch.emit("device-connection-changed", is_conn);
                    }
                }

                if let Some(exe) = unsafe { get_foreground_exe_name() } {
                    if !exe.eq_ignore_ascii_case(&last_fg_exe) {
                        last_fg_exe = exe.clone();
                        let switched = if let Ok(mut s) = shared_watch.lock() {
                            let target = s
                                .config
                                .profiles
                                .iter()
                                .find(|p| {
                                    !p.target_app.trim().is_empty()
                                        && p.target_app.trim().eq_ignore_ascii_case(&exe)
                                })
                                .map(|p| (p.id.clone(), p.name.clone()));
                            if let Some((id, name)) = target {
                                if s.config.active_profile_id != id {
                                    s.config.active_profile_id = id.clone();
                                    Some((id, name, exe))
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        if let Some((id, name, app_name)) = switched {
                            let _ = app_watch.emit(
                                "profile-auto-switched",
                                serde_json::json!({
                                    "profileId": id,
                                    "profileName": name,
                                    "appName": app_name
                                }),
                            );
                        }
                    }
                }
            }
        });

        // スレッドB: WH_KEYBOARD_LL フック & Mod-Tap 10ms タイマー専用
        std::thread::spawn(move || unsafe {
            let class_name = w!("LeftHandNumpadHookTimerWindow");
            let hmod = match GetModuleHandleW(None) {
                Ok(m) => HINSTANCE(m.0),
                Err(_) => return,
            };

            let wc = WNDCLASSW {
                lpfnWndProc: Some(hook_wnd_proc),
                hInstance: hmod,
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let Ok(hwnd) = CreateWindowExW(
                Default::default(),
                class_name,
                w!("LeftHandNumpadHookMsg"),
                Default::default(),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                None,
                hmod,
                None,
            ) else {
                return;
            };

            let _ = HOOK_HWND.set(Mutex::new(hwnd.0 as isize));

            // 初期接続状態を確認
            let devices = enumerate_keyboard_devices();
            if let Ok(mut s) = shared.lock() {
                s.device_connected = is_target_device_connected(
                    &devices,
                    s.config.selected_device_path.as_deref(),
                );
            }

            let _ = HOOK_CTX.set(Mutex::new(HookContext {
                shared: shared.clone(),
                engine: ModTapEngine::new(),
                worker_tx: worker_tx.clone(),
            }));

            let hook: HHOOK = match install_ll_hook(hmod) {
                Ok(h) => h,
                Err(_) => {
                    if let Ok(mut s) = shared.lock() {
                        s.hook_active = false;
                        s.hook_error = Some(
                            "Windows の入力監視フックを開始できませんでした。セキュリティソフトの設定や管理者権限を確認して再起動してください。".to_string(),
                        );
                    }
                    let _ = app.emit(
                        "engine-status-changed",
                        shared.lock().map(|s| s.snapshot()).unwrap_or(EngineStatus {
                            paused: false,
                            detecting: false,
                            device_connected: false,
                            active_layer: 0,
                            base_layer: 0,
                            hook_active: false,
                        }),
                    );
                    return;
                }
            };

            let slot = HOOK_HANDLE.get_or_init(|| Mutex::new(None));
            if let Ok(mut h) = slot.lock() {
                *h = Some(hook.0 as isize);
            }

            if let Ok(mut s) = shared.lock() {
                s.hook_active = true;
                s.hook_error = None;
            }
            let _ = app.emit(
                "engine-status-changed",
                shared.lock().map(|s| s.snapshot()).unwrap_or(EngineStatus {
                    paused: false,
                    detecting: false,
                    device_connected: false,
                    active_layer: 0,
                    base_layer: 0,
                    hook_active: true,
                }),
            );

            let _ = SetTimer(hwnd, TIMER_MODTAP_ID, 10, None);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if let Ok(s) = shared.lock() {
                    if s.stop_flag {
                        break;
                    }
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            // 終了時は必ず修飾キーを全解放しフックを解除する
            if let Some(ctx_mutex) = HOOK_CTX.get() {
                if let Ok(mut ctx) = ctx_mutex.lock() {
                    let rel = ctx.engine.release_all();
                    if !rel.actions.is_empty() {
                        let _ = ctx.worker_tx.send(WorkerJob::SendActions(rel.actions));
                    }
                    let _ = ctx.worker_tx.send(WorkerJob::Stop);
                }
            }
            if let Some(slot) = HOOK_HANDLE.get() {
                if let Ok(mut h) = slot.lock() {
                    if let Some(raw) = h.take() {
                        let _ = UnhookWindowsHookEx(HHOOK(raw as *mut _));
                    }
                }
            }
            if let Ok(mut s) = shared.lock() {
                s.hook_active = false;
            }
        });
    }

    /// 一時停止時などに保留中の修飾キーを安全に全解放し、実行中マクロも中断する
    pub fn release_all_keys() {
        cancel_running_macro();
        if let Some(ctx_mutex) = HOOK_CTX.get() {
            if let Ok(mut ctx) = ctx_mutex.lock() {
                let rel = ctx.engine.release_all();
                dispatch_engine_output(&ctx, rel, false, (0, 0), None);
            }
        }
    }

    /// ベースレイヤーをエンジン側へ同期する
    pub fn sync_base_layer(layer: u8) {
        if let Some(ctx_mutex) = HOOK_CTX.get() {
            if let Ok(mut ctx) = ctx_mutex.lock() {
                ctx.engine.set_base_layer(layer);
            }
        }
    }

    /// 両方の入力スレッドへ停止シグナルを送る
    pub fn stop_input_thread(shared: &Arc<Mutex<SharedEngineState>>) {
        if let Ok(mut s) = shared.lock() {
            s.stop_flag = true;
        }
        release_all_keys();
        for slot in [&RAW_HWND, &HOOK_HWND] {
            if let Some(hwnd_mutex) = slot.get() {
                if let Ok(h) = hwnd_mutex.lock() {
                    if *h != 0 {
                        unsafe {
                            let _ = PostMessageW(HWND(*h as *mut _), WM_QUIT, WPARAM(0), LPARAM(0));
                        }
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use super::*;
    pub fn enumerate_keyboard_devices() -> Vec<InputDeviceInfo> {
        Vec::new()
    }
    pub fn start_input_thread(_app: AppHandle, _shared: Arc<Mutex<SharedEngineState>>) {}
    pub fn release_all_keys() {}
    pub fn sync_base_layer(_layer: u8) {}
    pub fn stop_input_thread(_shared: &Arc<Mutex<SharedEngineState>>) {}
}

pub use imp::{
    enumerate_keyboard_devices, release_all_keys, start_input_thread, stop_input_thread,
    sync_base_layer,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_devices_external_vs_internal() {
        let acpi = classify_and_format_device(
            r"\\?\ACPI#PNP0303#4&12345&0#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert_eq!(acpi.connection_kind, ConnectionKind::Internal);
        assert!(!acpi.is_external);

        let virt = classify_and_format_device(
            r"\\?\ROOT#RDP_KBD#0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert_eq!(virt.connection_kind, ConnectionKind::Virtual);
        assert!(!virt.is_external);

        let ble = classify_and_format_device(
            r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0204e8_PID&7021_REV&0001#9&abcd#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert_eq!(ble.connection_kind, ConnectionKind::Bluetooth);
        assert!(ble.is_external);
        assert!(ble.is_bluetooth);
        assert_eq!(ble.vid_pid, "04E8:7021");

        let usb = classify_and_format_device(
            r"\\?\HID#VID_046D&PID_C52B&MI_00#7&1234#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert_eq!(usb.connection_kind, ConnectionKind::UsbExternal);
        assert!(usb.is_external);
        assert!(!usb.is_bluetooth);
        assert_eq!(usb.vid_pid, "046D:C52B");
    }

    #[test]
    fn test_is_target_device_connected_vid_pid_fallback() {
        let reconnected = classify_and_format_device(
            r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0204e8_PID&7021_REV&0002#new_inst#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        let saved_old_path =
            r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0204e8_PID&7021_REV&0001#old_inst#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
        assert!(is_target_device_connected(
            &[reconnected],
            Some(saved_old_path)
        ));
        assert!(!is_target_device_connected(&[], Some(saved_old_path)));
    }

    #[test]
    fn test_classify_bt_priority_over_internal() {
        // 一部Bluetooth HIDパスに MSFT 等が含まれていても Bluetooth として優先分類される
        let bt = classify_and_format_device(
            r"\\?\HID#{00001124-0000-1000-8000-00805f9b34fb}_MSFT_LOCALMFG&0002#8&abcd&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert_eq!(bt.connection_kind, ConnectionKind::Bluetooth);
        assert!(bt.is_external);
        assert!(bt.is_bluetooth);
    }

    #[test]
    fn test_is_target_device_connected_bt_without_vid_pid() {
        // TK-TBP020 等の Bluetooth 3.0 HID (00001124) で VID/PID がパスに含まれない再接続ケース
        let current = classify_and_format_device(
            r"\\?\HID#{00001124-0000-1000-8000-00805f9b34fb}_LOCALMFG&0002#9&new&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        let saved =
            r"\\?\HID#{00001124-0000-1000-8000-00805f9b34fb}_LOCALMFG&0002#8&old&0&0000#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}";
        assert!(is_target_device_connected(&[current.clone()], Some(saved)));
        assert!(is_device_match(&current, saved, &[current.clone()]));
        // 別の Bluetooth キーボードが同時接続でも同一 BT クラス＋VID/PID欠落で照合
        let other_ble = classify_and_format_device(
            r"\\?\HID#{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&0204e8_PID&7021#9&xyz#{884b96c3-56ef-11d1-bc8c-00a0c91405dd}",
        );
        assert!(is_device_match(&current, saved, &[current.clone(), other_ble.clone()]));
        assert!(!is_device_match(&other_ble, saved, &[current, other_ble.clone()]));
    }

    #[test]
    fn test_is_ll_recently_handled() {
        let t0 = std::time::Instant::now();
        let last_down = Some((t0, 0x45, 0x90, false));
        // 150ms以内・同一scan/vk・同一方向（KeyDown）
        assert!(is_ll_recently_handled(
            last_down,
            t0 + std::time::Duration::from_millis(80),
            0x45,
            0x90,
            false
        ));
        assert!(is_ll_recently_handled(
            last_down,
            t0 + std::time::Duration::from_millis(150),
            0x00,
            0x90,
            false
        ));
        // KeyDown 直後の KeyUp は別方向なので重複扱いにならない
        assert!(!is_ll_recently_handled(
            last_down,
            t0 + std::time::Duration::from_millis(30),
            0x45,
            0x90,
            true
        ));
        // 150ms超過
        assert!(!is_ll_recently_handled(
            last_down,
            t0 + std::time::Duration::from_millis(151),
            0x45,
            0x90,
            false
        ));
        // 別キー
        assert!(!is_ll_recently_handled(
            last_down,
            t0 + std::time::Duration::from_millis(20),
            0x47,
            0x67,
            false
        ));
        // 未記録
        assert!(!is_ll_recently_handled(None, t0, 0x45, 0x90, false));
    }

    #[test]
    fn test_normalize_send_vk() {
        assert_eq!(normalize_send_vk(0x11), 0xA2); // VK_CONTROL -> VK_LCONTROL
        assert_eq!(normalize_send_vk(0x10), 0xA0); // VK_SHIFT   -> VK_LSHIFT
        assert_eq!(normalize_send_vk(0x12), 0xA4); // VK_MENU    -> VK_LMENU
        assert_eq!(normalize_send_vk(0x5B), 0x5B); // VK_LWIN    -> そのまま
        assert_eq!(normalize_send_vk(b'B' as u16), b'B' as u16);
    }

    #[test]
    fn test_extract_key_up_actions() {
        use crate::mod_tap::OutputAction;
        let actions = vec![
            OutputAction::KeyDown(0x11),
            OutputAction::TapCombo {
                modifiers: vec![0x11],
                key: b'Z' as u16,
            },
            OutputAction::KeyUp(0x11),
            OutputAction::KeyUp(0x10),
        ];
        assert_eq!(
            extract_key_up_actions(&actions),
            vec![OutputAction::KeyUp(0x11), OutputAction::KeyUp(0x10)]
        );
    }
}
