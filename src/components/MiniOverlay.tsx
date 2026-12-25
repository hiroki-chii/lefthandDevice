// 右下常駐ミニレイヤー表示オーバーレイ（コンパクト / キーマップ展開の2モード対応）

import {
  ChevronDown,
  ChevronUp,
  ExternalLink,
  OctagonX,
  Play,
  X,
} from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { useTheme } from '../hooks/useTheme';
import { toFriendlyError } from '../lib/friendlyError';
import {
  getConfig,
  getEngineStatus,
  onConfigUpdated,
  onDeviceActivity,
  onDeviceConnectionChanged,
  onEngineStatusChanged,
  onKeyState,
  onLayerChanged,
  onProfileAutoSwitched,
  openMainWindow,
  setActiveLayer,
  setMiniOverlayExpanded,
  setMiniOverlayVisible,
  setPaused,
} from '../lib/tauriApi';
import {
  emptyKeyBinding,
  formatHoldSummary,
  formatTapSummary,
  hasHoldBinding,
  INITIAL_ENGINE_STATUS,
  NUMPAD_KEYS,
  type AppConfig,
  type EngineStatus,
  type KeyStateEvent,
} from '../types/config';

const AUTO_COLLAPSE_MS = 2000;

interface LiveSummary {
  text: string;
  tone: 'idle' | 'tap' | 'hold';
}

export function MiniOverlay() {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [status, setStatus] = useState<EngineStatus>(INITIAL_ENGINE_STATUS);
  const [activeLayer, setActiveLayerState] = useState(0);
  const [baseLayer, setBaseLayer] = useState(0);
  const [liveSummary, setLiveSummary] = useState<LiveSummary>({
    text: '待機中',
    tone: 'idle',
  });
  const [keyPhases, setKeyPhases] = useState<Record<string, 'idle' | 'holding' | 'tap' | 'hold'>>({});
  const [inlineError, setInlineError] = useState<string | null>(null);
  const [isHovered, setIsHovered] = useState(false);
  const [togglingPause, setTogglingPause] = useState(false);

  const rootRef = useRef<HTMLDivElement | null>(null);
  const autoCloseTimerRef = useRef<number | null>(null);
  const expandedRef = useRef(false);
  const tapResetTimersRef = useRef<Record<string, number>>({});
  const summaryResetTimerRef = useRef<number | null>(null);

  const expanded = Boolean(config?.miniOverlayExpanded);

  const clearAutoCloseTimer = useCallback(() => {
    if (autoCloseTimerRef.current !== null) {
      window.clearTimeout(autoCloseTimerRef.current);
      autoCloseTimerRef.current = null;
    }
  }, []);

  const scheduleAutoClose = useCallback(() => {
    if (autoCloseTimerRef.current !== null) {
      window.clearTimeout(autoCloseTimerRef.current);
      autoCloseTimerRef.current = null;
    }
    if (!expandedRef.current) {
      return;
    }
    autoCloseTimerRef.current = window.setTimeout(() => {
      autoCloseTimerRef.current = null;
      if (!expandedRef.current) return;
      void setMiniOverlayExpanded(false)
        .then((next) => {
          setConfig(next);
          setInlineError(null);
        })
        .catch((err) => {
          setInlineError(toFriendlyError(err, 'ミニ画面へ戻れませんでした。'));
        });
    }, AUTO_COLLAPSE_MS);
  }, []);

  // ライト / ダーク / システムのテーマ連動
  useTheme(config?.theme ?? 'light');

  useEffect(() => {
    let mounted = true;
    const unlisteners: Array<() => void> = [];

    const handleKeyEvent = (ev: KeyStateEvent) => {
      setActiveLayerState(ev.activeLayer);
      setBaseLayer(ev.baseLayer);

      const { keyId, phase, actionLabel } = ev;
      if (tapResetTimersRef.current[keyId]) {
        window.clearTimeout(tapResetTimersRef.current[keyId]);
        delete tapResetTimersRef.current[keyId];
      }

      if (phase === 'holding') {
        setKeyPhases((prev) => ({ ...prev, [keyId]: 'holding' }));
      } else if (phase === 'tap') {
        setKeyPhases((prev) => ({ ...prev, [keyId]: 'tap' }));
        setLiveSummary({ text: `Tap: ${actionLabel}`, tone: 'tap' });
        tapResetTimersRef.current[keyId] = window.setTimeout(() => {
          setKeyPhases((prev) => ({ ...prev, [keyId]: 'idle' }));
        }, 280);
        if (summaryResetTimerRef.current) {
          window.clearTimeout(summaryResetTimerRef.current);
        }
        summaryResetTimerRef.current = window.setTimeout(() => {
          setLiveSummary({ text: '待機中', tone: 'idle' });
        }, 1600);
      } else if (phase === 'hold') {
        setKeyPhases((prev) => ({ ...prev, [keyId]: 'hold' }));
        setLiveSummary({ text: `Hold: ${actionLabel}`, tone: 'hold' });
        if (summaryResetTimerRef.current) {
          window.clearTimeout(summaryResetTimerRef.current);
        }
      } else if (phase === 'release') {
        setKeyPhases((prev) => ({ ...prev, [keyId]: 'idle' }));
        if (summaryResetTimerRef.current) {
          window.clearTimeout(summaryResetTimerRef.current);
        }
        summaryResetTimerRef.current = window.setTimeout(() => {
          setLiveSummary({ text: '待機中', tone: 'idle' });
        }, 1200);
      }
    };

    (async () => {
      const listeners = await Promise.all([
        onConfigUpdated((nextCfg) => {
          setConfig(nextCfg);
        }),
        onLayerChanged((ev) => {
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
        }),
        onKeyState(handleKeyEvent),
        onEngineStatusChanged((st) => {
          setStatus(st);
          setActiveLayerState(st.activeLayer);
          setBaseLayer(st.baseLayer);
        }),
        onDeviceConnectionChanged((connected) => {
          setStatus((prev) => ({ ...prev, deviceConnected: connected }));
        }),
        onProfileAutoSwitched((ev) => {
          setConfig((prev) =>
            prev ? { ...prev, activeProfileId: ev.profileId } : prev,
          );
        }),
        onDeviceActivity((ev) => {
          setStatus((prev) => ({ ...prev, deviceConnected: true }));
          setActiveLayerState(ev.activeLayer);
          setBaseLayer(ev.baseLayer);
        }),
      ]);

      if (!mounted) {
        listeners.forEach((fn) => fn());
        return;
      }
      unlisteners.push(...listeners);

      try {
        const [loadedCfg, loadedStatus] = await Promise.all([
          getConfig(),
          getEngineStatus(),
        ]);
        if (!mounted) return;
        setConfig(loadedCfg);
        setStatus(loadedStatus);
        setActiveLayerState(loadedStatus.activeLayer);
        setBaseLayer(loadedStatus.baseLayer);
        setInlineError(null);
      } catch (err) {
        if (mounted) {
          setInlineError(toFriendlyError(err, '状態を読み込めませんでした。'));
        }
      }
    })();

    return () => {
      mounted = false;
      unlisteners.forEach((fn) => fn());
      Object.values(tapResetTimersRef.current).forEach((id) => window.clearTimeout(id));
      if (summaryResetTimerRef.current) {
        window.clearTimeout(summaryResetTimerRef.current);
      }
    };
  }, []);

  // expanded の変化に合わせて2秒自動閉じを制御
  useEffect(() => {
    expandedRef.current = expanded;
    if (!expanded) {
      clearAutoCloseTimer();
      return undefined;
    }
    const rafId = window.requestAnimationFrame(() => {
      const hoveredNow = Boolean(rootRef.current?.matches(':hover'));
      if (hoveredNow) {
        setIsHovered(true);
        clearAutoCloseTimer();
      } else {
        setIsHovered(false);
        scheduleAutoClose();
      }
    });
    return () => {
      window.cancelAnimationFrame(rafId);
    };
  }, [expanded, clearAutoCloseTimer, scheduleAutoClose]);

  // ウィンドウ外へカーソルが出た際の mouseleave 取りこぼしを防止
  useEffect(() => {
    const handleDocLeave = () => {
      setIsHovered(false);
      if (expandedRef.current) {
        scheduleAutoClose();
      }
    };
    document.addEventListener('mouseleave', handleDocLeave);
    return () => {
      document.removeEventListener('mouseleave', handleDocLeave);
      if (autoCloseTimerRef.current !== null) {
        window.clearTimeout(autoCloseTimerRef.current);
        autoCloseTimerRef.current = null;
      }
    };
  }, [scheduleAutoClose]);

  const activeProfile =
    config?.profiles.find((p) => p.id === config.activeProfileId) ?? config?.profiles[0];
  const currentLayer = activeProfile?.layers[activeLayer] ?? activeProfile?.layers[0];
  const isMomentary = activeLayer !== baseLayer;
  const hasDevice = Boolean(config?.selectedDevicePath);

  const handleToggleExpanded = async () => {
    try {
      const next = await setMiniOverlayExpanded(!expanded);
      setConfig(next);
      setInlineError(null);
    } catch (err) {
      setInlineError(toFriendlyError(err, '表示サイズを切り替えられませんでした。'));
    }
  };

  const handleOpenMain = async () => {
    try {
      await openMainWindow();
      setInlineError(null);
    } catch (err) {
      setInlineError(toFriendlyError(err, '設定画面を開けませんでした。'));
    }
  };

  const handleHide = async () => {
    try {
      await setMiniOverlayVisible(false);
    } catch (err) {
      setInlineError(toFriendlyError(err, 'ミニ画面を閉じられませんでした。'));
    }
  };

  const handleTogglePause = async () => {
    if (togglingPause) return;
    const nextPaused = !status.paused;
    setTogglingPause(true);
    try {
      const nextStatus = await setPaused(nextPaused);
      setStatus(nextStatus);
      setActiveLayerState(nextStatus.activeLayer);
      setBaseLayer(nextStatus.baseLayer);
      setInlineError(null);
      if (summaryResetTimerRef.current) {
        window.clearTimeout(summaryResetTimerRef.current);
        summaryResetTimerRef.current = null;
      }
      if (nextPaused) {
        Object.values(tapResetTimersRef.current).forEach((id) => window.clearTimeout(id));
        tapResetTimersRef.current = {};
        setKeyPhases({});
        setLiveSummary({ text: '強制停止中', tone: 'idle' });
      } else {
        setLiveSummary({ text: '再開しました', tone: 'tap' });
        summaryResetTimerRef.current = window.setTimeout(() => {
          setLiveSummary({ text: '待機中', tone: 'idle' });
        }, 1600);
      }
    } catch (err) {
      setInlineError(
        toFriendlyError(
          err,
          nextPaused ? '強制停止を実行できませんでした。' : '再開できませんでした。',
        ),
      );
    } finally {
      setTogglingPause(false);
    }
  };

  const handleSelectLayer = async (layerIdx: number) => {
    setBaseLayer(layerIdx);
    try {
      const next = await setActiveLayer(layerIdx);
      setActiveLayerState(next);
      setInlineError(null);
    } catch (err) {
      setInlineError(toFriendlyError(err, 'レイヤーを切り替えられませんでした。'));
    }
  };

  // レイヤー表示名（未設定時は「Layer X」へフォールバック）
  const layerLabel = currentLayer?.name?.trim() || `Layer ${activeLayer}`;

  // 稼働状態ドットの色
  const statusDotColor = status.paused
    ? 'var(--warn-fg)'
    : !hasDevice || !status.deviceConnected
      ? 'var(--muted)'
      : 'var(--success-fg)';

  const badgeStyle = status.paused
    ? {
        backgroundColor: 'var(--warn-bg)',
        color: 'var(--warn-fg)',
        borderColor: 'var(--warn-fg)',
      }
    : isMomentary
      ? {
          backgroundColor: 'var(--accent)',
          color: 'var(--accent-fg)',
          borderColor: 'var(--accent)',
        }
      : {
          backgroundColor: 'var(--tonal)',
          color: 'var(--tonal-fg)',
          borderColor: 'var(--border)',
        };

  return (
    <div
      ref={rootRef}
      onMouseEnter={() => {
        setIsHovered(true);
        clearAutoCloseTimer();
      }}
      onMouseMove={() => {
        setIsHovered(true);
        if (autoCloseTimerRef.current !== null) {
          clearAutoCloseTimer();
        }
      }}
      onMouseLeave={() => {
        setIsHovered(false);
        if (expandedRef.current) {
          scheduleAutoClose();
        }
      }}
      className="relative h-full w-full flex flex-col overflow-hidden rounded-2xl border select-none transition-colors duration-150"
      style={{
        backgroundColor: isHovered ? 'var(--mini-bg-hover)' : 'var(--mini-bg)',
        borderColor: 'var(--mini-border)',
        color: 'var(--text)',
      }}
    >
      {/* 上段バー：稼働状態・プロファイル名・操作ボタン */}
      <div
        className="flex items-center justify-between gap-1 px-2 py-1 border-b shrink-0"
        style={{
          backgroundColor: 'var(--mini-header)',
          borderColor: 'var(--mini-border)',
        }}
      >
        <div className="flex items-center gap-1 min-w-0">
          <span
            className="w-2 h-2 rounded-full shrink-0"
            style={{ backgroundColor: statusDotColor }}
            title={
              status.paused
                ? '一時停止中'
                : !hasDevice
                  ? 'テンキー未登録'
                  : status.deviceConnected
                    ? '接続中'
                    : '切断'
            }
          />
          <span className="text-[11px] font-semibold truncate">
            {activeProfile?.name ?? 'LeftHand Numpad'}
          </span>
        </div>

        <div className="flex items-center gap-0.5 shrink-0">
          <button
            type="button"
            onClick={() => void handleToggleExpanded()}
            className="w-[18px] h-[18px] rounded-md flex items-center justify-center transition-colors hover:opacity-80"
            style={{ color: 'var(--muted)' }}
            title={expanded ? 'ミニ画面に戻す' : '中サイズ画面（キーマップ）を開く'}
            aria-label={expanded ? 'ミニ画面に戻す' : '中サイズ画面（キーマップ）を開く'}
          >
            {expanded ? (
              <ChevronUp className="w-3 h-3" />
            ) : (
              <ChevronDown className="w-3 h-3" />
            )}
          </button>
          <button
            type="button"
            onClick={() => void handleOpenMain()}
            className="w-[18px] h-[18px] rounded-md flex items-center justify-center transition-colors hover:opacity-80"
            style={{ color: 'var(--muted)' }}
            title="設定画面を開く"
            aria-label="設定画面を開く"
          >
            <ExternalLink className="w-2.5 h-2.5" />
          </button>
          <button
            type="button"
            onClick={() => void handleHide()}
            className="w-[18px] h-[18px] rounded-md flex items-center justify-center transition-colors hover:opacity-80"
            style={{ color: 'var(--muted)' }}
            title="ミニ画面を非表示"
            aria-label="ミニ画面を非表示"
          >
            <X className="w-3 h-3" />
          </button>
        </div>
      </div>

      {/* 中央：現在レイヤー表示 ＋ 強制停止／再開ボタン */}
      <div className="px-2 pt-1.5 pb-1 flex items-center justify-between gap-1.5 shrink-0">
        <div className="flex items-center gap-1.5 min-w-0">
          <span
            className="px-1.5 py-0.5 rounded-lg border text-sm font-bold leading-tight font-mono shrink-0"
            style={badgeStyle}
          >
            L{activeLayer}
          </span>
          <div className="min-w-0">
            <div className="text-xs font-semibold truncate">{layerLabel}</div>
            <div className="flex items-center gap-1 mt-0.5">
              {isMomentary && (
                <span
                  className="px-1.5 py-0 rounded-full text-[10px] font-semibold"
                  style={{
                    backgroundColor: 'var(--accent)',
                    color: 'var(--accent-fg)',
                  }}
                >
                  MO一時
                </span>
              )}
              {status.paused && (
                <span
                  className="px-1.5 py-0 rounded-full text-[10px] font-semibold"
                  style={{
                    backgroundColor: 'var(--warn-bg)',
                    color: 'var(--warn-fg)',
                  }}
                >
                  一時停止
                </span>
              )}
              {!status.paused && (!hasDevice || !status.deviceConnected) && (
                <span
                  className="px-1.5 py-0 rounded-full text-[10px] font-medium"
                  style={{
                    backgroundColor: 'var(--surface)',
                    color: 'var(--muted)',
                  }}
                >
                  {hasDevice ? '切断' : '未登録'}
                </span>
              )}
              {!status.paused && hasDevice && status.deviceConnected && !isMomentary && (
                <span className="text-[10px]" style={{ color: 'var(--muted)' }}>
                  稼働中
                </span>
              )}
            </div>
          </div>
        </div>

        <button
          type="button"
          disabled={togglingPause}
          onClick={() => void handleTogglePause()}
          className="inline-flex items-center gap-1 px-2 py-1 rounded-full text-[10px] font-semibold border shrink-0 whitespace-nowrap transition-opacity hover:opacity-85 disabled:opacity-50"
          style={
            status.paused
              ? {
                  backgroundColor: 'var(--accent)',
                  borderColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }
              : {
                  backgroundColor: 'var(--err-bg)',
                  borderColor: 'var(--err-fg)',
                  color: 'var(--err-fg)',
                }
          }
          title={
            status.paused
              ? 'Mod-Tap を再開します'
              : '実行中のマクロを中断し、修飾キーを解放して一時停止します'
          }
          aria-label={status.paused ? '再開' : '強制停止（マクロ中断・一時停止）'}
        >
          {status.paused ? (
            <>
              <Play className="w-3 h-3 shrink-0" />
              <span>再開</span>
            </>
          ) : (
            <>
              <OctagonX className="w-3 h-3 shrink-0" />
              <span>強制停止</span>
            </>
          )}
        </button>
      </div>

      {/* 下段：L0/L1/L2 クイック切替ピル ＋ 直近ライブ操作 */}
      <div className="px-2 pb-1.5 flex items-center justify-between gap-1.5 shrink-0">
        <div
          className="flex items-center p-0.5 rounded-full border shrink-0"
          style={{
            backgroundColor: 'var(--mini-surface)',
            borderColor: 'var(--mini-border)',
          }}
          role="tablist"
          aria-label="レイヤークイック切替"
        >
          {[0, 1, 2].map((idx) => {
            const active = idx === activeLayer;
            return (
              <button
                key={idx}
                type="button"
                role="tab"
                aria-selected={active}
                onClick={() => void handleSelectLayer(idx)}
                className="px-1.5 py-0.5 rounded-full text-[10px] font-semibold font-mono transition-colors"
                style={{
                  backgroundColor: active ? 'var(--accent)' : 'transparent',
                  color: active ? 'var(--accent-fg)' : 'var(--muted)',
                }}
              >
                L{idx}
              </button>
            );
          })}
        </div>

        <span
          className="text-[10px] font-medium truncate text-right"
          style={{
            color:
              liveSummary.tone === 'hold'
                ? 'var(--text)'
                : liveSummary.tone === 'tap'
                  ? 'var(--tonal-fg)'
                  : 'var(--muted)',
          }}
          title={inlineError ?? liveSummary.text}
        >
          {inlineError ?? liveSummary.text}
        </span>
      </div>

      {/* 展開時：現在レイヤーの18キーミニ一覧 */}
      {expanded && (
        <div
          className="flex-1 min-h-0 px-2 pt-1.5 pb-2 border-t overflow-hidden"
          style={{
            backgroundColor: 'var(--mini-grid-bg)',
            borderColor: 'var(--mini-border)',
          }}
        >
          <div className="h-full grid grid-cols-4 grid-rows-5 gap-1">
            {NUMPAD_KEYS.map((meta) => {
              if (meta.sharedLocked) {
                return (
                  <div
                    key={meta.id}
                    className={[
                      'rounded-md border border-dashed px-1 py-0.5 flex flex-col justify-between overflow-hidden opacity-75',
                      meta.rowSpan === 2 ? 'row-span-2 h-full' : '',
                      meta.colSpan === 2 ? 'col-span-2' : '',
                    ]
                      .filter(Boolean)
                      .join(' ')}
                    style={{
                      backgroundColor: 'var(--mini-surface)',
                      borderColor: 'var(--mini-border)',
                      color: 'var(--muted)',
                    }}
                    title={`${meta.code}: 共有キー（通常入力固定・設定不可）`}
                  >
                    <div className="flex items-center justify-between gap-0.5">
                      <span className="text-[9px] font-mono font-semibold leading-none">
                        {meta.code}
                      </span>
                    </div>
                    <div className="text-[9px] font-medium truncate leading-tight">
                      通常固定
                    </div>
                  </div>
                );
              }

              const binding = currentLayer?.keys[meta.id] ?? emptyKeyBinding();
              const phase = keyPhases[meta.id] ?? 'idle';
              const hasHold = hasHoldBinding(binding);
              const tapSummary = formatTapSummary(binding);
              const holdSummary = formatHoldSummary(binding);

              const keyStyle =
                phase === 'hold'
                  ? {
                      backgroundColor: 'var(--accent)',
                      borderColor: 'var(--accent)',
                      color: 'var(--accent-fg)',
                    }
                  : phase === 'tap' || phase === 'holding'
                    ? {
                        backgroundColor: 'var(--tonal)',
                        borderColor: 'var(--accent)',
                        color: 'var(--tonal-fg)',
                      }
                    : {
                        backgroundColor: 'var(--mini-key)',
                        borderColor: 'var(--mini-border)',
                        color: 'var(--text)',
                      };

              return (
                <div
                  key={meta.id}
                  className={[
                    'rounded-md border px-1 py-0.5 flex flex-col justify-between overflow-hidden transition-colors',
                    meta.rowSpan === 2 ? 'row-span-2 h-full' : '',
                    meta.colSpan === 2 ? 'col-span-2' : '',
                  ]
                    .filter(Boolean)
                    .join(' ')}
                  style={keyStyle}
                  title={`${meta.code}: Tap=${tapSummary} / Hold=${holdSummary}`}
                >
                  <div className="flex items-center justify-between gap-0.5">
                    <span
                      className="text-[9px] font-mono font-semibold leading-none"
                      style={{
                        color: phase === 'hold' ? 'var(--accent-fg)' : 'var(--muted)',
                      }}
                    >
                      {meta.code}
                    </span>
                    {hasHold && (
                      <span
                        className="w-1.5 h-1.5 rounded-full shrink-0"
                        style={{
                          backgroundColor:
                            phase === 'hold' ? 'var(--accent-fg)' : 'var(--accent)',
                        }}
                      />
                    )}
                  </div>
                  <div className="text-[9px] font-semibold truncate leading-tight">
                    {binding.tapLabel || tapSummary || '-'}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}
