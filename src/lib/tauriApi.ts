// Tauri IPC コマンド＆イベント購読ラッパー

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppConfig,
  ConnectionCheckResult,
  DeviceActivityEvent,
  EngineStatus,
  InputDeviceInfo,
  KeyDebugEvent,
  KeyStateEvent,
  LayerChangedEvent,
  ProfileAutoSwitchEvent,
  ResetKeysScope,
} from '../types/config';

export async function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>('get_config');
}

export async function saveConfig(config: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>('save_config_cmd', { config });
}

export async function getStartupNotice(): Promise<string | null> {
  return invoke<string | null>('get_startup_notice');
}

export async function listDevices(): Promise<InputDeviceInfo[]> {
  return invoke<InputDeviceInfo[]>('list_devices');
}

export async function selectDevice(
  devicePath: string | null,
  deviceName: string | null,
): Promise<EngineStatus> {
  return invoke<EngineStatus>('select_device', { devicePath, deviceName });
}

export async function startDeviceDetect(): Promise<EngineStatus> {
  return invoke<EngineStatus>('start_device_detect');
}

export async function cancelDeviceDetect(): Promise<EngineStatus> {
  return invoke<EngineStatus>('cancel_device_detect');
}

export async function setPaused(paused: boolean): Promise<EngineStatus> {
  return invoke<EngineStatus>('set_paused', { paused });
}

export async function getEngineStatus(): Promise<EngineStatus> {
  return invoke<EngineStatus>('get_engine_status');
}

export async function setActiveProfile(profileId: string): Promise<void> {
  return invoke<void>('set_active_profile', { profileId });
}

export async function setActiveLayer(layer: number): Promise<number> {
  return invoke<number>('set_active_layer', { layer });
}

export async function checkDeviceConnection(): Promise<ConnectionCheckResult> {
  return invoke<ConnectionCheckResult>('check_device_connection');
}

export async function setMiniOverlayVisible(visible: boolean): Promise<AppConfig> {
  return invoke<AppConfig>('set_mini_overlay_visible', { visible });
}

export async function setMiniOverlayExpanded(expanded: boolean): Promise<AppConfig> {
  return invoke<AppConfig>('set_mini_overlay_expanded', { expanded });
}

export async function openMainWindow(): Promise<void> {
  return invoke<void>('open_main_window');
}

export async function resetKeyLayout(
  profileId: string,
  scope: ResetKeysScope,
  layerIndex: number,
): Promise<AppConfig> {
  return invoke<AppConfig>('reset_key_layout', { profileId, scope, layerIndex });
}

export async function resetAllSettings(): Promise<AppConfig> {
  return invoke<AppConfig>('reset_all_settings');
}

export async function pickAppFile(): Promise<string | null> {
  return invoke<string | null>('pick_app_file');
}

export async function testLaunchApp(path: string, args: string): Promise<void> {
  return invoke<void>('test_launch_app', { path, args });
}

// イベント購読群
export function onConfigUpdated(cb: (cfg: AppConfig) => void): Promise<UnlistenFn> {
  return listen<AppConfig>('config-updated', (e) => cb(e.payload));
}

export function onKeyState(cb: (ev: KeyStateEvent) => void): Promise<UnlistenFn> {
  return listen<KeyStateEvent>('key-state-event', (e) => cb(e.payload));
}

export function onEngineStatusChanged(cb: (st: EngineStatus) => void): Promise<UnlistenFn> {
  return listen<EngineStatus>('engine-status-changed', (e) => cb(e.payload));
}

export function onDeviceDetected(cb: (dev: InputDeviceInfo) => void): Promise<UnlistenFn> {
  return listen<InputDeviceInfo>('device-detected', (e) => cb(e.payload));
}

export function onDeviceConnectionChanged(cb: (connected: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>('device-connection-changed', (e) => cb(e.payload));
}

export function onLayerChanged(cb: (ev: LayerChangedEvent) => void): Promise<UnlistenFn> {
  return listen<LayerChangedEvent>('layer-changed', (e) => cb(e.payload));
}

export function onProfileAutoSwitched(cb: (ev: ProfileAutoSwitchEvent) => void): Promise<UnlistenFn> {
  return listen<ProfileAutoSwitchEvent>('profile-auto-switched', (e) => cb(e.payload));
}

export function onDeviceActivity(cb: (ev: DeviceActivityEvent) => void): Promise<UnlistenFn> {
  return listen<DeviceActivityEvent>('device-activity', (e) => cb(e.payload));
}

export function onKeyDebug(cb: (ev: KeyDebugEvent) => void): Promise<UnlistenFn> {
  return listen<KeyDebugEvent>('key-debug-event', (e) => cb(e.payload));
}

export function onActionError(cb: (message: string) => void): Promise<UnlistenFn> {
  return listen<string>('action-error', (e) => cb(e.payload));
}
