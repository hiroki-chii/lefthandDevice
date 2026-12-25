// Rustバックエンドと同期するデータ型・18キー配列メタデータ（うち16キー設定可）

export type ThemeMode = 'light' | 'dark' | 'system';

export type ResetKeysScope = 'currentLayer' | 'allLayers' | 'clearCurrentLayer';

export type ActionType = 'shortcut' | 'macro' | 'launchApp';

export type MacroStep =
  | { kind: 'key'; action: string }
  | { kind: 'delay'; ms: number }
  | { kind: 'text'; text: string };

export interface AppLaunchConfig {
  path: string;
  args: string;
}

export interface KeyBinding {
  tapLabel: string;
  tapAction: string;
  holdAction: string;
  tappingTermMs: number;
  permissiveHold: boolean;
  tapType?: ActionType;
  tapMacro?: MacroStep[];
  tapApp?: AppLaunchConfig | null;
  holdType?: ActionType;
  holdMacro?: MacroStep[];
  holdApp?: AppLaunchConfig | null;
}

export const MAX_MACRO_STEPS = 32;
export const MIN_MACRO_DELAY_MS = 10;
export const MAX_MACRO_DELAY_MS = 5000;
export const MAX_MACRO_TEXT_LEN = 200;
export const MAX_APP_PATH_LEN = 512;
export const MAX_APP_ARGS_LEN = 256;

/** 未定義を 'shortcut' として正規化してアクション種別を返す */
export function getActionType(t?: ActionType): ActionType {
  return t ?? 'shortcut';
}

/** パスから拡張子(.exe/.lnk)を除いた短いアプリ表示名を抽出する */
export function extractAppDisplayName(path: string): string {
  const trimmed = path.trim().replace(/^"(.*)"$/, '$1').trim();
  if (!trimmed) return '未設定';
  const parts = trimmed.split(/[\\/]/);
  const fileName = parts[parts.length - 1] || trimmed;
  return fileName.replace(/\.(exe|lnk)$/i, '') || fileName;
}

/** Holdアクションが有効に設定されているか判定する（文字列のみ・後方互換用） */
export function hasHoldAction(holdAction: string): boolean {
  const trimmed = holdAction.trim();
  return trimmed !== '' && trimmed.toLowerCase() !== 'none';
}

/** KeyBinding全体でHoldアクションが有効に設定されているか判定する */
export function hasHoldBinding(binding: KeyBinding): boolean {
  const type = getActionType(binding.holdType);
  if (type === 'macro') {
    return (binding.holdMacro?.length ?? 0) > 0;
  }
  if (type === 'launchApp') {
    return Boolean(binding.holdApp?.path.trim());
  }
  return hasHoldAction(binding.holdAction);
}

/** Tap側の要約テキストを返す */
export function formatTapSummary(binding: KeyBinding): string {
  const type = getActionType(binding.tapType);
  if (type === 'macro') {
    const len = binding.tapMacro?.length ?? 0;
    return len > 0 ? `マクロ (${len})` : 'マクロ未設定';
  }
  if (type === 'launchApp') {
    const p = binding.tapApp?.path.trim() ?? '';
    return p ? `起動: ${extractAppDisplayName(p)}` : 'アプリ未設定';
  }
  return binding.tapAction || '未設定';
}

/** Hold側の要約テキストを返す */
export function formatHoldSummary(binding: KeyBinding): string {
  const type = getActionType(binding.holdType);
  if (type === 'macro') {
    const len = binding.holdMacro?.length ?? 0;
    return len > 0 ? `マクロ (${len})` : 'なし';
  }
  if (type === 'launchApp') {
    const p = binding.holdApp?.path.trim() ?? '';
    return p ? `起動: ${extractAppDisplayName(p)}` : 'なし';
  }
  return hasHoldAction(binding.holdAction) ? binding.holdAction : 'なし';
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
  { value: 'TO(0)', label: 'TO(0) L0固定' },
  { value: 'TO(1)', label: 'TO(1) L1固定' },
  { value: 'TO(2)', label: 'TO(2) L2固定' },
  { value: 'MO(0)', label: 'MO(0) L0一時' },
  { value: 'MO(1)', label: 'MO(1) L1一時' },
  { value: 'MO(2)', label: 'MO(2) L2一時' },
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

/** マクロのキー入力手順で選べるクイック候補 */
export const MACRO_KEY_PRESETS = TAP_PRESETS.filter(
  (preset) => preset !== 'None' && preset !== 'LAYER_NEXT' && !preset.startsWith('TO('),
);

/** Windows標準アプリのクイック候補 */
export const APP_QUICK_PRESETS: Array<{ label: string; path: string }> = [
  { label: 'メモ帳', path: 'C:\\Windows\\System32\\notepad.exe' },
  { label: '電卓', path: 'C:\\Windows\\System32\\calc.exe' },
  { label: 'エクスプローラー', path: 'C:\\Windows\\explorer.exe' },
  { label: 'ペイント', path: 'C:\\Windows\\System32\\mspaint.exe' },
];

/** 空のキー割り当てを生成 */
export function emptyKeyBinding(): KeyBinding {
  return {
    tapLabel: '未設定',
    tapAction: 'None',
    holdAction: 'None',
    tappingTermMs: 200,
    permissiveHold: true,
    tapType: 'shortcut',
    tapMacro: [],
    tapApp: null,
    holdType: 'shortcut',
    holdMacro: [],
    holdApp: null,
  };
}
