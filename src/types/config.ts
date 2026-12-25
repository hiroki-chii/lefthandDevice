// Rustバックエンドと同期するデータ型・18キー配列メタデータ（うち16キー設定可）

export type ThemeMode = 'light' | 'dark' | 'system';

export type ResetKeysScope = 'currentLayer' | 'allLayers' | 'clearCurrentLayer';

export interface KeyBinding {
  tapLabel: string;
  tapAction: string;
  holdAction: string;
  tappingTermMs: number;
  permissiveHold: boolean;
}

export interface LayerConfig {
  name: string;
  keys: Record<string, KeyBinding>;
}

export interface Profile {
  id: string;
  name: string;
  targetApp: string;
  layers: LayerConfig[];
}

export interface AppConfig {
  version: number;
  theme: ThemeMode;
  selectedDevicePath: string | null;
  selectedDeviceName: string | null;
  includeSharedKeys?: boolean;
  includeTopRowDigits?: boolean;
  showMiniOverlay?: boolean;
  miniOverlayExpanded?: boolean;
  activeProfileId: string;
  profiles: Profile[];
}

export type ConnectionKind = 'bluetooth' | 'usbExternal' | 'internal' | 'virtual';

export interface InputDeviceInfo {
  devicePath: string;
  displayName: string;
  vidPid: string;
  isBluetooth: boolean;
  connectionKind: ConnectionKind;
  isExternal: boolean;
  connected: boolean;
}

export interface ConnectionCheckResult {
  hasRegisteredDevice: boolean;
  deviceName: string | null;
  connectionKind: ConnectionKind | null;
  osConnected: boolean;
  hookActive: boolean;
  paused: boolean;
  lastInputAtMs: number | null;
  lastInputKey: string | null;
  externalDeviceCount: number;
  summary: string;
}

export interface DeviceActivityEvent {
  timestampMs: number;
  keyLabel: string;
  keyId: string | null;
  activeLayer: number;
  baseLayer: number;
}

export interface LayerChangedEvent {
  activeLayer: number;
  baseLayer: number;
}

export interface KeyDebugEvent {
  scanCode: number;
  vkCode: number;
  isE0: boolean;
  active: boolean;
  paused: boolean;
  deviceConnected: boolean;
  hasDevice: boolean;
  matchedKeyId: string | null;
  activeLayer: number;
  baseLayer: number;
  fromTargetDevice: boolean;
  rawFallback: boolean;
  hookMissed: boolean;
  deviceName: string | null;
  devicePath: string | null;
}

export interface EngineStatus {
  paused: boolean;
  detecting: boolean;
  deviceConnected: boolean;
  activeLayer: number;
  baseLayer: number;
  hookActive: boolean;
}

/** エンジン状態の初期値 */
export const INITIAL_ENGINE_STATUS: EngineStatus = {
  paused: false,
  detecting: false,
  deviceConnected: false,
  activeLayer: 0,
  baseLayer: 0,
  hookActive: false,
};

/** Holdアクションが有効に設定されているか判定する */
export function hasHoldAction(holdAction: string): boolean {
  const trimmed = holdAction.trim();
  return trimmed !== '' && trimmed.toLowerCase() !== 'none';
}

export interface KeyStateEvent {
  keyId: string;
  phase: 'holding' | 'tap' | 'hold' | 'release';
  actionLabel: string;
  durationMs: number;
  termMs: number;
  activeLayer: number;
  baseLayer: number;
}

export interface ProfileAutoSwitchEvent {
  profileId: string;
  profileName: string;
  appName: string;
}

export interface PhysicalKeyMeta {
  id: string;
  code: string;
  colSpan?: number;
  rowSpan?: number;
  /** PC本体キーボードと共有のため Mod-Tap 割り当て不可（通常入力固定） */
  sharedLocked?: boolean;
}

/** PC本体キーボードと共有のため割り当て不可のキーか判定する */
export function isLockedSharedKey(keyId: string | null | undefined): boolean {
  return keyId === 'tab' || keyId === 'bs';
}

/** 18キー TK-TBP020 準拠配列（Tab / BS は通常入力固定、縦2行「Enter」・横2列「0」） */
export const NUMPAD_KEYS: PhysicalKeyMeta[] = [
  { id: 'tab', code: 'Tab', sharedLocked: true },
  { id: 'div', code: '/' },
  { id: 'mul', code: '*' },
  { id: 'bs', code: 'BS', sharedLocked: true },
  { id: '7', code: '7' },
  { id: '8', code: '8' },
  { id: '9', code: '9' },
  { id: 'sub', code: '-' },
  { id: '4', code: '4' },
  { id: '5', code: '5' },
  { id: '6', code: '6' },
  { id: 'add', code: '+' },
  { id: '1', code: '1' },
  { id: '2', code: '2' },
  { id: '3', code: '3' },
  { id: 'ent', code: 'Enter', rowSpan: 2 },
  { id: '0', code: '0', colSpan: 2 },
  { id: 'dot', code: '.' },
];

/** Holdアクションのクイック候補 */
export const HOLD_PRESETS = [
  { value: 'None', label: 'なし' },
  { value: 'Ctrl', label: 'Ctrl' },
  { value: 'Shift', label: 'Shift' },
  { value: 'Alt', label: 'Alt' },
  { value: 'Win', label: 'Win' },
  { value: 'Space', label: 'Space' },
  { value: 'LAYER_NEXT', label: 'LAYER_NEXT 循環切替' },
  { value: 'TO(0)', label: 'TO(0) ベース固定' },
  { value: 'TO(1)', label: 'TO(1) 編集固定' },
  { value: 'TO(2)', label: 'TO(2) ツール固定' },
  { value: 'MO(0)', label: 'MO(0) ベース一時' },
  { value: 'MO(1)', label: 'MO(1) 編集一時' },
  { value: 'MO(2)', label: 'MO(2) ツール一時' },
];

/** Tapアクションのクイック候補 */
export const TAP_PRESETS = [
  'None',
  'LAYER_NEXT',
  'TO(0)',
  'TO(1)',
  'TO(2)',
  'Ctrl+Z',
  'Ctrl+Shift+Z',
  'Ctrl+Y',
  'Ctrl+C',
  'Ctrl+X',
  'Ctrl+V',
  'Ctrl+S',
  'Ctrl+Shift+S',
  'Ctrl+A',
  'Ctrl+D',
  'Ctrl+F',
  'Ctrl+H',
  'Ctrl+W',
  'Ctrl+0',
  'Ctrl+-',
  'Ctrl++',
  'Ctrl+Tab',
  'Ctrl+Shift+Tab',
  'Space',
  'Enter',
  'Esc',
  'Tab',
  'Backspace',
  'Delete',
  'Left',
  'Right',
  'Up',
  'Down',
  'Home',
  'End',
  'PageUp',
  'PageDown',
  'B',
  'C',
  'E',
  'G',
  'H',
  'I',
  'M',
  'P',
  'R',
  '[',
  ']',
];

/** 空のキー割り当てを生成 */
export function emptyKeyBinding(): KeyBinding {
  return {
    tapLabel: '未設定',
    tapAction: 'None',
    holdAction: 'None',
    tappingTermMs: 200,
    permissiveHold: true,
  };
}
