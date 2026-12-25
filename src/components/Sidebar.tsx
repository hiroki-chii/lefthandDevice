// 左サイドバー（折りたたみ対応・モバイル時はスライドインドロワー）

import {
  Activity,
  Bluetooth,
  BluetoothOff,
  ChevronLeft,
  ChevronRight,
  Copy,
  Monitor,
  Moon,
  Pause,
  Pencil,
  Play,
  Plus,
  RotateCcw,
  Sun,
  Trash2,
  X,
} from 'lucide-react';
import { useRef } from 'react';
import type { DeviceActivityEvent, EngineStatus, Profile, ThemeMode } from '../types/config';

interface SidebarProps {
  profiles: Profile[];
  activeProfileId: string;
  selectedDeviceName: string | null;
  selectedDevicePath: string | null;
  status: EngineStatus;
  lastActivity: DeviceActivityEvent | null;
  theme: ThemeMode;
  collapsed: boolean;
  mobileOpen: boolean;
  onToggleCollapse: () => void;
  onCloseMobile: () => void;
  onSelectProfile: (id: string) => void;
  onCreateProfile: () => void;
  onDuplicateProfile: (id: string) => void;
  onDeleteProfile: (id: string) => void;
  onRenameProfile: (id: string, name: string, commitIfEmpty?: boolean) => void;
  onUpdateTargetApp: (id: string, targetApp: string) => void;
  onOpenDeviceModal: () => void;
  onQuickCheck: () => void;
  onChangeTheme: (theme: ThemeMode) => void;
  onTogglePause: () => void;
  onOpenResetAllModal: () => void;
}

export function Sidebar({
  profiles,
  activeProfileId,
  selectedDeviceName,
  selectedDevicePath,
  status,
  lastActivity,
  theme,
  collapsed,
  mobileOpen,
  onToggleCollapse,
  onCloseMobile,
  onSelectProfile,
  onCreateProfile,
  onDuplicateProfile,
  onDeleteProfile,
  onRenameProfile,
  onUpdateTargetApp,
  onOpenDeviceModal,
  onQuickCheck,
  onChangeTheme,
  onTogglePause,
  onOpenResetAllModal,
}: SidebarProps) {
  const activeProfile = profiles.find((p) => p.id === activeProfileId);
  const hasDevice = Boolean(selectedDevicePath);
  const desktopNameInputRef = useRef<HTMLInputElement | null>(null);
  const mobileNameInputRef = useRef<HTMLInputElement | null>(null);

  const inner = (isMobileDrawer: boolean) => {
    const showFull = isMobileDrawer || !collapsed;
    return (
      <div
        className="flex flex-col h-full border-r select-none"
        style={{
          backgroundColor: 'var(--sidebar)',
          borderColor: 'var(--border)',
          color: 'var(--text)',
        }}
      >
        {/* 上部：新規プロファイル + 折りたたみボタン */}
        <div className="p-3.5 flex items-center justify-between gap-2">
          {showFull ? (
            <button
              type="button"
              onClick={onCreateProfile}
              className="flex-1 flex items-center justify-center gap-1.5 px-3.5 py-2.5 rounded-full text-xs font-medium border transition-colors hover:opacity-90"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--text)',
              }}
            >
              <Plus className="w-3.5 h-3.5" />
              <span className="truncate">新規プロファイル</span>
            </button>
          ) : (
            <button
              type="button"
              onClick={onCreateProfile}
              className="w-10 h-10 mx-auto rounded-full flex items-center justify-center border transition-colors hover:opacity-90"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--text)',
              }}
              title="新規プロファイル"
            >
              <Plus className="w-4 h-4" />
            </button>
          )}

          {isMobileDrawer ? (
            <button
              type="button"
              onClick={onCloseMobile}
              className="w-8 h-8 rounded-full flex items-center justify-center border shrink-0"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--muted)',
              }}
              title="閉じる"
            >
              <X className="w-4 h-4" />
            </button>
          ) : (
            <button
              type="button"
              onClick={onToggleCollapse}
              className="w-8 h-8 rounded-full flex items-center justify-center border shrink-0 hover:opacity-80"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--muted)',
              }}
              title={collapsed ? 'サイドバーを開く' : 'サイドバーを折りたたむ'}
            >
              {collapsed ? (
                <ChevronRight className="w-4 h-4" />
              ) : (
                <ChevronLeft className="w-4 h-4" />
              )}
            </button>
          )}
        </div>

        {/* プロファイル一覧 */}
        {showFull && (
          <div className="px-4 pb-1.5 text-xs font-medium" style={{ color: 'var(--muted)' }}>
            プロファイル
          </div>
        )}
        <div className="px-2.5 space-y-1 flex-1 overflow-y-auto subtle-scroll">
          {profiles.map((p) => {
            const active = p.id === activeProfileId;
            return (
              <div
                key={p.id}
                className="group flex items-center gap-1 rounded-full px-1 py-0.5 transition-colors"
                style={{
                  backgroundColor: active ? 'var(--tonal)' : 'transparent',
                }}
              >
                <button
                  type="button"
                  onClick={() => {
                    onSelectProfile(p.id);
                    if (isMobileDrawer) onCloseMobile();
                  }}
                  className="flex-1 flex items-center gap-2.5 px-2.5 py-2 rounded-full text-xs font-medium text-left min-w-0"
                  style={{
                    color: active ? 'var(--tonal-fg)' : 'var(--text)',
                  }}
                  title={p.name}
                >
                  <span
                    className="w-2 h-2 rounded-full shrink-0"
                    style={{ backgroundColor: active ? 'var(--accent)' : 'var(--muted)' }}
                  />
                  {showFull && <span className="truncate flex-1">{p.name}</span>}
                </button>

                {showFull && active && (
                  <div className="flex items-center pr-1 gap-0.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => {
                        const input = isMobileDrawer
                          ? mobileNameInputRef.current
                          : desktopNameInputRef.current;
                        input?.focus();
                        input?.select();
                      }}
                      className="w-6 h-6 rounded-full flex items-center justify-center opacity-70 hover:opacity-100"
                      style={{ color: 'var(--tonal-fg)' }}
                      title="名前を変更"
                    >
                      <Pencil className="w-3 h-3" />
                    </button>
                    <button
                      type="button"
                      onClick={() => onDuplicateProfile(p.id)}
                      className="w-6 h-6 rounded-full flex items-center justify-center opacity-70 hover:opacity-100"
                      style={{ color: 'var(--tonal-fg)' }}
                      title="複製"
                    >
                      <Copy className="w-3 h-3" />
                    </button>
                    {profiles.length > 1 && (
                      <button
                        type="button"
                        onClick={() => onDeleteProfile(p.id)}
                        className="w-6 h-6 rounded-full flex items-center justify-center opacity-70 hover:opacity-100"
                        style={{ color: 'var(--err-fg)' }}
                        title="削除"
                      >
                        <Trash2 className="w-3 h-3" />
                      </button>
                    )}
                  </div>
                )}
              </div>
            );
          })}

          {/* アクティブプロファイルの名前・自動切替アプリ設定 */}
          {showFull && activeProfile && (
            <div className="px-2 pt-3 space-y-2.5">
              <label className="block space-y-1">
                <span className="text-xs" style={{ color: 'var(--muted)' }}>
                  プロファイル名
                </span>
                <input
                  ref={isMobileDrawer ? mobileNameInputRef : desktopNameInputRef}
                  type="text"
                  maxLength={64}
                  value={activeProfile.name}
                  onChange={(e) => onRenameProfile(activeProfile.id, e.target.value, false)}
                  onBlur={(e) => onRenameProfile(activeProfile.id, e.target.value, true)}
                  placeholder="無題プロファイル"
                  className="w-full px-3 py-1.5 rounded-xl text-xs border outline-none"
                  style={{
                    backgroundColor: 'var(--input)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                />
              </label>

              <label className="block space-y-1">
                <span className="text-xs" style={{ color: 'var(--muted)' }}>
                  自動切替アプリ（例: Code.exe）
                </span>
                <input
                  type="text"
                  value={activeProfile.targetApp}
                  onChange={(e) => onUpdateTargetApp(activeProfile.id, e.target.value)}
                  placeholder="空欄で手動切替のみ"
                  className="w-full px-3 py-1.5 rounded-xl text-xs border outline-none"
                  style={{
                    backgroundColor: 'var(--input)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                />
              </label>
            </div>
          )}
        </div>

        {/* 接続中デバイスカード */}
        {showFull && (
          <div className="p-3">
            <div
              className="rounded-2xl p-3 border space-y-2"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
              }}
            >
              <button
                type="button"
                onClick={onOpenDeviceModal}
                className="w-full text-left space-y-1.5 transition-opacity hover:opacity-85"
              >
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-2 min-w-0">
                    {hasDevice && status.deviceConnected ? (
                      <Bluetooth className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--success-fg)' }} />
                    ) : (
                      <BluetoothOff className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--warn-fg)' }} />
                    )}
                    <span className="text-xs font-semibold truncate">
                      {hasDevice
                        ? selectedDeviceName || '登録済みテンキー'
                        : 'テンキー未登録'}
                    </span>
                  </div>
                  <span
                    className="px-2 py-0.5 rounded-full text-xs font-medium shrink-0"
                    style={{
                      backgroundColor:
                        hasDevice && status.deviceConnected
                          ? 'var(--success-bg)'
                          : 'var(--warn-bg)',
                      color:
                        hasDevice && status.deviceConnected
                          ? 'var(--success-fg)'
                          : 'var(--warn-fg)',
                    }}
                  >
                    {hasDevice ? (status.deviceConnected ? '接続中' : '待機中') : '設定'}
                  </span>
                </div>
                <div className="text-xs" style={{ color: 'var(--muted)' }}>
                  {hasDevice
                    ? status.deviceConnected
                      ? status.paused
                        ? '一時停止中（通常入力を許可）'
                        : '接続中（通常入力を完全停止）'
                      : '電源を入れてキーを押すと自動再接続'
                    : 'クリックしてテンキーを自動登録'}
                </div>
                {lastActivity && hasDevice && (
                  <div className="text-xs" style={{ color: 'var(--success-fg)' }}>
                    最終反応: {lastActivity.keyLabel}
                  </div>
                )}
              </button>

              <button
                type="button"
                onClick={onQuickCheck}
                className="w-full flex items-center justify-center gap-1.5 px-2.5 py-1.5 rounded-full text-xs font-medium border transition-colors hover:opacity-90"
                style={{
                  backgroundColor: 'var(--surface)',
                  borderColor: 'var(--border)',
                  color: 'var(--text)',
                }}
              >
                <Activity className="w-3 h-3" />
                <span>接続を確認</span>
              </button>
            </div>
          </div>
        )}

        {/* 下部：テーマ切替（ライト/ダーク/システム） + 一時停止 */}
        <div
          className="px-3 py-3 border-t space-y-2.5"
          style={{ borderColor: 'var(--border)' }}
        >
          {showFull && (
            <div
              className="flex items-center p-0.5 rounded-full border"
              style={{
                backgroundColor: 'var(--surface)',
                borderColor: 'var(--border)',
              }}
              role="group"
              aria-label="テーマ切替"
            >
              {(
                [
                  { id: 'light', label: 'ライト', Icon: Sun },
                  { id: 'dark', label: 'ダーク', Icon: Moon },
                  { id: 'system', label: 'システム', Icon: Monitor },
                ] as const
              ).map(({ id, label, Icon }) => {
                const active = theme === id;
                return (
                  <button
                    key={id}
                    type="button"
                    onClick={() => onChangeTheme(id)}
                    className="flex-1 flex items-center justify-center gap-1 py-1 rounded-full text-xs font-medium transition-colors"
                    style={{
                      backgroundColor: active ? 'var(--card)' : 'transparent',
                      color: active ? 'var(--text)' : 'var(--muted)',
                    }}
                    title={label}
                  >
                    <Icon className="w-3 h-3" />
                    <span>{label}</span>
                  </button>
                );
              })}
            </div>
          )}

          <button
            type="button"
            onClick={onTogglePause}
            className="w-full flex items-center justify-center gap-1.5 px-3 py-2 rounded-full text-xs font-medium border transition-colors"
            style={{
              backgroundColor: status.paused ? 'var(--warn-bg)' : 'var(--card)',
              borderColor: status.paused ? 'var(--warn-fg)' : 'var(--border)',
              color: status.paused ? 'var(--warn-fg)' : 'var(--text)',
            }}
            title={status.paused ? '再開する' : '一時停止する'}
          >
            {status.paused ? <Play className="w-3.5 h-3.5" /> : <Pause className="w-3.5 h-3.5" />}
            {showFull && <span>{status.paused ? '再開する' : '一時停止（素通し）'}</span>}
          </button>

          <button
            type="button"
            onClick={onOpenResetAllModal}
            className="w-full flex items-center justify-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium border transition-opacity hover:opacity-85"
            style={{
              backgroundColor: 'transparent',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
            title="すべての設定を初期状態に戻す"
          >
            <RotateCcw className="w-3 h-3 shrink-0" />
            {showFull && <span>すべての設定を初期化</span>}
          </button>
        </div>
      </div>
    );
  };

  return (
    <>
      {/* デスクトップ常設サイドバー */}
      <aside
        className="hidden md:block shrink-0 h-full transition-all duration-200"
        style={{ width: collapsed ? '72px' : '264px' }}
      >
        {inner(false)}
      </aside>

      {/* モバイル用スライドインオーバーレイドロワー */}
      {mobileOpen && (
        <div className="md:hidden fixed inset-0 z-50 flex">
          <div className="w-[272px] max-w-[85vw] h-full shadow-xl">{inner(true)}</div>
          <button
            type="button"
            aria-label="メニューを閉じる"
            className="flex-1 bg-black/30"
            onClick={onCloseMobile}
          />
        </div>
      )}
    </>
  );
}
