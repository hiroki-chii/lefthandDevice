// 上部ヘッダー（モバイルメニュー、アプリ名、レイヤー切替ピル、緊急解除チップ）

import { Bluetooth, BluetoothOff, LayoutGrid, Menu, PictureInPicture2 } from 'lucide-react';
import type { LayerConfig } from '../types/config';

interface HeaderProps {
  profileName: string;
  layers: LayerConfig[];
  activeLayer: number;
  isMomentaryLayer: boolean;
  paused: boolean;
  hasDevice: boolean;
  deviceConnected: boolean;
  showMiniOverlay: boolean;
  onOpenMobileMenu: () => void;
  onSelectLayer: (layerIdx: number) => void;
  onOpenConnectionCheck: () => void;
  onToggleMiniOverlay: () => void;
}

export function Header({
  profileName,
  layers,
  activeLayer,
  isMomentaryLayer,
  paused,
  hasDevice,
  deviceConnected,
  showMiniOverlay,
  onOpenMobileMenu,
  onSelectLayer,
  onOpenConnectionCheck,
  onToggleMiniOverlay,
}: HeaderProps) {
  return (
    <header
      className="shrink-0 flex flex-wrap items-center justify-between gap-2 px-4 sm:px-6 py-3 border-b"
      style={{
        backgroundColor: 'var(--bg)',
        borderColor: 'var(--border)',
      }}
    >
      {/* 左：モバイルメニュー＋アプリタイトル＋アクティブプロファイル */}
      <div className="flex items-center gap-2.5 min-w-0">
        <button
          type="button"
          onClick={onOpenMobileMenu}
          className="md:hidden w-9 h-9 rounded-full flex items-center justify-center border shrink-0"
          style={{
            backgroundColor: 'var(--surface)',
            borderColor: 'var(--border)',
            color: 'var(--text)',
          }}
          aria-label="メニューを開く"
        >
          <Menu className="w-4 h-4" />
        </button>

        <div
          className="w-7 h-7 rounded-lg flex items-center justify-center shrink-0"
          style={{
            backgroundColor: 'var(--tonal)',
            color: 'var(--tonal-fg)',
          }}
        >
          <LayoutGrid className="w-3.5 h-3.5" />
        </div>
        <span className="text-sm font-semibold truncate">LeftHand Numpad</span>
        <span
          className="px-2.5 py-0.5 rounded-full text-xs font-medium shrink-0"
          style={{
            backgroundColor: 'var(--tonal)',
            color: 'var(--tonal-fg)',
          }}
        >
          {profileName}
        </span>
      </div>

      {/* 中央：レイヤー切替ピル */}
      <div
        className="flex items-center p-0.5 rounded-full border overflow-x-auto max-w-full"
        style={{
          backgroundColor: 'var(--surface)',
          borderColor: 'var(--border)',
        }}
        role="tablist"
        aria-label="レイヤー切替"
      >
        {layers.map((layer, idx) => {
          const active = idx === activeLayer;
          return (
            <button
              key={idx}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => onSelectLayer(idx)}
              className="px-3 py-1 rounded-full text-xs font-medium whitespace-nowrap transition-colors flex items-center gap-1.5"
              style={{
                backgroundColor: active ? 'var(--accent)' : 'transparent',
                color: active ? 'var(--accent-fg)' : 'var(--muted)',
              }}
            >
              {active && (
                <span
                  className="w-1.5 h-1.5 rounded-full shrink-0"
                  style={{ backgroundColor: 'var(--accent-fg)' }}
                />
              )}
              <span>{layer.name.trim() || `Layer ${idx}`}</span>
              {active && isMomentaryLayer && (
                <span
                  className="px-1.5 py-0.2 rounded-full text-xs font-semibold"
                  style={{
                    backgroundColor: 'color-mix(in srgb, var(--accent-fg) 20%, transparent)',
                    color: 'var(--accent-fg)',
                  }}
                >
                  一時
                </span>
              )}
            </button>
          );
        })}
      </div>

      {/* 右：ミニ表示トグル＋接続状態チップ＋緊急解除ホットキー案内 */}
      <div className="flex flex-wrap items-center gap-2 shrink-0">
        <button
          type="button"
          onClick={onToggleMiniOverlay}
          aria-pressed={showMiniOverlay}
          className="flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium border transition-colors hover:opacity-85"
          style={{
            backgroundColor: showMiniOverlay ? 'var(--tonal)' : 'var(--card)',
            borderColor: 'var(--border)',
            color: showMiniOverlay ? 'var(--tonal-fg)' : 'var(--muted)',
          }}
          title={
            showMiniOverlay
              ? 'ミニ表示 ON（メイン画面を閉じている間に右下へ表示）／クリックで無効化'
              : 'ミニ表示を有効にする（メイン画面を閉じている間に右下へ表示）'
          }
        >
          <PictureInPicture2 className="w-3.5 h-3.5 shrink-0" />
          {showMiniOverlay && (
            <span
              className="w-1.5 h-1.5 rounded-full shrink-0"
              style={{ backgroundColor: 'var(--accent)' }}
            />
          )}
          <span>ミニ表示</span>
        </button>

        <button
          type="button"
          onClick={onOpenConnectionCheck}
          className="flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs border transition-opacity hover:opacity-85"
          style={{
            backgroundColor:
              hasDevice && deviceConnected ? 'var(--success-bg)' : 'var(--warn-bg)',
            borderColor: 'var(--border)',
            color:
              hasDevice && deviceConnected ? 'var(--success-fg)' : 'var(--warn-fg)',
          }}
          title="クリックして接続確認を開く"
        >
          {hasDevice && deviceConnected ? (
            <Bluetooth className="w-3.5 h-3.5" />
          ) : (
            <BluetoothOff className="w-3.5 h-3.5" />
          )}
          <span>
            {hasDevice ? (deviceConnected ? '接続中' : '切断') : '未登録'}
          </span>
        </button>

        <div
          className="hidden lg:flex items-center gap-1.5 px-3 py-1 rounded-full text-xs border shrink-0"
          style={{
            backgroundColor: 'var(--card)',
            borderColor: 'var(--border)',
            color: 'var(--muted)',
          }}
          title="誤作動時やパスワード入力時に即座に素通しへ戻せます"
        >
          <span
            className="w-2 h-2 rounded-full"
            style={{ backgroundColor: paused ? 'var(--warn-fg)' : 'var(--success-fg)' }}
          />
          <span>{paused ? '一時停止中' : '緊急解除: Ctrl+Alt+Pause'}</span>
        </div>
      </div>
    </header>
  );
}
