//! LeftHand Numpad — Tauri v2 バックエンドエントリポイント・IPCコマンド・トレイ常駐

pub mod config;
pub mod keycode;
pub mod launcher;
pub mod mini_overlay;
pub mod mod_tap;
pub mod win_input;

use config::{
    create_default_config, load_config, reset_profile_key_layout, save_config, AppConfig,
    ResetKeysScope,
};
use mini_overlay::{
    apply_mini_overlay_state, is_main_window_open, show_main_window, MINI_OVERLAY_LABEL,
};
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State, WindowEvent};
use win_input::{
    classify_and_format_device, enumerate_keyboard_devices, is_device_match,
    is_target_device_connected, release_all_keys, start_input_thread, stop_input_thread,
    sync_base_layer, ConnectionCheckResult, EngineStatus, InputDeviceInfo, LayerChangedEvent,
    SharedEngineState,
};

struct AppState(Arc<Mutex<SharedEngineState>>);

/// 設定をロック内で更新したあとロック外で保存し、全ウィンドウへ同期イベントを配信する
fn mutate_and_save_config<F>(
    shared: &Arc<Mutex<SharedEngineState>>,
    app: &tauri::AppHandle,
    lock_err: &str,
    mutator: F,
) -> Result<AppConfig, String>
where
    F: FnOnce(&mut AppConfig) -> Result<(), String>,
{
    let mut cfg_to_save = {
        let s = shared.lock().map_err(|_| lock_err.to_string())?;
        s.config.clone()
    };
    mutator(&mut cfg_to_save)?;
    // ディスク保存はロック外で実行し、WH_KEYBOARD_LL スレッドをブロックしない
    let saved = save_config(&cfg_to_save)?;
    if let Ok(mut s) = shared.lock() {
        s.config = saved.clone();
    }
    let _ = app.emit("config-updated", saved.clone());
    Ok(saved)
}

/// メイン画面の表示・最小化状態変化に合わせてミニ画面の表示を自動同期する
fn sync_mini_overlay_for_main_state(
    app: &tauri::AppHandle,
    main_open_override: Option<bool>,
) {
    let (show, expanded) = {
        let state = app.state::<AppState>();
        let Ok(s) = state.0.lock() else {
            return;
        };
        (s.config.show_mini_overlay, s.config.mini_overlay_expanded)
    };
    let main_open = main_open_override.unwrap_or_else(|| is_main_window_open(app));
    let _ = apply_mini_overlay_state(app, show, expanded, main_open, false);
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    state
        .0
        .lock()
        .map(|s| s.config.clone())
        .map_err(|_| "設定の取得に失敗しました。".to_string())
}

#[tauri::command]
fn save_config_cmd(
    config: AppConfig,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let saved = save_config(&config)?;
    if let Ok(mut s) = state.0.lock() {
        s.config = saved.clone();
    }
    let _ = apply_mini_overlay_state(
        &app,
        saved.show_mini_overlay,
        saved.mini_overlay_expanded,
        is_main_window_open(&app),
        true,
    );
    let _ = app.emit("config-updated", saved.clone());
    Ok(saved)
}

#[tauri::command]
fn get_startup_notice(state: State<'_, AppState>) -> Option<String> {
    state.0.lock().ok().and_then(|mut s| s.startup_notice.take())
}

#[tauri::command]
fn list_devices(state: State<'_, AppState>) -> Vec<InputDeviceInfo> {
    let devices = enumerate_keyboard_devices();
    if let Ok(mut s) = state.0.lock() {
        s.device_connected =
            is_target_device_connected(&devices, s.config.selected_device_path.as_deref());
    }
    devices
}

#[tauri::command]
fn select_device(
    device_path: Option<String>,
    device_name: Option<String>,
    state: State<'_, AppState>,
) -> Result<EngineStatus, String> {
    release_all_keys();
    let devices = enumerate_keyboard_devices();
    let (cfg_to_save, snapshot) = {
        let mut s = state
            .0
            .lock()
            .map_err(|_| "デバイスの更新に失敗しました。".to_string())?;
        s.config.selected_device_path = device_path.clone();
        s.config.selected_device_name = device_name;
        s.detecting = false;
        s.device_connected = is_target_device_connected(&devices, device_path.as_deref());
        (s.config.clone(), s.snapshot())
    };
    let saved = save_config(&cfg_to_save)?;
    if let Ok(mut s) = state.0.lock() {
        s.config = saved;
    }
    Ok(snapshot)
}

#[tauri::command]
fn start_device_detect(state: State<'_, AppState>) -> Result<EngineStatus, String> {
    release_all_keys();
    let mut s = state
        .0
        .lock()
        .map_err(|_| "自動検出を開始できませんでした。".to_string())?;
    s.detecting = true;
    Ok(s.snapshot())
}

#[tauri::command]
fn cancel_device_detect(state: State<'_, AppState>) -> Result<EngineStatus, String> {
    let mut s = state
        .0
        .lock()
        .map_err(|_| "自動検出の停止に失敗しました。".to_string())?;
    s.detecting = false;
    Ok(s.snapshot())
}

#[tauri::command]
fn set_paused(
    paused: bool,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<EngineStatus, String> {
    if paused {
        release_all_keys();
    }
    let snapshot = {
        let mut s = state
            .0
            .lock()
            .map_err(|_| "稼働状態の切り替えに失敗しました。".to_string())?;
        s.paused = paused;
        s.snapshot()
    };
    let _ = app.emit("engine-status-changed", snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
fn check_device_connection(state: State<'_, AppState>) -> Result<ConnectionCheckResult, String> {
    let devices = enumerate_keyboard_devices();
    let external_device_count = devices.iter().filter(|d| d.is_external).count();

    let mut s = state
        .0
        .lock()
        .map_err(|_| "接続確認を実行できませんでした。".to_string())?;

    let target_path = s.config.selected_device_path.clone();
    let os_connected = is_target_device_connected(&devices, target_path.as_deref());
    let matched = target_path
        .as_ref()
        .and_then(|target| devices.iter().find(|d| is_device_match(d, target, &devices)));
    s.device_connected = os_connected;

    let connection_kind = matched
        .map(|d| d.connection_kind)
        .or_else(|| target_path.as_deref().map(|p| classify_and_format_device(p).connection_kind));

    let device_name = s
        .config
        .selected_device_name
        .clone()
        .or_else(|| matched.map(|d| d.display_name.clone()));

    let has_registered_device = target_path.is_some();
    let summary = if !has_registered_device {
        "テンキーがまだ登録されていません。「テンキーを押して自動検出」で登録してください。".to_string()
    } else if !os_connected {
        "テンキーが見つかりません。電源を入れてキーを1回押すと自動で再接続します。".to_string()
    } else if !s.hook_active {
        s.hook_error
            .clone()
            .unwrap_or_else(|| "テンキーは接続されていますが、入力監視が停止しています。アプリを再起動してください。".to_string())
    } else if s.paused {
        "テンキーは接続中です（現在は一時停止のため通常入力を許可しています）。".to_string()
    } else {
        "正常に接続中です。通常入力を停止し、Mod-Tap のみ有効になっています。".to_string()
    };

    Ok(ConnectionCheckResult {
        has_registered_device,
        device_name,
        connection_kind,
        os_connected,
        hook_active: s.hook_active,
        paused: s.paused,
        last_input_at_ms: s.last_input_at_ms,
        last_input_key: s.last_input_key.clone(),
        external_device_count,
        summary,
    })
}

#[tauri::command]
fn get_engine_status(state: State<'_, AppState>) -> Result<EngineStatus, String> {
    state
        .0
        .lock()
        .map(|s| s.snapshot())
        .map_err(|_| "状態の確認に失敗しました。".to_string())
}

#[tauri::command]
fn set_active_profile(
    profile_id: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    mutate_and_save_config(
        &state.0,
        &app,
        "プロファイルの切り替えに失敗しました。",
        |cfg| {
            if !cfg.profiles.iter().any(|p| p.id == profile_id) {
                return Err("指定されたプロファイルが見つかりません。".to_string());
            }
            cfg.active_profile_id = profile_id;
            Ok(())
        },
    )?;
    Ok(())
}

#[tauri::command]
fn set_mini_overlay_visible(
    visible: bool,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let saved = mutate_and_save_config(
        &state.0,
        &app,
        "ミニ画面の設定更新に失敗しました。",
        |cfg| {
            cfg.show_mini_overlay = visible;
            Ok(())
        },
    )?;
    apply_mini_overlay_state(
        &app,
        saved.show_mini_overlay,
        saved.mini_overlay_expanded,
        is_main_window_open(&app),
        true,
    )?;
    Ok(saved)
}

#[tauri::command]
fn set_mini_overlay_expanded(
    expanded: bool,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let saved = mutate_and_save_config(
        &state.0,
        &app,
        "ミニ画面のサイズ設定更新に失敗しました。",
        |cfg| {
            cfg.mini_overlay_expanded = expanded;
            Ok(())
        },
    )?;
    if saved.show_mini_overlay {
        apply_mini_overlay_state(
            &app,
            true,
            saved.mini_overlay_expanded,
            is_main_window_open(&app),
            true,
        )?;
    }
    Ok(saved)
}

#[tauri::command]
fn reset_key_layout(
    profile_id: String,
    scope: ResetKeysScope,
    layer_index: usize,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    mutate_and_save_config(
        &state.0,
        &app,
        "キー配置の初期化に失敗しました。",
        |cfg| reset_profile_key_layout(cfg, &profile_id, scope, layer_index),
    )
}

#[tauri::command]
fn reset_all_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    // 修飾キー解放・レイヤー初期化・設定ファイル保存はすべてロック外で実行
    release_all_keys();
    sync_base_layer(0);
    let default_cfg = create_default_config();
    let saved = save_config(&default_cfg)?;
    let snapshot = {
        let mut s = state
            .0
            .lock()
            .map_err(|_| "設定の初期化に失敗しました。".to_string())?;
        s.config = saved.clone();
        s.paused = false;
        s.detecting = false;
        s.device_connected = false;
        s.base_layer = 0;
        s.active_layer = 0;
        s.last_input_at_ms = None;
        s.last_input_key = None;
        s.ll_last_handled = None;
        s.snapshot()
    };
    let _ = apply_mini_overlay_state(
        &app,
        saved.show_mini_overlay,
        saved.mini_overlay_expanded,
        is_main_window_open(&app),
        true,
    );
    let _ = app.emit("config-updated", saved.clone());
    let _ = app.emit("engine-status-changed", snapshot);
    let _ = app.emit(
        "layer-changed",
        LayerChangedEvent {
            active_layer: 0,
            base_layer: 0,
        },
    );
    Ok(saved)
}

#[tauri::command]
fn open_main_window(app: tauri::AppHandle) {
    show_main_window(&app);
}

#[tauri::command]
async fn pick_app_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    let owner_hwnd = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize);
    #[cfg(not(target_os = "windows"))]
    let owner_hwnd: Option<isize> = {
        let _ = app;
        None
    };

    tauri::async_runtime::spawn_blocking(move || launcher::pick_app_file_dialog(owner_hwnd))
        .await
        .map_err(|_| "ファイル選択ダイアログの処理に失敗しました。".to_string())?
}

#[tauri::command]
fn test_launch_app(path: String, args: String) -> Result<(), String> {
    launcher::launch_app(&path, &args)
}

#[tauri::command]
fn set_active_layer(
    layer: u8,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<u8, String> {
    let clamped = layer.min(2);
    sync_base_layer(clamped);
    if let Ok(mut s) = state.0.lock() {
        s.base_layer = clamped;
        s.active_layer = clamped;
    }
    let _ = app.emit(
        "layer-changed",
        LayerChangedEvent {
            active_layer: clamped,
            base_layer: clamped,
        },
    );
    Ok(clamped)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (loaded_cfg, notice) = load_config();
    let shared = Arc::new(Mutex::new(SharedEngineState {
        config: loaded_cfg,
        paused: false,
        detecting: false,
        device_connected: false,
        base_layer: 0,
        active_layer: 0,
        hook_active: false,
        hook_error: None,
        last_input_at_ms: None,
        last_input_key: None,
        ll_last_handled: None,
        startup_notice: notice,
        stop_flag: false,
    }));

    let shared_for_setup = shared.clone();
    let shared_for_exit = shared.clone();

    tauri::Builder::default()
        .manage(AppState(shared))
        .setup(move |app| {
            let handle = app.handle().clone();

            // システムトレイメニュー構築
            let open_item = MenuItem::with_id(app, "open", "設定画面を開く", true, None::<&str>)?;
            let toggle_mini_item = MenuItem::with_id(
                app,
                "toggle_mini_overlay",
                "ミニ画面を表示 / 非表示",
                true,
                None::<&str>,
            )?;
            let toggle_item =
                MenuItem::with_id(app, "toggle_pause", "一時停止 / 再開", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "終了", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[&open_item, &toggle_mini_item, &toggle_item, &quit_item],
            )?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("LeftHand Numpad")
                .on_menu_event({
                    let shared_ref = shared_for_setup.clone();
                    move |app_handle, event| match event.id.as_ref() {
                        "open" => show_main_window(app_handle),
                        "toggle_mini_overlay" => {
                            if let Ok(saved) = mutate_and_save_config(
                                &shared_ref,
                                app_handle,
                                "ミニ画面の設定更新に失敗しました。",
                                |cfg| {
                                    cfg.show_mini_overlay = !cfg.show_mini_overlay;
                                    Ok(())
                                },
                            ) {
                                let _ = apply_mini_overlay_state(
                                    app_handle,
                                    saved.show_mini_overlay,
                                    saved.mini_overlay_expanded,
                                    is_main_window_open(app_handle),
                                    true,
                                );
                            }
                        }
                        "toggle_pause" => {
                            let next_paused = if let Ok(s) = shared_ref.lock() {
                                !s.paused
                            } else {
                                return;
                            };
                            if next_paused {
                                release_all_keys();
                            }
                            if let Ok(mut s) = shared_ref.lock() {
                                s.paused = next_paused;
                                let snap = s.snapshot();
                                let _ = app_handle.emit("engine-status-changed", snap);
                            }
                        }
                        "quit" => {
                            stop_input_thread(&shared_ref);
                            app_handle.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;

            // 起動時のミニ画面表示設定を反映（メイン画面表示中は自動非表示）
            if let Ok(s) = shared_for_setup.lock() {
                if s.config.show_mini_overlay {
                    let expanded = s.config.mini_overlay_expanded;
                    drop(s);
                    let _ = apply_mini_overlay_state(
                        &handle,
                        true,
                        expanded,
                        is_main_window_open(&handle),
                        true,
                    );
                }
            }

            // Windows 入力フック＆Raw Inputスレッドを起動
            start_input_thread(handle, shared_for_setup.clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // 閉じるボタンはアプリ終了せず非表示へ格納する
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
                if window.label() == MINI_OVERLAY_LABEL {
                    let app_handle = window.app_handle().clone();
                    let state = app_handle.state::<AppState>();
                    let _ = mutate_and_save_config(
                        &state.0,
                        &app_handle,
                        "ミニ画面の設定更新に失敗しました。",
                        |cfg| {
                            cfg.show_mini_overlay = false;
                            Ok(())
                        },
                    );
                } else if window.label() == "main" {
                    sync_mini_overlay_for_main_state(window.app_handle(), Some(false));
                }
            }
            // メイン画面の最小化・復元に追従してミニ画面を自動切替
            WindowEvent::Resized(_) => {
                if window.label() == "main" {
                    sync_mini_overlay_for_main_state(window.app_handle(), None);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config_cmd,
            get_startup_notice,
            list_devices,
            select_device,
            start_device_detect,
            cancel_device_detect,
            set_paused,
            get_engine_status,
            check_device_connection,
            set_active_profile,
            set_active_layer,
            set_mini_overlay_visible,
            set_mini_overlay_expanded,
            reset_key_layout,
            reset_all_settings,
            open_main_window,
            pick_app_file,
            test_launch_app,
        ])
        .build(tauri::generate_context!())
        .expect("LeftHand Numpad の起動準備に失敗しました")
        .run(move |_app, event| {
            if let tauri::RunEvent::Exit = event {
                stop_input_thread(&shared_for_exit);
            }
        });
}
