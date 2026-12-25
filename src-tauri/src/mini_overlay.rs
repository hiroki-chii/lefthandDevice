//! 右下常駐ミニレイヤー表示オーバーレイウィンドウの配置・表示制御

use tauri::{LogicalSize, Manager, PhysicalPosition, Position, Size, WebviewUrl, WebviewWindowBuilder};

pub const MINI_OVERLAY_LABEL: &str = "mini_overlay";
const MINI_COMPACT_WIDTH: f64 = 204.0;
const MINI_COMPACT_HEIGHT: f64 = 102.0;
const MINI_EXPANDED_WIDTH: f64 = 240.0;
const MINI_EXPANDED_HEIGHT: f64 = 294.0;
const MINI_MARGIN_LOGICAL: f64 = 16.0;

/// ミニ画面の論理サイズを返す
fn mini_overlay_logical_size(expanded: bool) -> (f64, f64) {
    if expanded {
        (MINI_EXPANDED_WIDTH, MINI_EXPANDED_HEIGHT)
    } else {
        (MINI_COMPACT_WIDTH, MINI_COMPACT_HEIGHT)
    }
}

/// ワークエリア（タスクバー除外）とDPI倍率から右下配置の物理座標を計算する
pub fn compute_bottom_right_position(
    work_x: i32,
    work_y: i32,
    work_w: u32,
    work_h: u32,
    logical_w: f64,
    logical_h: f64,
    scale: f64,
) -> (i32, i32) {
    let safe_scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let phys_w = (logical_w * safe_scale).round() as i32;
    let phys_h = (logical_h * safe_scale).round() as i32;
    let margin = (MINI_MARGIN_LOGICAL * safe_scale).round() as i32;
    let x = (work_x + work_w as i32 - phys_w - margin).max(work_x);
    let y = (work_y + work_h as i32 - phys_h - margin).max(work_y);
    (x, y)
}

/// 設定値とメイン画面の状態からミニ画面を表示すべきか判定する
pub fn should_display_mini_overlay(
    config_enabled: bool,
    main_visible: bool,
    main_minimized: bool,
) -> bool {
    config_enabled && (!main_visible || main_minimized)
}

/// メインウィンドウが現在開いている（表示中かつ最小化されていない）か返す
pub fn is_main_window_open(app: &tauri::AppHandle) -> bool {
    app.get_webview_window("main")
        .map(|w| {
            let visible = w.is_visible().unwrap_or(false);
            let minimized = w.is_minimized().unwrap_or(false);
            visible && !minimized
        })
        .unwrap_or(false)
}

/// ミニ画面を現在サイズに整え、モニター右下の作業領域内に配置する
fn position_mini_overlay(window: &tauri::WebviewWindow, expanded: bool) {
    let (logical_w, logical_h) = mini_overlay_logical_size(expanded);
    let _ = window.set_size(Size::Logical(LogicalSize::new(logical_w, logical_h)));

    let monitor = window
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten());

    if let Some(mon) = monitor {
        let area = mon.work_area();
        let scale = mon.scale_factor();
        let (x, y) = compute_bottom_right_position(
            area.position.x,
            area.position.y,
            area.size.width,
            area.size.height,
            logical_w,
            logical_h,
            scale,
        );
        let _ = window.set_position(Position::Physical(PhysicalPosition::new(x, y)));
    }
}

/// ミニ画面ウィンドウを取得、未作成ならフレームレス・最前面・透過・フォーカス非奪取で生成する
fn ensure_mini_overlay_window(
    app: &tauri::AppHandle,
    expanded: bool,
) -> Result<tauri::WebviewWindow, String> {
    if let Some(existing) = app.get_webview_window(MINI_OVERLAY_LABEL) {
        return Ok(existing);
    }
    let (logical_w, logical_h) = mini_overlay_logical_size(expanded);
    WebviewWindowBuilder::new(
        app,
        MINI_OVERLAY_LABEL,
        WebviewUrl::App("index.html?view=mini".into()),
    )
    .title("LeftHand Numpad レイヤー表示")
    .inner_size(logical_w, logical_h)
    .resizable(false)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .transparent(true)
    .shadow(false)
    .focused(false)
    .visible(false)
    .build()
    .map_err(|_| "ミニ画面の作成に失敗しました。".to_string())
}

/// ミニ画面の表示状態と展開サイズを反映する（メイン画面表示中は非表示・フォーカスは奪わない）
pub fn apply_mini_overlay_state(
    app: &tauri::AppHandle,
    show: bool,
    expanded: bool,
    main_open: bool,
    force_reposition: bool,
) -> Result<(), String> {
    if !should_display_mini_overlay(show, main_open, false) {
        hide_mini_overlay(app);
        return Ok(());
    }
    if let Some(existing) = app.get_webview_window(MINI_OVERLAY_LABEL) {
        if existing.is_visible().unwrap_or(false) && !force_reposition {
            return Ok(());
        }
    }
    let win = ensure_mini_overlay_window(app, expanded)?;
    position_mini_overlay(&win, expanded);
    win.show()
        .map_err(|_| "ミニ画面の表示に失敗しました。".to_string())?;
    Ok(())
}

/// ミニ画面が表示中であれば非表示にする
pub fn hide_mini_overlay(app: &tauri::AppHandle) {
    if let Some(win) = app.get_webview_window(MINI_OVERLAY_LABEL) {
        if win.is_visible().unwrap_or(true) {
            let _ = win.hide();
        }
    }
}

/// メインウィンドウを表示・前面化し、ミニ画面を自動で隠す
pub fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
    hide_mini_overlay(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_bottom_right_position() {
        // 100% DPI (1920x1040 ワークエリア)
        let (x1, y1) = compute_bottom_right_position(0, 0, 1920, 1040, 256.0, 112.0, 1.0);
        assert_eq!((x1, y1), (1920 - 256 - 16, 1040 - 112 - 16));

        // 150% DPI (3840x2088 ワークエリア)
        let (x2, y2) = compute_bottom_right_position(0, 0, 3840, 2088, 256.0, 112.0, 1.5);
        assert_eq!((x2, y2), (3840 - 384 - 24, 2088 - 168 - 24));

        // 上タスクバー (work_y > 0)
        let (x3, y3) = compute_bottom_right_position(0, 48, 1920, 1032, 316.0, 324.0, 1.0);
        assert_eq!((x3, y3), (1920 - 316 - 16, 48 + 1032 - 324 - 16));

        // 小画面クランプ（左・上へはみ出さない）
        let (x4, y4) = compute_bottom_right_position(100, 50, 200, 100, 316.0, 324.0, 1.0);
        assert_eq!((x4, y4), (100, 50));

        // 不正スケール値のフォールバック（1.0扱い）
        let (x5, y5) = compute_bottom_right_position(0, 0, 1920, 1040, 256.0, 112.0, 0.0);
        assert_eq!((x5, y5), (1920 - 256 - 16, 1040 - 112 - 16));
    }

    #[test]
    fn test_should_display_mini_overlay() {
        // メイン画面が開いている（表示中かつ非最小化）ときはミニ画面を閉じる
        assert!(!should_display_mini_overlay(true, true, false));
        // メイン画面が最小化されているときは表示する
        assert!(should_display_mini_overlay(true, true, true));
        // メイン画面がトレイへ格納（非表示）されているときは表示する
        assert!(should_display_mini_overlay(true, false, false));
        // 設定がOFFのときは常に非表示
        assert!(!should_display_mini_overlay(false, true, false));
        assert!(!should_display_mini_overlay(false, true, true));
        assert!(!should_display_mini_overlay(false, false, false));
    }
}
