// マクロ手順・アプリ起動設定の詳細編集モーダル（案A-2 ウォームニュートラル）

import {
  AppWindow,
  ArrowDown,
  ArrowUp,
  Clock,
  FolderOpen,
  Keyboard,
  ListOrdered,
  Play,
  Plus,
  Trash2,
  Type,
  X,
} from 'lucide-react';
import { useEffect, useId, useMemo, useState } from 'react';
import { useEscapeClose } from '../hooks/useEscapeClose';
import { toFriendlyError } from '../lib/friendlyError';
import { pickAppFile, testLaunchApp } from '../lib/tauriApi';
import {
  APP_QUICK_PRESETS,
  extractAppDisplayName,
  MACRO_KEY_PRESETS,
  MAX_APP_ARGS_LEN,
  MAX_APP_PATH_LEN,
  MAX_MACRO_DELAY_MS,
  MAX_MACRO_STEPS,
  MAX_MACRO_TEXT_LEN,
  MIN_MACRO_DELAY_MS,
  type KeyBinding,
  type MacroStep,
} from '../types/config';

interface ActionDetailModalProps {
  open: boolean;
  keyCode: string;
  layerIndex: number;
  slot: 'tap' | 'hold';
  mode: 'macro' | 'launchApp';
  binding: KeyBinding;
  onClose: () => void;
  onApply: (next: KeyBinding) => void;
}

const DELAY_QUICK_VALUES = [50, 100, 300, 500];

const MACRO_TEMPLATES: Array<{ label: string; steps: MacroStep[] }> = [
  {
    label: 'コピー → 100ms → 貼付',
    steps: [
      { kind: 'key', action: 'Ctrl+C' },
      { kind: 'delay', ms: 100 },
      { kind: 'key', action: 'Ctrl+V' },
    ],
  },
  {
    label: '全選択 → コピー',
    steps: [
      { kind: 'key', action: 'Ctrl+A' },
      { kind: 'delay', ms: 80 },
      { kind: 'key', action: 'Ctrl+C' },
    ],
  },
  {
    label: '保存して閉じる',
    steps: [
      { kind: 'key', action: 'Ctrl+S' },
      { kind: 'delay', ms: 120 },
      { kind: 'key', action: 'Ctrl+W' },
    ],
  },
];

/** フロント側のアプリパス事前検証（バックエンドでも同一基準で厳格検証する） */
function checkAppPathWarning(raw: string): string | null {
  const cleaned = raw.trim().replace(/^"(.*)"$/, '$1').trim();
  if (!cleaned) return null;
  if (/[\0\r\n]/.test(raw)) {
    return 'パスに使用できない制御文字が含まれています。';
  }
  if (cleaned.startsWith('\\\\') || cleaned.startsWith('//')) {
    return 'ネットワークパスやデバイスパスはセキュリティ上指定できません。';
  }
  if (!/^[A-Za-z]:[\\/]/.test(cleaned) || cleaned.slice(2).includes(':')) {
    return 'ローカルの絶対パス（例: C:\\Windows\\System32\\notepad.exe）を指定してください。';
  }
  if (cleaned.split(/[\\/]/).some((seg) => seg === '..')) {
    return 'パスに「..」を含めることはできません。';
  }
  if (!/\.(exe|lnk)$/i.test(cleaned)) {
    return '起動できるファイルは実行ファイル（.exe）またはショートカット（.lnk）のみです。';
  }
  return null;
}

export function ActionDetailModal({
  open,
  keyCode,
  layerIndex,
  slot,
  mode,
  binding,
  onClose,
  onApply,
}: ActionDetailModalProps) {
  const datalistId = useId();
  const [draftMacro, setDraftMacro] = useState<MacroStep[]>([]);
  const [draftPath, setDraftPath] = useState('');
  const [draftArgs, setDraftArgs] = useState('');
  const [picking, setPicking] = useState(false);
  const [testing, setTesting] = useState(false);
  const [feedback, setFeedback] = useState<{ tone: 'success' | 'error'; text: string } | null>(
    null,
  );

  // モーダルを開くたびに現在の割り当てから下書きを初期化
  useEffect(() => {
    if (!open) return;
    const currentMacro = slot === 'tap' ? binding.tapMacro : binding.holdMacro;
    const currentApp = slot === 'tap' ? binding.tapApp : binding.holdApp;
    setDraftMacro(currentMacro ? currentMacro.map((s) => ({ ...s })) : []);
    setDraftPath(currentApp?.path ?? '');
    setDraftArgs(currentApp?.args ?? '');
    setFeedback(null);
    setPicking(false);
    setTesting(false);
  }, [open, slot, mode, binding]);

  useEscapeClose(open, onClose, picking || testing);

  const pathWarning = useMemo(() => checkAppPathWarning(draftPath), [draftPath]);
  const isShortcutFile = /\.lnk$/i.test(draftPath.trim().replace(/^"(.*)"$/, '$1').trim());

  if (!open) return null;

  const slotLabel = slot === 'tap' ? 'Tap' : 'Hold';
  const isMacro = mode === 'macro';

  const handleAddStep = (kind: MacroStep['kind']) => {
    if (draftMacro.length >= MAX_MACRO_STEPS) return;
    const nextStep: MacroStep =
      kind === 'key'
        ? { kind: 'key', action: 'Ctrl+C' }
        : kind === 'delay'
          ? { kind: 'delay', ms: 100 }
          : { kind: 'text', text: '' };
    setDraftMacro((prev) => [...prev, nextStep]);
  };

  const handleUpdateStep = (index: number, next: MacroStep) => {
    setDraftMacro((prev) => prev.map((item, i) => (i === index ? next : item)));
  };

  const handleMoveStep = (index: number, direction: -1 | 1) => {
    const target = index + direction;
    if (target < 0 || target >= draftMacro.length) return;
    setDraftMacro((prev) => {
      const copy = [...prev];
      const temp = copy[index];
      copy[index] = copy[target];
      copy[target] = temp;
      return copy;
    });
  };

  const handleDeleteStep = (index: number) => {
    setDraftMacro((prev) => prev.filter((_, i) => i !== index));
  };

  const handlePickFile = async () => {
    setPicking(true);
    setFeedback(null);
    try {
      const picked = await pickAppFile();
      if (picked) {
        setDraftPath(picked);
      }
    } catch (err) {
      setFeedback({
        tone: 'error',
        text: toFriendlyError(err, 'ファイル選択ダイアログを開けませんでした。'),
      });
    } finally {
      setPicking(false);
    }
  };

  const handleTestLaunch = async () => {
    const cleanedPath = draftPath.trim();
    if (!cleanedPath) {
      setFeedback({ tone: 'error', text: '起動するアプリのパスを入力してください。' });
      return;
    }
    if (pathWarning) {
      setFeedback({ tone: 'error', text: pathWarning });
      return;
    }
    setTesting(true);
    setFeedback(null);
    try {
      await testLaunchApp(cleanedPath, draftArgs);
      setFeedback({ tone: 'success', text: 'アプリの起動を実行しました。' });
    } catch (err) {
      setFeedback({
        tone: 'error',
        text: toFriendlyError(err, 'アプリを起動できませんでした。'),
      });
    } finally {
      setTesting(false);
    }
  };

  const handleApply = () => {
    if (isMacro) {
      const cleaned: MacroStep[] = draftMacro
        .map((step): MacroStep => {
          if (step.kind === 'key') {
            return { kind: 'key', action: step.action.trim() };
          }
          if (step.kind === 'delay') {
            const clamped = Math.min(
              MAX_MACRO_DELAY_MS,
              Math.max(MIN_MACRO_DELAY_MS, Math.round(Number(step.ms) || 100)),
            );
            return { kind: 'delay', ms: clamped };
          }
          return { kind: 'text', text: step.text };
        })
        .filter((step) => {
          if (step.kind === 'key') return step.action.length > 0;
          if (step.kind === 'text') return step.text.length > 0;
          return true;
        });

      const next: KeyBinding =
        slot === 'tap'
          ? {
              ...binding,
              tapType: 'macro',
              tapMacro: cleaned,
              tapLabel:
                cleaned.length > 0 && (!binding.tapLabel.trim() || binding.tapLabel === '未設定')
                  ? 'マクロ'
                  : binding.tapLabel,
            }
          : {
              ...binding,
              holdType: 'macro',
              holdMacro: cleaned,
            };
      onApply(next);
      onClose();
      return;
    }

    // アプリ起動設定の適用
    const cleanedPath = draftPath.trim().replace(/^"(.*)"$/, '$1').trim();
    const cleanedArgs = draftArgs.trim();
    if (cleanedPath && pathWarning) {
      setFeedback({ tone: 'error', text: pathWarning });
      return;
    }
    const appCfg = cleanedPath ? { path: cleanedPath, args: cleanedArgs } : null;
    const next: KeyBinding =
      slot === 'tap'
        ? {
            ...binding,
            tapType: 'launchApp',
            tapApp: appCfg,
            tapLabel:
              cleanedPath && (!binding.tapLabel.trim() || binding.tapLabel === '未設定')
                ? extractAppDisplayName(cleanedPath)
                : binding.tapLabel,
          }
        : {
            ...binding,
            holdType: 'launchApp',
            holdApp: appCfg,
          };
    onApply(next);
    onClose();
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-3 sm:p-4 bg-black/35"
      onClick={() => {
        if (!picking && !testing) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="action-detail-title"
        className="w-full max-w-[580px] max-h-[90vh] flex flex-col rounded-3xl border overflow-hidden"
        style={{
          backgroundColor: 'var(--card)',
          borderColor: 'var(--border)',
          color: 'var(--text)',
          boxShadow: 'var(--shadow-bar)',
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* ヘッダー */}
        <div
          className="px-5 py-4 border-b flex items-center justify-between gap-3 shrink-0"
          style={{ borderColor: 'var(--border)' }}
        >
          <div className="flex items-center gap-2.5 min-w-0">
            <div
              className="w-8 h-8 rounded-full flex items-center justify-center shrink-0"
              style={{ backgroundColor: 'var(--surface)', color: 'var(--text)' }}
            >
              {isMacro ? (
                <ListOrdered className="w-4 h-4" />
              ) : (
                <AppWindow className="w-4 h-4" />
              )}
            </div>
            <div className="min-w-0">
              <h2 id="action-detail-title" className="text-sm font-semibold truncate">
                {isMacro ? 'マクロを編集' : 'アプリ起動を設定'}
              </h2>
              <div className="text-xs flex items-center gap-1.5 mt-0.5" style={{ color: 'var(--muted)' }}>
                <span className="font-mono font-semibold">キー: {keyCode}</span>
                <span>・</span>
                <span className="font-mono">L{layerIndex}</span>
                <span>・</span>
                <span>{slotLabel} 動作</span>
              </div>
            </div>
          </div>

          <button
            type="button"
            disabled={picking || testing}
            onClick={onClose}
            className="w-8 h-8 rounded-full flex items-center justify-center border shrink-0 transition-opacity hover:opacity-80 disabled:opacity-40"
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

        {/* 本体 */}
        <div className="p-4 sm:p-5 space-y-4 overflow-y-auto subtle-scroll flex-1 min-h-0">
          {isMacro ? (
            <>
              {/* マクロ手順一覧 */}
              <div className="space-y-2">
                <div className="flex items-center justify-between gap-2 text-xs">
                  <span className="font-semibold">実行手順</span>
                  <span className="font-mono" style={{ color: 'var(--muted)' }}>
                    {draftMacro.length} / {MAX_MACRO_STEPS}
                  </span>
                </div>

                {draftMacro.length === 0 ? (
                  <div
                    className="rounded-2xl p-4 border text-xs space-y-3"
                    style={{
                      backgroundColor: 'var(--sidebar)',
                      borderColor: 'var(--border)',
                      color: 'var(--muted)',
                    }}
                  >
                    <div>手順がまだありません。下のボタンから追加するか、テンプレートを選んでください。</div>
                    <div className="flex flex-wrap gap-1.5">
                      {MACRO_TEMPLATES.map((tpl) => (
                        <button
                          key={tpl.label}
                          type="button"
                          onClick={() => setDraftMacro(tpl.steps.map((s) => ({ ...s })))}
                          className="px-2.5 py-1 rounded-full text-xs font-medium border transition-opacity hover:opacity-85"
                          style={{
                            backgroundColor: 'var(--card)',
                            borderColor: 'var(--border)',
                            color: 'var(--text)',
                          }}
                        >
                          {tpl.label}
                        </button>
                      ))}
                    </div>
                  </div>
                ) : (
                  <div className="space-y-2">
                    <datalist id={datalistId}>
                      {MACRO_KEY_PRESETS.map((preset) => (
                        <option key={preset} value={preset} />
                      ))}
                    </datalist>

                    {draftMacro.map((step, idx) => (
                      <div
                        key={idx}
                        className="rounded-2xl p-2.5 border flex flex-wrap sm:flex-nowrap items-center gap-2"
                        style={{
                          backgroundColor: 'var(--bg)',
                          borderColor: 'var(--border)',
                        }}
                      >
                        <span
                          className="w-6 h-6 rounded-full flex items-center justify-center text-xs font-mono font-semibold shrink-0"
                          style={{
                            backgroundColor: 'var(--surface)',
                            color: 'var(--muted)',
                          }}
                        >
                          {idx + 1}
                        </span>

                        <span
                          className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium shrink-0"
                          style={{
                            backgroundColor: 'var(--tonal)',
                            color: 'var(--tonal-fg)',
                          }}
                        >
                          {step.kind === 'key' && <Keyboard className="w-3 h-3" />}
                          {step.kind === 'delay' && <Clock className="w-3 h-3" />}
                          {step.kind === 'text' && <Type className="w-3 h-3" />}
                          <span>
                            {step.kind === 'key'
                              ? 'キー'
                              : step.kind === 'delay'
                                ? '待機'
                                : 'テキスト'}
                          </span>
                        </span>

                        <div className="flex-1 min-w-[140px] flex flex-wrap items-center gap-1.5">
                          {step.kind === 'key' && (
                            <input
                              type="text"
                              list={datalistId}
                              value={step.action}
                              maxLength={64}
                              onChange={(e) =>
                                handleUpdateStep(idx, { kind: 'key', action: e.target.value })
                              }
                              placeholder="例: Ctrl+C"
                              className="w-full px-2.5 py-1.5 rounded-xl text-xs font-mono border outline-none"
                              style={{
                                backgroundColor: 'var(--input)',
                                borderColor: 'var(--border)',
                                color: 'var(--text)',
                              }}
                            />
                          )}

                          {step.kind === 'delay' && (
                            <>
                              <div className="flex items-center gap-1">
                                <input
                                  type="number"
                                  min={MIN_MACRO_DELAY_MS}
                                  max={MAX_MACRO_DELAY_MS}
                                  step={10}
                                  value={step.ms}
                                  onChange={(e) =>
                                    handleUpdateStep(idx, {
                                      kind: 'delay',
                                      ms: Number(e.target.value),
                                    })
                                  }
                                  className="w-20 px-2.5 py-1.5 rounded-xl text-xs font-mono border outline-none"
                                  style={{
                                    backgroundColor: 'var(--input)',
                                    borderColor: 'var(--border)',
                                    color: 'var(--text)',
                                  }}
                                />
                                <span className="text-xs font-mono" style={{ color: 'var(--muted)' }}>
                                  ms
                                </span>
                              </div>
                              <div className="flex items-center gap-1">
                                {DELAY_QUICK_VALUES.map((val) => (
                                  <button
                                    key={val}
                                    type="button"
                                    onClick={() =>
                                      handleUpdateStep(idx, { kind: 'delay', ms: val })
                                    }
                                    className="px-2 py-0.5 rounded-full text-xs font-mono border transition-colors"
                                    style={{
                                      backgroundColor:
                                        step.ms === val ? 'var(--tonal)' : 'var(--card)',
                                      borderColor:
                                        step.ms === val ? 'var(--accent)' : 'var(--border)',
                                      color:
                                        step.ms === val ? 'var(--tonal-fg)' : 'var(--muted)',
                                    }}
                                  >
                                    {val}
                                  </button>
                                ))}
                              </div>
                            </>
                          )}

                          {step.kind === 'text' && (
                            <input
                              type="text"
                              value={step.text}
                              maxLength={MAX_MACRO_TEXT_LEN}
                              onChange={(e) =>
                                handleUpdateStep(idx, { kind: 'text', text: e.target.value })
                              }
                              placeholder="入力する文字列（日本語可）"
                              className="w-full px-2.5 py-1.5 rounded-xl text-xs border outline-none"
                              style={{
                                backgroundColor: 'var(--input)',
                                borderColor: 'var(--border)',
                                color: 'var(--text)',
                              }}
                            />
                          )}
                        </div>

                        <div className="flex items-center gap-1 shrink-0 ml-auto">
                          <button
                            type="button"
                            disabled={idx === 0}
                            onClick={() => handleMoveStep(idx, -1)}
                            className="w-7 h-7 rounded-lg border flex items-center justify-center disabled:opacity-35"
                            style={{
                              backgroundColor: 'var(--card)',
                              borderColor: 'var(--border)',
                              color: 'var(--muted)',
                            }}
                            title="上へ移動"
                            aria-label="上へ移動"
                          >
                            <ArrowUp className="w-3.5 h-3.5" />
                          </button>
                          <button
                            type="button"
                            disabled={idx === draftMacro.length - 1}
                            onClick={() => handleMoveStep(idx, 1)}
                            className="w-7 h-7 rounded-lg border flex items-center justify-center disabled:opacity-35"
                            style={{
                              backgroundColor: 'var(--card)',
                              borderColor: 'var(--border)',
                              color: 'var(--muted)',
                            }}
                            title="下へ移動"
                            aria-label="下へ移動"
                          >
                            <ArrowDown className="w-3.5 h-3.5" />
                          </button>
                          <button
                            type="button"
                            onClick={() => handleDeleteStep(idx)}
                            className="w-7 h-7 rounded-lg border flex items-center justify-center hover:opacity-85"
                            style={{
                              backgroundColor: 'var(--card)',
                              borderColor: 'var(--border)',
                              color: 'var(--err-fg)',
                            }}
                            title="この手順を削除"
                            aria-label="この手順を削除"
                          >
                            <Trash2 className="w-3.5 h-3.5" />
                          </button>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {/* 手順追加ボタン群 */}
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  disabled={draftMacro.length >= MAX_MACRO_STEPS}
                  onClick={() => handleAddStep('key')}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full text-xs font-medium border disabled:opacity-40"
                  style={{
                    backgroundColor: 'var(--surface)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                >
                  <Plus className="w-3.5 h-3.5" />
                  <span>キー入力</span>
                </button>
                <button
                  type="button"
                  disabled={draftMacro.length >= MAX_MACRO_STEPS}
                  onClick={() => handleAddStep('delay')}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full text-xs font-medium border disabled:opacity-40"
                  style={{
                    backgroundColor: 'var(--surface)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                >
                  <Plus className="w-3.5 h-3.5" />
                  <span>待機 (ms)</span>
                </button>
                <button
                  type="button"
                  disabled={draftMacro.length >= MAX_MACRO_STEPS}
                  onClick={() => handleAddStep('text')}
                  className="inline-flex items-center gap-1 px-3 py-1.5 rounded-full text-xs font-medium border disabled:opacity-40"
                  style={{
                    backgroundColor: 'var(--surface)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                >
                  <Plus className="w-3.5 h-3.5" />
                  <span>テキスト入力</span>
                </button>
              </div>

              <div
                className="text-xs rounded-2xl px-3.5 py-2.5 border leading-relaxed"
                style={{
                  backgroundColor: 'var(--sidebar)',
                  borderColor: 'var(--border)',
                  color: 'var(--muted)',
                }}
              >
                実行中のマクロは「一時停止」または <strong>Ctrl + Alt + Pause</strong>{' '}
                でいつでも中断できます。待機時間は {MIN_MACRO_DELAY_MS}〜{MAX_MACRO_DELAY_MS}ms の範囲で自動調整されます。
              </div>
            </>
          ) : (
            <>
              {/* 実行ファイルパス */}
              <div className="space-y-1.5">
                <label className="block text-xs font-semibold" htmlFor="app-launch-path">
                  実行ファイルパス（.exe / .lnk）
                </label>
                <div className="flex flex-col sm:flex-row gap-2">
                  <input
                    id="app-launch-path"
                    type="text"
                    value={draftPath}
                    maxLength={MAX_APP_PATH_LEN}
                    onChange={(e) => {
                      setDraftPath(e.target.value);
                      setFeedback(null);
                    }}
                    placeholder="例: C:\Windows\System32\notepad.exe"
                    className="flex-1 min-w-0 px-3 py-2 rounded-xl text-xs font-mono border outline-none"
                    style={{
                      backgroundColor: 'var(--input)',
                      borderColor: pathWarning ? 'var(--err-fg)' : 'var(--border)',
                      color: 'var(--text)',
                    }}
                  />
                  <button
                    type="button"
                    disabled={picking}
                    onClick={() => void handlePickFile()}
                    className="inline-flex items-center justify-center gap-1.5 px-3.5 py-2 rounded-xl text-xs font-medium border shrink-0 disabled:opacity-50"
                    style={{
                      backgroundColor: 'var(--surface)',
                      borderColor: 'var(--border)',
                      color: 'var(--text)',
                    }}
                  >
                    <FolderOpen className="w-3.5 h-3.5" />
                    <span>{picking ? '選択中...' : 'ファイルを選択...'}</span>
                  </button>
                </div>
                {pathWarning && (
                  <p className="text-xs font-medium" style={{ color: 'var(--err-fg)' }}>
                    {pathWarning}
                  </p>
                )}
              </div>

              {/* よく使う標準アプリ候補 */}
              <div className="space-y-1.5">
                <div className="text-xs" style={{ color: 'var(--muted)' }}>
                  よく使う標準アプリ
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {APP_QUICK_PRESETS.map((preset) => {
                    const active = draftPath.trim().toLowerCase() === preset.path.toLowerCase();
                    return (
                      <button
                        key={preset.path}
                        type="button"
                        onClick={() => {
                          setDraftPath(preset.path);
                          setFeedback(null);
                        }}
                        className="px-3 py-1 rounded-full text-xs font-medium border transition-colors"
                        style={{
                          backgroundColor: active ? 'var(--tonal)' : 'var(--bg)',
                          borderColor: active ? 'var(--accent)' : 'var(--border)',
                          color: active ? 'var(--tonal-fg)' : 'var(--text)',
                        }}
                      >
                        {preset.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* 起動引数 */}
              <div className="space-y-1.5">
                <label className="block text-xs font-semibold" htmlFor="app-launch-args">
                  起動引数（任意・.exe のみ有効）
                </label>
                <input
                  id="app-launch-args"
                  type="text"
                  value={draftArgs}
                  maxLength={MAX_APP_ARGS_LEN}
                  disabled={isShortcutFile}
                  onChange={(e) => {
                    setDraftArgs(e.target.value);
                    setFeedback(null);
                  }}
                  placeholder={
                    isShortcutFile
                      ? 'ショートカット（.lnk）には引数を渡せません'
                      : '例: --new-window "C:\\work"'
                  }
                  className="w-full px-3 py-2 rounded-xl text-xs font-mono border outline-none disabled:opacity-50"
                  style={{
                    backgroundColor: 'var(--input)',
                    borderColor: 'var(--border)',
                    color: 'var(--text)',
                  }}
                />
                <div className="text-xs" style={{ color: 'var(--muted)' }}>
                  安全のためシェルを経由せずアプリへ直接渡します。スクリプトファイル（.bat / .ps1 等）は起動できません。
                </div>
              </div>

              {/* 起動テスト */}
              <div className="flex flex-wrap items-center gap-2 pt-1">
                <button
                  type="button"
                  disabled={testing || !draftPath.trim() || Boolean(pathWarning)}
                  onClick={() => void handleTestLaunch()}
                  className="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-full text-xs font-semibold border disabled:opacity-45"
                  style={{
                    backgroundColor: 'var(--tonal)',
                    borderColor: 'var(--border)',
                    color: 'var(--tonal-fg)',
                  }}
                >
                  <Play className="w-3.5 h-3.5" />
                  <span>{testing ? '起動中...' : '起動テスト'}</span>
                </button>
                {draftPath.trim() && (
                  <button
                    type="button"
                    onClick={() => {
                      setDraftPath('');
                      setDraftArgs('');
                      setFeedback(null);
                    }}
                    className="px-3 py-2 rounded-full text-xs border"
                    style={{
                      backgroundColor: 'var(--card)',
                      borderColor: 'var(--border)',
                      color: 'var(--muted)',
                    }}
                  >
                    クリア
                  </button>
                )}
              </div>

              {feedback && (
                <div
                  className="rounded-xl px-3 py-2 text-xs font-medium border"
                  style={{
                    backgroundColor:
                      feedback.tone === 'success' ? 'var(--success-bg)' : 'var(--err-bg)',
                    borderColor:
                      feedback.tone === 'success' ? 'var(--border)' : 'var(--err-fg)',
                    color:
                      feedback.tone === 'success' ? 'var(--success-fg)' : 'var(--err-fg)',
                  }}
                >
                  {feedback.text}
                </div>
              )}
            </>
          )}
        </div>

        {/* フッター */}
        <div
          className="px-5 py-3.5 border-t flex items-center justify-end gap-2 shrink-0"
          style={{ borderColor: 'var(--border)' }}
        >
          <button
            type="button"
            disabled={picking || testing}
            onClick={onClose}
            className="px-4 py-2 rounded-full text-xs font-medium border transition-opacity hover:opacity-85 disabled:opacity-50"
            style={{
              backgroundColor: 'var(--card)',
              borderColor: 'var(--border)',
              color: 'var(--text)',
            }}
          >
            キャンセル
          </button>
          <button
            type="button"
            disabled={picking || testing || (!isMacro && Boolean(draftPath.trim()) && Boolean(pathWarning))}
            onClick={handleApply}
            className="px-4 py-2 rounded-full text-xs font-semibold transition-opacity hover:opacity-90 disabled:opacity-50"
            style={{
              backgroundColor: 'var(--accent)',
              color: 'var(--accent-fg)',
            }}
          >
            適用する
          </button>
        </div>
      </div>
    </div>
  );
}
