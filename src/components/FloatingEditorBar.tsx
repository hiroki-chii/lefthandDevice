// 下部フローティング設定バー（案A-2・角丸28px、発光ゼロ）
// Tap / Hold それぞれで「キー / マクロ / アプリ起動」を切り替え可能

import { AppWindow, Check, ChevronDown, ListOrdered } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import {
  extractAppDisplayName,
  getActionType,
  HOLD_PRESETS,
  NUMPAD_KEYS,
  TAP_PRESETS,
  type ActionType,
  type KeyBinding,
} from '../types/config';

interface FloatingEditorBarProps {
  selectedKeyId: string;
  activeLayerIndex: number;
  binding: KeyBinding;
  saving: boolean;
  onChange: (next: KeyBinding) => void;
  onOpenDetail: (slot: 'tap' | 'hold', mode: 'macro' | 'launchApp') => void;
}

const ACTION_TYPE_OPTIONS: Array<{ id: ActionType; label: string }> = [
  { id: 'shortcut', label: 'キー' },
  { id: 'macro', label: 'マクロ' },
  { id: 'launchApp', label: 'アプリ' },
];

export function FloatingEditorBar({
  selectedKeyId,
  activeLayerIndex,
  binding,
  saving,
  onChange,
  onOpenDetail,
}: FloatingEditorBarProps) {
  const meta = NUMPAD_KEYS.find((k) => k.id === selectedKeyId);
  const tapType = getActionType(binding.tapType);
  const holdType = getActionType(binding.holdType);
  const isPresetHold = HOLD_PRESETS.some((p) => p.value === binding.holdAction);

  const [tapMenuOpen, setTapMenuOpen] = useState(false);
  const [tapFilterMode, setTapFilterMode] = useState(false);
  const tapComboRef = useRef<HTMLDivElement | null>(null);

  // 選択キー・レイヤー切替時は候補メニューを閉じる
  useEffect(() => {
    setTapMenuOpen(false);
    setTapFilterMode(false);
  }, [selectedKeyId, activeLayerIndex]);

  // 外側クリック・Escape キーで候補メニューを閉じる
  useEffect(() => {
    if (!tapMenuOpen) return undefined;
    const handlePointerDown = (e: MouseEvent) => {
      if (tapComboRef.current && !tapComboRef.current.contains(e.target as Node)) {
        setTapMenuOpen(false);
        setTapFilterMode(false);
      }
    };
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setTapMenuOpen(false);
        setTapFilterMode(false);
      }
    };
    document.addEventListener('mousedown', handlePointerDown);
    window.addEventListener('keydown', handleKeyDown);
    return () => {
      document.removeEventListener('mousedown', handlePointerDown);
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [tapMenuOpen]);

  // ボタン／フォーカス時は常に全候補を表示し、文字入力中のみ絞り込む
  const visibleTapPresets = useMemo(() => {
    if (!tapFilterMode) return TAP_PRESETS;
    const q = binding.tapAction.trim().toLowerCase();
    if (!q) return TAP_PRESETS;
    return TAP_PRESETS.filter((preset) => preset.toLowerCase().includes(q));
  }, [tapFilterMode, binding.tapAction]);

  const handleSwitchType = (slot: 'tap' | 'hold', nextType: ActionType) => {
    if (nextType !== 'shortcut') {
      setTapMenuOpen(false);
      setTapFilterMode(false);
    }
    if (slot === 'tap') {
      onChange({ ...binding, tapType: nextType });
      if (nextType === 'macro' && (binding.tapMacro?.length ?? 0) === 0) {
        onOpenDetail('tap', 'macro');
      } else if (nextType === 'launchApp' && !binding.tapApp?.path.trim()) {
        onOpenDetail('tap', 'launchApp');
      }
    } else {
      onChange({ ...binding, holdType: nextType });
      if (nextType === 'macro' && (binding.holdMacro?.length ?? 0) === 0) {
        onOpenDetail('hold', 'macro');
      } else if (nextType === 'launchApp' && !binding.holdApp?.path.trim()) {
        onOpenDetail('hold', 'launchApp');
      }
    }
  };

  const renderTypeSwitcher = (slot: 'tap' | 'hold', current: ActionType) => (
    <div
      className="inline-flex items-center p-0.5 rounded-full border shrink-0"
      style={{
        backgroundColor: 'var(--surface)',
        borderColor: 'var(--border)',
      }}
      role="group"
      aria-label={slot === 'tap' ? 'Tap動作種別' : 'Hold動作種別'}
    >
      {ACTION_TYPE_OPTIONS.map((opt) => {
        const active = current === opt.id;
        return (
          <button
            key={opt.id}
            type="button"
            onClick={() => handleSwitchType(slot, opt.id)}
            className="px-2 py-0.5 rounded-full text-[11px] font-medium leading-tight transition-colors"
            style={{
              backgroundColor: active ? 'var(--card)' : 'transparent',
              color: active ? 'var(--text)' : 'var(--muted)',
            }}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );

  const tapMacroCount = binding.tapMacro?.length ?? 0;
  const tapAppPath = binding.tapApp?.path.trim() ?? '';
  const holdMacroCount = binding.holdMacro?.length ?? 0;
  const holdAppPath = binding.holdApp?.path.trim() ?? '';

  return (
    <div className="px-3 sm:px-6 pb-4 pt-1">
      <div
        className="mx-auto max-w-[880px] rounded-[24px] sm:rounded-[28px] px-4 sm:px-5 py-3.5 border flex flex-wrap items-center gap-x-3.5 gap-y-2.5"
        style={{
          backgroundColor: 'var(--bar)',
          borderColor: 'var(--border)',
          boxShadow: 'var(--shadow-bar)',
        }}
      >
        {/* 選択キー表示 */}
        <div className="flex items-center gap-2.5 shrink-0">
          <span
            className="w-10 h-10 rounded-2xl flex items-center justify-center text-sm font-bold font-mono"
            style={{
              backgroundColor: 'var(--tonal)',
              color: 'var(--tonal-fg)',
            }}
          >
            {meta?.code ?? selectedKeyId}
          </span>
          <div className="text-xs leading-tight">
            <div className="flex items-center gap-1.5 font-semibold">
              <span>選択キー</span>
              <span
                className="px-1.5 py-0.5 rounded-full text-xs font-mono font-semibold"
                style={{
                  backgroundColor: 'var(--accent)',
                  color: 'var(--accent-fg)',
                }}
              >
                L{activeLayerIndex}
              </span>
            </div>
            <div style={{ color: 'var(--muted)' }}>
              {saving ? '保存中...' : '自動保存済み'}
            </div>
          </div>
        </div>

        {/* 表示ラベル */}
        <label className="flex flex-col gap-0.5 flex-1 min-w-[110px] text-xs">
          <span style={{ color: 'var(--muted)' }}>表示ラベル</span>
          <input
            type="text"
            value={binding.tapLabel}
            maxLength={64}
            onChange={(e) => onChange({ ...binding, tapLabel: e.target.value })}
            placeholder="例: ブラシ"
            className="px-3 py-1.5 rounded-xl text-xs border outline-none"
            style={{
              backgroundColor: 'var(--input)',
              borderColor: 'var(--border)',
              color: 'var(--text)',
            }}
          />
        </label>

        {/* Tapアクション */}
        <div ref={tapComboRef} className="relative flex flex-col gap-1 flex-1 min-w-[172px] text-xs">
          <div className="flex items-center justify-between gap-2">
            <span style={{ color: 'var(--muted)' }}>Tapアクション</span>
            {renderTypeSwitcher('tap', tapType)}
          </div>

          {tapType === 'shortcut' && (
            <>
              <div className="relative flex items-center">
                <input
                  type="text"
                  value={binding.tapAction}
                  maxLength={64}
                  role="combobox"
                  aria-expanded={tapMenuOpen}
                  aria-autocomplete="list"
                  onFocus={() => {
                    setTapFilterMode(false);
                    setTapMenuOpen(true);
                  }}
                  onClick={() => {
                    setTapFilterMode(false);
                    setTapMenuOpen(true);
                  }}
                  onChange={(e) => {
                    onChange({ ...binding, tapAction: e.target.value });
                    setTapFilterMode(true);
                    setTapMenuOpen(true);
                  }}
                  placeholder="例: Ctrl+Z"
                  className="w-full pl-3 pr-8 py-1.5 rounded-xl text-xs font-mono border outline-none"
                  style={{
                    backgroundColor: 'var(--input)',
                    borderColor: tapMenuOpen ? 'var(--accent)' : 'var(--border)',
                    color: 'var(--text)',
                  }}
                />
                <button
                  type="button"
                  onClick={() => {
                    setTapFilterMode(false);
                    setTapMenuOpen((prev) => !prev);
                  }}
                  aria-label="Tapアクション候補を表示"
                  aria-expanded={tapMenuOpen}
                  className="absolute right-1 w-6 h-6 rounded-lg flex items-center justify-center transition-transform hover:opacity-80"
                  style={{ color: 'var(--muted)' }}
                  title="候補一覧を開く"
                >
                  <ChevronDown
                    className={`w-3.5 h-3.5 transition-transform ${tapMenuOpen ? 'rotate-180' : ''}`}
                  />
                </button>
              </div>

              {tapMenuOpen && (
                <div
                  role="listbox"
                  aria-label="Tapアクション候補"
                  className="absolute bottom-full left-0 right-0 mb-1.5 z-40 max-h-56 overflow-y-auto subtle-scroll rounded-2xl border p-1"
                  style={{
                    backgroundColor: 'var(--card)',
                    borderColor: 'var(--border)',
                    boxShadow: 'var(--shadow-bar)',
                  }}
                >
                  {visibleTapPresets.length > 0 ? (
                    visibleTapPresets.map((preset) => {
                      const selected =
                        binding.tapAction.trim().toLowerCase() === preset.toLowerCase();
                      return (
                        <button
                          key={preset}
                          type="button"
                          role="option"
                          aria-selected={selected}
                          onMouseDown={(e) => e.preventDefault()}
                          onClick={() => {
                            onChange({ ...binding, tapAction: preset });
                            setTapMenuOpen(false);
                            setTapFilterMode(false);
                          }}
                          className="w-full px-2.5 py-1.5 rounded-xl text-xs font-mono text-left flex items-center justify-between gap-2 transition-colors"
                          style={{
                            backgroundColor: selected ? 'var(--tonal)' : 'transparent',
                            color: selected ? 'var(--tonal-fg)' : 'var(--text)',
                          }}
                        >
                          <span className="truncate">{preset}</span>
                          {selected && <Check className="w-3.5 h-3.5 shrink-0" />}
                        </button>
                      );
                    })
                  ) : (
                    <div className="p-2.5 space-y-2 text-xs" style={{ color: 'var(--muted)' }}>
                      <div>一致する候補がありません（このままカスタム入力として保存されます）</div>
                      <button
                        type="button"
                        onMouseDown={(e) => e.preventDefault()}
                        onClick={() => setTapFilterMode(false)}
                        className="px-2.5 py-1 rounded-full text-xs font-medium border transition-opacity hover:opacity-85"
                        style={{
                          backgroundColor: 'var(--surface)',
                          borderColor: 'var(--border)',
                          color: 'var(--text)',
                        }}
                      >
                        全候補を表示
                      </button>
                    </div>
                  )}
                </div>
              )}
            </>
          )}

          {tapType === 'macro' && (
            <button
              type="button"
              onClick={() => onOpenDetail('tap', 'macro')}
              className="w-full px-3 py-1.5 rounded-xl text-xs font-medium border flex items-center gap-1.5 transition-colors hover:opacity-90"
              style={{
                backgroundColor: tapMacroCount > 0 ? 'var(--tonal)' : 'var(--input)',
                borderColor: 'var(--border)',
                color: tapMacroCount > 0 ? 'var(--tonal-fg)' : 'var(--muted)',
              }}
            >
              <ListOrdered className="w-3.5 h-3.5 shrink-0" />
              <span className="truncate">
                {tapMacroCount > 0 ? `マクロを編集（${tapMacroCount}手順）` : 'マクロを編集...'}
              </span>
            </button>
          )}

          {tapType === 'launchApp' && (
            <button
              type="button"
              onClick={() => onOpenDetail('tap', 'launchApp')}
              className="w-full px-3 py-1.5 rounded-xl text-xs font-medium border flex items-center gap-1.5 transition-colors hover:opacity-90"
              style={{
                backgroundColor: tapAppPath ? 'var(--tonal)' : 'var(--input)',
                borderColor: 'var(--border)',
                color: tapAppPath ? 'var(--tonal-fg)' : 'var(--muted)',
              }}
            >
              <AppWindow className="w-3.5 h-3.5 shrink-0" />
              <span className="truncate">
                {tapAppPath ? extractAppDisplayName(tapAppPath) : 'アプリを設定...'}
              </span>
            </button>
          )}
        </div>

        {/* Holdアクション */}
        <div className="flex flex-col gap-1 flex-1 min-w-[172px] text-xs">
          <div className="flex items-center justify-between gap-2">
            <span style={{ color: 'var(--muted)' }}>Holdアクション</span>
            {renderTypeSwitcher('hold', holdType)}
          </div>

          {holdType === 'shortcut' && (
            <select
              value={isPresetHold ? binding.holdAction : '__custom__'}
              onChange={(e) => {
                const v = e.target.value;
                if (v !== '__custom__') {
                  onChange({ ...binding, holdAction: v });
                }
              }}
              className="px-2.5 py-1.5 rounded-xl text-xs border outline-none"
              style={{
                backgroundColor: 'var(--input)',
                borderColor: 'var(--border)',
                color: 'var(--text)',
              }}
            >
              {HOLD_PRESETS.map((p) => (
                <option key={p.value} value={p.value}>
                  {p.label}
                </option>
              ))}
              {!isPresetHold && (
                <option value="__custom__">カスタム: {binding.holdAction}</option>
              )}
            </select>
          )}

          {holdType === 'macro' && (
            <button
              type="button"
              onClick={() => onOpenDetail('hold', 'macro')}
              className="w-full px-3 py-1.5 rounded-xl text-xs font-medium border flex items-center gap-1.5 transition-colors hover:opacity-90"
              style={{
                backgroundColor: holdMacroCount > 0 ? 'var(--tonal)' : 'var(--input)',
                borderColor: 'var(--border)',
                color: holdMacroCount > 0 ? 'var(--tonal-fg)' : 'var(--muted)',
              }}
            >
              <ListOrdered className="w-3.5 h-3.5 shrink-0" />
              <span className="truncate">
                {holdMacroCount > 0 ? `マクロを編集（${holdMacroCount}手順）` : 'マクロを編集...'}
              </span>
            </button>
          )}

          {holdType === 'launchApp' && (
            <button
              type="button"
              onClick={() => onOpenDetail('hold', 'launchApp')}
              className="w-full px-3 py-1.5 rounded-xl text-xs font-medium border flex items-center gap-1.5 transition-colors hover:opacity-90"
              style={{
                backgroundColor: holdAppPath ? 'var(--tonal)' : 'var(--input)',
                borderColor: 'var(--border)',
                color: holdAppPath ? 'var(--tonal-fg)' : 'var(--muted)',
              }}
            >
              <AppWindow className="w-3.5 h-3.5 shrink-0" />
              <span className="truncate">
                {holdAppPath ? extractAppDisplayName(holdAppPath) : 'アプリを設定...'}
              </span>
            </button>
          )}
        </div>

        {/* 判定時間スライダー */}
        <label className="flex flex-col gap-0.5 w-[132px] text-xs shrink-0">
          <div className="flex justify-between">
            <span style={{ color: 'var(--muted)' }}>判定時間</span>
            <span className="font-mono font-semibold tabular-nums">
              {binding.tappingTermMs}ms
            </span>
          </div>
          <input
            type="range"
            min={100}
            max={400}
            step={10}
            value={Math.min(400, Math.max(100, binding.tappingTermMs))}
            onChange={(e) =>
              onChange({ ...binding, tappingTermMs: Number(e.target.value) })
            }
            className="warm-range w-full"
          />
        </label>

        {/* Permissive Hold トグル */}
        <button
          type="button"
          onClick={() =>
            onChange({ ...binding, permissiveHold: !binding.permissiveHold })
          }
          className="px-3 py-2 rounded-full text-xs font-medium border shrink-0 transition-colors"
          style={{
            backgroundColor: binding.permissiveHold ? 'var(--tonal)' : 'var(--card)',
            borderColor: binding.permissiveHold ? 'var(--accent)' : 'var(--border)',
            color: binding.permissiveHold ? 'var(--tonal-fg)' : 'var(--muted)',
          }}
          title="長押し時間経過前でも、別キーを押して離したらHoldとして成立させます"
        >
          Permissive: {binding.permissiveHold ? 'ON' : 'OFF'}
        </button>
      </div>
    </div>
  );
}
