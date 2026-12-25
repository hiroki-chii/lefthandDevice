// Bluetoothテンキー選択・自動検出・接続確認モーダル

import {
  Activity,
  Bluetooth,
  Check,
  CheckCircle2,
  CircleAlert,
  RefreshCw,
  X,
} from 'lucide-react';
import { useEffect, useState } from 'react';
import { useEscapeClose } from '../hooks/useEscapeClose';
import type {
  ConnectionCheckResult,
  DeviceActivityEvent,
  InputDeviceInfo,
  KeyDebugEvent,
} from '../types/config';

type DeviceFilter = 'external' | 'bluetooth' | 'all';

interface DeviceModalProps {
  open: boolean;
  devices: InputDeviceInfo[];
  selectedPath: string | null;
  detecting: boolean;
  loading: boolean;
  checkResult: ConnectionCheckResult | null;
  checking: boolean;
  lastActivity: DeviceActivityEvent | null;
  lastDebugEvent: KeyDebugEvent | null;
  includeSharedKeys: boolean;
  includeTopRowDigits: boolean;
  onToggleIncludeSharedKeys: (enabled: boolean) => void;
  onToggleIncludeTopRowDigits: (enabled: boolean) => void;
  onClose: () => void;
  onRefresh: () => void;
  onRunCheck: () => void;
  onSelect: (device: InputDeviceInfo | null) => void;
  onStartDetect: () => void;
  onCancelDetect: () => void;
}

/** 経過時間を日本語の簡潔な文字列に整形する */
function formatElapsed(timestampMs: number | null, nowMs: number): string {
  if (!timestampMs) return '未受信';
  const sec = Math.max(0, Math.floor((nowMs - timestampMs) / 1000));
  if (sec < 5) return 'たった今';
  if (sec < 60) return `${sec}秒前`;
  const min = Math.floor(sec / 60);
  if (min < 60) return `${min}分前`;
  return `${Math.floor(min / 60)}時間前`;
}

export function DeviceModal({
  open,
  devices,
  selectedPath,
  detecting,
  loading,
  checkResult,
  checking,
  lastActivity,
  lastDebugEvent,
  includeSharedKeys,
  includeTopRowDigits,
  onToggleIncludeSharedKeys,
  onToggleIncludeTopRowDigits,
  onClose,
  onRefresh,
  onRunCheck,
  onSelect,
  onStartDetect,
  onCancelDetect,
}: DeviceModalProps) {
  const [filter, setFilter] = useState<DeviceFilter>('external');
  const [nowMs, setNowMs] = useState(() => Date.now());

  // Escape キーで閉じる
  useEscapeClose(open, onClose);

  // 相対時刻ラベルを1秒ごとに更新（モーダル表示中のみ）
  useEffect(() => {
    if (!open) return;
    setNowMs(Date.now());
    const id = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => window.clearInterval(id);
  }, [open]);

  if (!open) return null;

  const filteredDevices = devices.filter((dev) => {
    if (filter === 'bluetooth') return dev.connectionKind === 'bluetooth';
    if (filter === 'external') return dev.isExternal;
    return true;
  });

  const hiddenCount =
    filter === 'all' ? 0 : Math.max(0, devices.length - filteredDevices.length);

  const effectiveLastAt = lastActivity?.timestampMs ?? checkResult?.lastInputAtMs ?? null;
  const effectiveLastKey = lastActivity?.keyLabel ?? checkResult?.lastInputKey ?? null;

  const kindLabel = (dev: InputDeviceInfo) => {
    switch (dev.connectionKind) {
      case 'bluetooth':
        return 'Bluetooth';
      case 'usbExternal':
        return 'USB / 無線';
      case 'internal':
        return '内蔵';
      case 'virtual':
        return '仮想';
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/35">
      <div
        className="w-full max-w-[520px] max-h-[90vh] overflow-y-auto subtle-scroll rounded-3xl border p-5 space-y-4 shadow-xl"
        style={{
          backgroundColor: 'var(--bg)',
          borderColor: 'var(--border)',
          color: 'var(--text)',
        }}
        role="dialog"
        aria-modal="true"
        aria-label="テンキーの接続確認・デバイス選択"
      >
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <Bluetooth className="w-4 h-4" style={{ color: 'var(--accent)' }} />
            <h2 className="text-sm font-semibold">接続確認・対象テンキー設定</h2>
          </div>
          <button
            type="button"
            onClick={() => {
              if (detecting) onCancelDetect();
              onClose();
            }}
            className="w-8 h-8 rounded-full flex items-center justify-center border"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
            aria-label="閉じる"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* 接続確認（ヘルスチェック）パネル */}
        <div
          className="rounded-2xl p-4 border space-y-3"
          style={{
            backgroundColor: 'var(--sidebar)',
            borderColor: 'var(--border)',
          }}
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-1.5 text-xs font-semibold">
              <Activity className="w-3.5 h-3.5" style={{ color: 'var(--accent)' }} />
              <span>接続確認（ライブ診断）</span>
            </div>
            <button
              type="button"
              onClick={onRunCheck}
              disabled={checking}
              className="flex items-center gap-1 px-3 py-1 rounded-full text-xs font-medium border disabled:opacity-60"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--text)',
              }}
            >
              <RefreshCw className={`w-3 h-3 ${checking ? 'animate-spin' : ''}`} />
              <span>今すぐ接続確認</span>
            </button>
          </div>

          {checkResult && (
            <>
              <div
                className="rounded-xl px-3 py-2 text-xs font-medium"
                style={{
                  backgroundColor:
                    checkResult.hasRegisteredDevice &&
                    checkResult.osConnected &&
                    checkResult.hookActive
                      ? 'var(--success-bg)'
                      : 'var(--warn-bg)',
                  color:
                    checkResult.hasRegisteredDevice &&
                    checkResult.osConnected &&
                    checkResult.hookActive
                      ? 'var(--success-fg)'
                      : 'var(--warn-fg)',
                }}
              >
                {checkResult.summary}
              </div>

              <div className="grid grid-cols-2 gap-2 text-xs">
                <div
                  className="rounded-xl p-2.5 border flex items-center gap-2"
                  style={{
                    backgroundColor: 'var(--card)',
                    borderColor: 'var(--border)',
                  }}
                >
                  {checkResult.osConnected ? (
                    <CheckCircle2 className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--success-fg)' }} />
                  ) : (
                    <CircleAlert className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--warn-fg)' }} />
                  )}
                  <div className="min-w-0">
                    <div style={{ color: 'var(--muted)' }}>OS認識</div>
                    <div className="font-semibold truncate">
                      {checkResult.hasRegisteredDevice
                        ? checkResult.osConnected
                          ? '接続中'
                          : '未検出'
                        : '未登録'}
                    </div>
                  </div>
                </div>

                <div
                  className="rounded-xl p-2.5 border flex items-center gap-2"
                  style={{
                    backgroundColor: 'var(--card)',
                    borderColor: 'var(--border)',
                  }}
                >
                  {checkResult.hookActive ? (
                    <CheckCircle2 className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--success-fg)' }} />
                  ) : (
                    <CircleAlert className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--err-fg)' }} />
                  )}
                  <div className="min-w-0">
                    <div style={{ color: 'var(--muted)' }}>入力監視フック</div>
                    <div className="font-semibold truncate">
                      {checkResult.hookActive ? '稼働中' : '停止'}
                    </div>
                  </div>
                </div>

                <div
                  className="rounded-xl p-2.5 border"
                  style={{
                    backgroundColor: 'var(--card)',
                    borderColor: 'var(--border)',
                  }}
                >
                  <div style={{ color: 'var(--muted)' }}>稼働モード</div>
                  <div className="font-semibold truncate">
                    {checkResult.paused ? '一時停止（素通し）' : '通常入力を完全停止'}
                  </div>
                </div>

                <div
                  className="rounded-xl p-2.5 border"
                  style={{
                    backgroundColor: 'var(--card)',
                    borderColor: 'var(--border)',
                  }}
                >
                  <div style={{ color: 'var(--muted)' }}>最終キー疎通</div>
                  <div className="font-semibold truncate">
                    {effectiveLastAt
                      ? `${formatElapsed(effectiveLastAt, nowMs)}（${effectiveLastKey ?? 'OK'}）`
                      : 'キー押下待ち'}
                  </div>
                </div>
              </div>
            </>
          )}
          <div className="text-xs" style={{ color: 'var(--muted)' }}>
            この画面を開いたままテンキーを押すと「最終キー疎通」が即座に更新されます。
          </div>

          {lastDebugEvent && (
            <div
              className="rounded-xl px-3 py-2 border text-xs flex flex-wrap items-center justify-between gap-2"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
              }}
            >
              <span className="font-mono" style={{ color: 'var(--muted)' }}>
                直近受信: scan 0x
                {lastDebugEvent.scanCode.toString(16).toUpperCase().padStart(2, '0')} / vk 0x
                {lastDebugEvent.vkCode.toString(16).toUpperCase().padStart(2, '0')} / E0:{' '}
                {lastDebugEvent.isE0 ? 'あり' : 'なし'}
              </span>
              <span
                className="font-semibold"
                style={{
                  color:
                    lastDebugEvent.active && lastDebugEvent.matchedKeyId
                      ? 'var(--success-fg)'
                      : 'var(--warn-fg)',
                }}
              >
                {!lastDebugEvent.hasDevice
                  ? '未登録のため無効'
                  : lastDebugEvent.paused
                    ? '一時停止中'
                    : !lastDebugEvent.deviceConnected
                      ? '未接続判定のため無効'
                      : lastDebugEvent.hookMissed
                      ? 'Raw Input 経由で受信（フック再接続中）'
                      : lastDebugEvent.fromTargetDevice && lastDebugEvent.rawFallback
                        ? `素通し検出: ${lastDebugEvent.matchedKeyId ?? '対象外'}`
                        : lastDebugEvent.matchedKeyId
                          ? `判定: ${lastDebugEvent.matchedKeyId}`
                          : '対象外コード'}
              </span>
            </div>
          )}
        </div>

        {/* 自動検出パネル */}
        <div
          className="rounded-2xl p-4 border space-y-2.5"
          style={{
            backgroundColor: detecting ? 'var(--tonal)' : 'var(--sidebar)',
            borderColor: detecting ? 'var(--accent)' : 'var(--border)',
          }}
        >
          <div className="text-xs font-semibold">かんたん自動登録（おすすめ）</div>
          <p className="text-xs leading-relaxed" style={{ color: 'var(--muted)' }}>
            {detecting
              ? '登録したい外付けテンキーのキーを1回押してください（PC本体キーボードは反応しません）...'
              : 'ボタンを押したあとにテンキーを1回押すと自動識別します。PC本体内蔵キーボードは自動で除外されます。'}
          </p>
          <div className="flex items-center gap-2">
            {detecting ? (
              <button
                type="button"
                onClick={onCancelDetect}
                className="px-4 py-2 rounded-full text-xs font-semibold border"
                style={{
                  backgroundColor: 'var(--card)',
                  borderColor: 'var(--border)',
                  color: 'var(--text)',
                }}
              >
                待機をキャンセル
              </button>
            ) : (
              <button
                type="button"
                onClick={onStartDetect}
                className="px-4 py-2 rounded-full text-xs font-semibold"
                style={{
                  backgroundColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }}
              >
                テンキーを押して自動検出
              </button>
            )}
          </div>
        </div>

        {/* 検出デバイス一覧（フィルタ付き） */}
        <div className="space-y-2">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div
              className="flex items-center p-0.5 rounded-full border"
              style={{
                backgroundColor: 'var(--surface)',
                borderColor: 'var(--border)',
              }}
              role="tablist"
              aria-label="デバイス絞り込み"
            >
              {(
                [
                  { id: 'external', label: '外付けのみ' },
                  { id: 'bluetooth', label: 'Bluetoothのみ' },
                  { id: 'all', label: 'すべて表示' },
                ] as const
              ).map((tab) => {
                const active = filter === tab.id;
                return (
                  <button
                    key={tab.id}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    onClick={() => setFilter(tab.id)}
                    className="px-2.5 py-1 rounded-full text-xs font-medium transition-colors"
                    style={{
                      backgroundColor: active ? 'var(--card)' : 'transparent',
                      color: active ? 'var(--text)' : 'var(--muted)',
                    }}
                  >
                    {tab.label}
                  </button>
                );
              })}
            </div>

            <button
              type="button"
              onClick={onRefresh}
              className="flex items-center gap-1 px-2.5 py-1 rounded-full text-xs border"
              style={{
                backgroundColor: 'var(--card)',
                borderColor: 'var(--border)',
                color: 'var(--text)',
              }}
            >
              <RefreshCw className={`w-3 h-3 ${loading ? 'animate-spin' : ''}`} />
              <span>再スキャン</span>
            </button>
          </div>

          {hiddenCount > 0 && (
            <div className="text-xs px-1" style={{ color: 'var(--muted)' }}>
              PC本体内蔵・仮想などの対象外 {hiddenCount} 件を非表示中（一部ノートPCの内蔵USBキーボードが表示される場合は「Bluetoothのみ」をご利用ください）。
            </div>
          )}

          <div className="max-h-[200px] overflow-y-auto subtle-scroll space-y-1.5">
            {filteredDevices.length === 0 ? (
              <div
                className="rounded-2xl p-4 text-xs text-center border"
                style={{
                  backgroundColor: 'var(--sidebar)',
                  borderColor: 'var(--border)',
                  color: 'var(--muted)',
                }}
              >
                該当するキーボードが見つかりませんでした。電源を入れて再スキャンしてください。
              </div>
            ) : (
              filteredDevices.map((dev) => {
                const selected =
                  selectedPath !== null &&
                  selectedPath.toLowerCase() === dev.devicePath.toLowerCase();
                return (
                  <button
                    key={dev.devicePath}
                    type="button"
                    onClick={() => onSelect(dev)}
                    className="w-full text-left px-3.5 py-2.5 rounded-2xl border flex items-center justify-between gap-2 transition-colors"
                    style={{
                      backgroundColor: selected ? 'var(--tonal)' : 'var(--card)',
                      borderColor: selected ? 'var(--accent)' : 'var(--border)',
                      color: selected ? 'var(--tonal-fg)' : 'var(--text)',
                    }}
                  >
                    <div className="min-w-0">
                      <div className="text-xs font-semibold truncate">{dev.displayName}</div>
                      <div
                        className="text-xs flex items-center gap-2 mt-0.5"
                        style={{ color: 'var(--muted)' }}
                      >
                        <span>{kindLabel(dev)}</span>
                        {dev.vidPid && <span className="font-mono">{dev.vidPid}</span>}
                      </div>
                    </div>
                    {selected && <Check className="w-4 h-4 shrink-0" />}
                  </button>
                );
              })
            )}
          </div>
        </div>

        {/* 通常Enter・上段数字オプション */}
        <div className="space-y-2">
          <div
            className="rounded-2xl px-3.5 py-2.5 border text-xs leading-relaxed"
            style={{
              backgroundColor: 'var(--tonal)',
              borderColor: 'var(--border)',
              color: 'var(--tonal-fg)',
            }}
          >
            エレコム TK-TBP020 等の Bluetooth 3.0 テンキーをお使いの場合、NumLock が OFF の状態でも認識されます。
            レイヤー循環切替はテンキー固有の <strong>/</strong> キーに割り当てているため、PC 本体キーボードに影響せず元の入力も完全に停止されます。
            <strong>Tab / BS</strong> は PC 本体キーボードと共有のため通常入力固定（Mod-Tap 設定不可）です。
          </div>

          <label
            className="flex items-start gap-2.5 rounded-2xl px-3.5 py-2.5 border text-xs cursor-pointer"
            style={{
              backgroundColor: 'var(--sidebar)',
              borderColor: 'var(--border)',
              color: 'var(--text)',
            }}
          >
            <input
              type="checkbox"
              checked={includeTopRowDigits}
              onChange={(e) => onToggleIncludeTopRowDigits(e.target.checked)}
              className="mt-0.5 accent-[var(--accent)]"
            />
            <span className="leading-relaxed">
              <strong>上段数字（0〜9）もテンキーとして扱う</strong>
              <span className="block" style={{ color: 'var(--muted)' }}>
                薄型・Mac両用テンキーが通常の数字コードを送る場合にONにしてください
              </span>
            </span>
          </label>

          <label
            className="flex items-start gap-2.5 rounded-2xl px-3.5 py-2.5 border text-xs cursor-pointer"
            style={{
              backgroundColor: 'var(--sidebar)',
              borderColor: 'var(--border)',
              color: 'var(--text)',
            }}
          >
            <input
              type="checkbox"
              checked={includeSharedKeys}
              onChange={(e) => onToggleIncludeSharedKeys(e.target.checked)}
              className="mt-0.5 accent-[var(--accent)]"
            />
            <span className="leading-relaxed">
              <strong>通常 Enter キーも対象に含める</strong>
              <span className="block" style={{ color: 'var(--muted)' }}>
                一部テンキーで Enter が PC 本体と同じコードを送る場合のみ ON にしてください（Tab / BS は常に通常入力固定）
              </span>
            </span>
          </label>
        </div>

        <div
          className="flex items-center justify-between pt-2 border-t"
          style={{ borderColor: 'var(--border)' }}
        >
          <button
            type="button"
            onClick={() => onSelect(null)}
            className="text-xs px-3 py-1.5 rounded-full border"
            style={{
              backgroundColor: 'var(--card)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            登録を解除
          </button>
          <button
            type="button"
            onClick={onClose}
            className="text-xs font-semibold px-4 py-1.5 rounded-full"
            style={{
              backgroundColor: 'var(--surface)',
              color: 'var(--text)',
            }}
          >
            閉じる
          </button>
        </div>
      </div>
    </div>
  );
}
