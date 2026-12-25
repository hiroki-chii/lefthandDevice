// 中央ビジュアル18キーテンキー配列（実機ライブ連動・Tab / BS は通常入力固定）

import { AppWindow, Layers, ListOrdered, Lock, RotateCcw } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import {
  emptyKeyBinding,
  formatHoldSummary,
  formatTapSummary,
  getActionType,
  hasHoldBinding,
  isLockedSharedKey,
  NUMPAD_KEYS,
  type KeyBinding,
  type KeyDebugEvent,
  type KeyStateEvent,
} from '../types/config';

interface NumpadGridProps {
  keys: Record<string, KeyBinding>;
  selectedKeyId: string;
  liveEvent: KeyStateEvent | null;
  lastDebugEvent: KeyDebugEvent | null;
  paused: boolean;
  hookActive: boolean;
  deviceConnected: boolean;
  activeLayerIndex: number;
  activeLayerName: string;
  isMomentaryLayer: boolean;
  onSelectKey: (keyId: string) => void;
  onOpenDeviceModal: () => void;
  onOpenResetModal: () => void;
  onEnableSharedKeys: () => void;
  onEnableTopRowDigits: () => void;
  onQuickRegisterDevice: (devicePath: string, deviceName: string | null) => void;
}

function isNonExtendedEnterKey(keyId: string | null): boolean {
  return keyId === 'ent';
}

function isTopRowDigitScan(scanCode: number): boolean {
  return scanCode >= 0x02 && scanCode <= 0x0b;
}

function formatHex2(num: number): string {
  return `0x${num.toString(16).toUpperCase().padStart(2, '0')}`;
}

interface VisualKeyState {
  phase: 'idle' | 'holding' | 'tap' | 'hold';
  progress: number;
}

export function NumpadGrid({
  keys,
  selectedKeyId,
  liveEvent,
  lastDebugEvent,
  paused,
  hookActive,
  deviceConnected,
  activeLayerIndex,
  activeLayerName,
  isMomentaryLayer,
  onSelectKey,
  onOpenDeviceModal,
  onOpenResetModal,
  onEnableSharedKeys,
  onEnableTopRowDigits,
  onQuickRegisterDevice,
}: NumpadGridProps) {
  const [keyStates, setKeyStates] = useState<Record<string, VisualKeyState>>({});
  const [statusLabel, setStatusLabel] = useState<{
    text: string;
    tone: 'neutral' | 'tap' | 'hold';
  }>({ text: '待機中', tone: 'neutral' });

  const holdTimersRef = useRef<Record<string, number>>({});
  const holdStartRef = useRef<Record<string, { downAt: number; term: number; fired: boolean }>>({});

  // 実機からの key-state-event を反映
  useEffect(() => {
    if (!liveEvent) return;
    const { keyId, phase, actionLabel, durationMs, termMs } = liveEvent;

    if (phase === 'holding') {
      const startedAt = performance.now();
      holdStartRef.current[keyId] = { downAt: startedAt, term: termMs, fired: false };
      setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'holding', progress: 0 } }));

      const tick = () => {
        const entry = holdStartRef.current[keyId];
        if (!entry || entry.fired) return;
        const pct = Math.min(100, ((performance.now() - entry.downAt) / entry.term) * 100);
        setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'holding', progress: pct } }));
        if (pct < 100) {
          holdTimersRef.current[keyId] = requestAnimationFrame(tick);
        }
      };
      holdTimersRef.current[keyId] = requestAnimationFrame(tick);
    } else if (phase === 'tap') {
      cancelAnimationFrame(holdTimersRef.current[keyId]);
      delete holdStartRef.current[keyId];
      setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'tap', progress: 0 } }));
      setStatusLabel({
        text: `Tap 成立: ${actionLabel}（${durationMs}ms）`,
        tone: 'tap',
      });
      window.setTimeout(() => {
        setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'idle', progress: 0 } }));
      }, 320);
    } else if (phase === 'hold') {
      cancelAnimationFrame(holdTimersRef.current[keyId]);
      if (holdStartRef.current[keyId]) holdStartRef.current[keyId].fired = true;
      setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'hold', progress: 100 } }));
      setStatusLabel({
        text: `Hold 成立: ${actionLabel}（${durationMs}ms到達）`,
        tone: 'hold',
      });
    } else if (phase === 'release') {
      cancelAnimationFrame(holdTimersRef.current[keyId]);
      delete holdStartRef.current[keyId];
      setKeyStates((prev) => ({ ...prev, [keyId]: { phase: 'idle', progress: 0 } }));
    }
  }, [liveEvent]);

  useEffect(() => {
    const timers = holdTimersRef.current;
    return () => {
      Object.values(timers).forEach((id) => cancelAnimationFrame(id));
    };
  }, []);

  // 実機テンキーからの押下イベントのみで進捗・Tap/Hold テスト表示を更新
  // （マウス・タッチのクリックは編集対象キーの選択のみに使用）

  const statusStyle =
    statusLabel.tone === 'hold'
      ? {
          backgroundColor: 'var(--accent)',
          borderColor: 'var(--accent)',
          color: 'var(--accent-fg)',
        }
      : statusLabel.tone === 'tap'
        ? {
            backgroundColor: 'var(--tonal)',
            borderColor: 'var(--accent)',
            color: 'var(--tonal-fg)',
          }
        : {
            backgroundColor: 'var(--surface)',
            borderColor: 'var(--border)',
            color: 'var(--text)',
          };

  return (
    <div className="w-full max-w-[680px] mx-auto flex flex-col gap-3">
      {/* 現在アクティブなレイヤー表示 */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div
          className="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full text-xs font-semibold border transition-colors"
          style={
            isMomentaryLayer
              ? {
                  backgroundColor: 'var(--accent)',
                  borderColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }
              : {
                  backgroundColor: 'var(--tonal)',
                  borderColor: 'var(--border)',
                  color: 'var(--tonal-fg)',
                }
          }
          aria-live="polite"
        >
          <Layers className="w-3.5 h-3.5 shrink-0" />
          <span>
            {isMomentaryLayer ? 'MO一時切替中' : '稼働中'}: {activeLayerName.trim() || `Layer ${activeLayerIndex}`}
          </span>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <span
            className="px-3 py-1 rounded-full text-xs font-medium border transition-colors"
            style={statusStyle}
          >
            {paused ? '一時停止中' : statusLabel.text}
          </span>
          <button
            type="button"
            onClick={onOpenResetModal}
            className="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-xs font-medium border transition-opacity hover:opacity-85"
            style={{
              backgroundColor: 'var(--card)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
            title="キー配置を初期設定に戻す／未設定にする"
          >
            <RotateCcw className="w-3 h-3 shrink-0" />
            <span>配置を初期化</span>
          </button>
        </div>
      </div>

      {/* 常設1行ライブ受信インジケーター（スクロール不要で常に原因が見える） */}
      <div
        className="rounded-2xl px-3.5 py-2 text-xs border flex flex-wrap items-center justify-between gap-2"
        style={
          !hookActive
            ? {
                backgroundColor: 'var(--err-bg)',
                borderColor: 'var(--err-fg)',
                color: 'var(--err-fg)',
              }
            : lastDebugEvent &&
                lastDebugEvent.active &&
                lastDebugEvent.matchedKeyId &&
                !lastDebugEvent.rawFallback
              ? {
                  backgroundColor: 'var(--success-bg)',
                  borderColor: 'var(--border)',
                  color: 'var(--success-fg)',
                }
              : lastDebugEvent
                ? {
                    backgroundColor: 'var(--warn-bg)',
                    borderColor: 'var(--border)',
                    color: 'var(--warn-fg)',
                  }
                : {
                    backgroundColor: 'var(--sidebar)',
                    borderColor: 'var(--border)',
                    color: 'var(--muted)',
                  }
        }
        aria-live="polite"
      >
        <div className="flex flex-wrap items-center gap-x-2 gap-y-0.5 min-w-0">
          {!hookActive ? (
            <span className="font-semibold">入力監視フックが停止しています（アプリを再起動してください）</span>
          ) : !lastDebugEvent ? (
            <span>
              {paused
                ? '一時停止中：通常入力をそのままOSへ送信します'
                : deviceConnected
                  ? 'フック稼働中：テンキーを押すと自動で選択＆受信コードを表示します'
                  : 'フック稼働中：テンキーを接続してキーを押すと反応を表示します'}
            </span>
          ) : lastDebugEvent.active &&
            lastDebugEvent.matchedKeyId &&
            !lastDebugEvent.rawFallback ? (
            <span className="font-medium">
              受信OK: [{lastDebugEvent.matchedKeyId}]（L{activeLayerIndex}・scan{' '}
              {formatHex2(lastDebugEvent.scanCode)} / vk {formatHex2(lastDebugEvent.vkCode)}）
            </span>
          ) : !lastDebugEvent.hasDevice && lastDebugEvent.devicePath ? (
            <span className="font-medium">
              未登録のテンキーを検出（{lastDebugEvent.deviceName ?? '外付けキーボード'}）
              {lastDebugEvent.matchedKeyId ? ` / キー: ${lastDebugEvent.matchedKeyId}` : ''}
            </span>
          ) : lastDebugEvent.rawFallback && lastDebugEvent.fromTargetDevice ? (
            <span className="font-medium">
              {lastDebugEvent.hookMissed
                ? `[${lastDebugEvent.matchedKeyId ?? 'キー'}] を受信（L${activeLayerIndex}・入力遮断フックを再接続中）`
                : lastDebugEvent.paused
                  ? `一時停止中のため素通し: ${lastDebugEvent.matchedKeyId ?? 'キー'}`
                    : isLockedSharedKey(lastDebugEvent.matchedKeyId)
                    ? `[${lastDebugEvent.matchedKeyId}] を検出（共有キーのため通常入力固定・設定不可）`
                    : isNonExtendedEnterKey(lastDebugEvent.matchedKeyId)
                    ? `[${lastDebugEvent.matchedKeyId}] を検出（通常Enter設定がOFFのため素通し中）`
                    : isTopRowDigitScan(lastDebugEvent.scanCode)
                      ? `上段数字 [${lastDebugEvent.matchedKeyId ?? ''}] を検出（上段数字モードがOFFのため素通し中）`
                      : `対象外コード（${lastDebugEvent.matchedKeyId ?? '不明'}）を検出`}
              <span className="font-mono font-normal ml-2">
                scan {formatHex2(lastDebugEvent.scanCode)} / vk {formatHex2(lastDebugEvent.vkCode)}{' '}
                / E0: {lastDebugEvent.isE0 ? 'あり' : 'なし'}
              </span>
            </span>
          ) : (
            <span className="font-medium">
              {!lastDebugEvent.hasDevice
                ? '未登録のため無効'
                : lastDebugEvent.paused
                  ? '一時停止中'
                  : !lastDebugEvent.deviceConnected
                    ? '未接続判定（テンキーをもう一度押すと自動復帰します）'
                    : '対象外コード（上段数字モードや通常Enter設定をお試しください）'}
              <span className="font-mono font-normal ml-2">
                scan {formatHex2(lastDebugEvent.scanCode)} / vk {formatHex2(lastDebugEvent.vkCode)}{' '}
                / E0: {lastDebugEvent.isE0 ? 'あり' : 'なし'}
              </span>
            </span>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-1.5 shrink-0">
          {hookActive &&
            lastDebugEvent &&
            !lastDebugEvent.hasDevice &&
            lastDebugEvent.devicePath && (
              <button
                type="button"
                onClick={() =>
                  onQuickRegisterDevice(
                    lastDebugEvent.devicePath!,
                    lastDebugEvent.deviceName,
                  )
                }
                className="px-2.5 py-0.5 rounded-full text-xs font-semibold shrink-0"
                style={{
                  backgroundColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }}
              >
                このテンキーを登録
              </button>
            )}

          {hookActive &&
            lastDebugEvent &&
            lastDebugEvent.rawFallback &&
            lastDebugEvent.fromTargetDevice &&
            !lastDebugEvent.hookMissed &&
            !lastDebugEvent.paused &&
            isNonExtendedEnterKey(lastDebugEvent.matchedKeyId) && (
              <button
                type="button"
                onClick={onEnableSharedKeys}
                className="px-2.5 py-0.5 rounded-full text-xs font-semibold shrink-0"
                style={{
                  backgroundColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }}
              >
                通常Enterを対象に含める
              </button>
            )}

          {hookActive &&
            lastDebugEvent &&
            lastDebugEvent.rawFallback &&
            lastDebugEvent.fromTargetDevice &&
            !lastDebugEvent.hookMissed &&
            !lastDebugEvent.paused &&
            !isLockedSharedKey(lastDebugEvent.matchedKeyId) &&
            !isNonExtendedEnterKey(lastDebugEvent.matchedKeyId) &&
            isTopRowDigitScan(lastDebugEvent.scanCode) && (
              <button
                type="button"
                onClick={onEnableTopRowDigits}
                className="px-2.5 py-0.5 rounded-full text-xs font-semibold shrink-0"
                style={{
                  backgroundColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }}
              >
                上段数字を対象に含める
              </button>
            )}

          {hookActive &&
            (!deviceConnected ||
              (lastDebugEvent &&
                (!lastDebugEvent.active ||
                  !lastDebugEvent.matchedKeyId ||
                  lastDebugEvent.rawFallback))) && (
              <button
                type="button"
                onClick={onOpenDeviceModal}
                className="px-2.5 py-0.5 rounded-full text-xs font-semibold border shrink-0"
                style={{
                  backgroundColor: 'var(--card)',
                  borderColor: 'var(--border)',
                  color: 'var(--text)',
                }}
              >
                接続設定を開く
              </button>
            )}
        </div>
      </div>

      {/* 18キーグリッド（Tab / BS は通常入力固定・縦2行「Enter」・横2列「0」） */}
      <div className="grid grid-cols-4 gap-2 sm:gap-2.5">
        {NUMPAD_KEYS.map((meta) => {
          if (meta.sharedLocked) {
            return (
              <button
                key={meta.id}
                type="button"
                disabled
                aria-disabled="true"
                className={[
                  'p-2 sm:p-2.5 text-left flex flex-col justify-between w-full rounded-[14px] border border-dashed opacity-70 cursor-not-allowed',
                  meta.rowSpan === 2 ? 'row-span-2 h-full' : 'h-[72px] sm:h-[82px]',
                  meta.colSpan === 2 ? 'col-span-2' : '',
                ]
                  .filter(Boolean)
                  .join(' ')}
                style={{
                  backgroundColor: 'var(--sidebar)',
                  borderColor: 'var(--border)',
                  color: 'var(--muted)',
                }}
                title="PC本体キーボードと共有のキーのため Mod-Tap は設定できません（常に通常入力で動作します）"
              >
                <div className="flex items-center justify-between gap-1 w-full">
                  <span className="text-xs font-mono font-semibold">{meta.code}</span>
                  <Lock className="w-3 h-3 shrink-0" aria-hidden="true" />
                </div>

                <div className="text-xs font-medium truncate w-full">
                  通常入力固定
                </div>

                <div
                  className="inline-flex items-center w-fit max-w-full px-1.5 py-0.5 rounded-full text-xs truncate"
                  style={{
                    backgroundColor: 'var(--surface)',
                    color: 'var(--muted)',
                  }}
                >
                  共有キー（設定不可）
                </div>
              </button>
            );
          }

          const binding = keys[meta.id] ?? emptyKeyBinding();
          const st = keyStates[meta.id] ?? { phase: 'idle', progress: 0 };
          const selected = meta.id === selectedKeyId;
          const hasHold = hasHoldBinding(binding);
          const tapType = getActionType(binding.tapType);
          const tapSummary = formatTapSummary(binding);
          const holdSummary = formatHoldSummary(binding);

          const cls = [
            'keycap p-2 sm:p-2.5 text-left flex flex-col justify-between w-full',
            meta.rowSpan === 2 ? 'row-span-2 h-full' : 'h-[72px] sm:h-[82px]',
            meta.colSpan === 2 ? 'col-span-2' : '',
            selected ? 'is-selected' : '',
            st.phase === 'tap' ? 'is-tap-fire' : '',
            st.phase === 'hold' ? 'is-hold-fire' : '',
          ]
            .filter(Boolean)
            .join(' ');

          return (
            <button
              key={meta.id}
              type="button"
              className={cls}
              onClick={() => onSelectKey(meta.id)}
              title={`${meta.code}: Tap=${tapSummary} / Hold=${holdSummary} (${binding.tappingTermMs}ms)`}
            >
              <div className="flex items-center justify-between gap-1 w-full">
                <span
                  className="keycap-label text-xs font-mono font-semibold"
                  style={{ color: 'var(--muted)' }}
                >
                  {meta.code}
                </span>
                <div className="flex items-center gap-1 shrink-0">
                  {tapType === 'macro' && (
                    <ListOrdered
                      className="w-3 h-3"
                      style={{
                        color: st.phase === 'hold' ? 'var(--accent-fg)' : 'var(--muted)',
                      }}
                      aria-label="マクロ"
                    />
                  )}
                  {tapType === 'launchApp' && (
                    <AppWindow
                      className="w-3 h-3"
                      style={{
                        color: st.phase === 'hold' ? 'var(--accent-fg)' : 'var(--muted)',
                      }}
                      aria-label="アプリ起動"
                    />
                  )}
                  {selected ? (
                    <span
                      className="w-2 h-2 rounded-full shrink-0"
                      style={{
                        backgroundColor:
                          st.phase === 'hold' ? 'var(--accent-fg)' : 'var(--accent)',
                      }}
                      aria-label="選択中"
                    />
                  ) : null}
                </div>
              </div>

              <div className="keycap-tap text-xs font-semibold truncate w-full">
                {binding.tapLabel || tapSummary || '未設定'}
              </div>

              <div
                className="keycap-hold-badge inline-flex items-center w-fit max-w-full px-1.5 py-0.5 rounded-full text-xs truncate"
                style={{
                  backgroundColor: 'var(--surface)',
                  color: hasHold ? 'var(--text)' : 'var(--muted)',
                }}
              >
                {hasHold ? `Hold: ${holdSummary}` : 'Hold: なし'}
              </div>

              {st.phase === 'holding' && (
                <div
                  className="keycap-progress"
                  style={{ width: `${st.progress}%` }}
                />
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
}
