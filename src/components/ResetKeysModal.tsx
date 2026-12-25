// キー配置の初期化確認モーダル（現在レイヤー / 全レイヤー / 未設定クリア）

import { RotateCcw, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useEscapeClose } from '../hooks/useEscapeClose';
import type { ResetKeysScope } from '../types/config';

interface ResetKeysModalProps {
  open: boolean;
  profileName: string;
  activeLayerIndex: number;
  activeLayerName: string;
  busy: boolean;
  onClose: () => void;
  onConfirm: (scope: ResetKeysScope) => void;
}

export function ResetKeysModal({
  open,
  profileName,
  activeLayerIndex,
  activeLayerName,
  busy,
  onClose,
  onConfirm,
}: ResetKeysModalProps) {
  const [scope, setScope] = useState<ResetKeysScope>('currentLayer');

  // 開くたびに安全な既定選択へ戻す
  useEffect(() => {
    if (open) {
      setScope('currentLayer');
    }
  }, [open]);

  // Escape キーで閉じる（処理中はロック）
  useEscapeClose(open, onClose, busy);

  if (!open) return null;

  const layerLabel = activeLayerName.trim() || `Layer ${activeLayerIndex}`;

  const options: Array<{ id: ResetKeysScope; title: string; desc: string }> = [
    {
      id: 'currentLayer',
      title: '現在のレイヤーを初期配置に戻す',
      desc: `「${layerLabel}」のみ初期設定に戻します。`,
    },
    {
      id: 'allLayers',
      title: 'このプロファイルの全レイヤーを初期配置に戻す',
      desc: `「${profileName}」の L0〜L2 すべてのキー配置を初期設定に戻します。`,
    },
    {
      id: 'clearCurrentLayer',
      title: '現在のレイヤーをすべて未設定にする',
      desc: `「${layerLabel}」の設定可能な16キー（Tab・BS を除く）をすべて空にします。`,
    },
  ];

  const isDestructiveClear = scope === 'clearCurrentLayer';

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/35"
      onClick={() => {
        if (!busy) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="reset-keys-title"
        className="w-full max-w-[440px] rounded-3xl border overflow-hidden"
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
          className="px-5 py-4 border-b flex items-center justify-between gap-3"
          style={{ borderColor: 'var(--border)' }}
        >
          <div className="flex items-center gap-2.5 min-w-0">
            <div
              className="w-8 h-8 rounded-full flex items-center justify-center shrink-0"
              style={{
                backgroundColor: 'var(--surface)',
                color: 'var(--text)',
              }}
            >
              <RotateCcw className="w-4 h-4" />
            </div>
            <h2 id="reset-keys-title" className="text-sm font-semibold truncate">
              キー配置を初期化
            </h2>
          </div>

          <button
            type="button"
            disabled={busy}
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
        <div className="p-5 space-y-3">
          <div role="radiogroup" aria-label="初期化の範囲" className="space-y-2">
            {options.map((opt) => {
              const selected = scope === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  disabled={busy}
                  onClick={() => setScope(opt.id)}
                  className="w-full text-left rounded-2xl p-3.5 border transition-colors flex items-start gap-3 disabled:opacity-60"
                  style={{
                    backgroundColor: selected ? 'var(--tonal)' : 'var(--bg)',
                    borderColor: selected ? 'var(--accent)' : 'var(--border)',
                    color: 'var(--text)',
                  }}
                >
                  <span
                    className="mt-0.5 w-4 h-4 rounded-full border-2 flex items-center justify-center shrink-0"
                    style={{
                      borderColor: selected ? 'var(--accent)' : 'var(--muted)',
                    }}
                  >
                    {selected && (
                      <span
                        className="w-2 h-2 rounded-full"
                        style={{ backgroundColor: 'var(--accent)' }}
                      />
                    )}
                  </span>
                  <div className="min-w-0">
                    <div className="text-xs font-semibold">{opt.title}</div>
                    <div className="text-xs mt-0.5" style={{ color: 'var(--muted)' }}>
                      {opt.desc}
                    </div>
                  </div>
                </button>
              );
            })}
          </div>

          <p
            className="text-xs rounded-xl px-3 py-2 border"
            style={{
              backgroundColor: 'var(--surface)',
              borderColor: 'var(--border)',
              color: 'var(--muted)',
            }}
          >
            登録済みのテンキーやテーマ、自動切替アプリの設定はそのまま残ります。
          </p>
        </div>

        {/* フッター */}
        <div
          className="px-5 py-3.5 border-t flex items-center justify-end gap-2"
          style={{ borderColor: 'var(--border)' }}
        >
          <button
            type="button"
            disabled={busy}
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
            disabled={busy}
            onClick={() => onConfirm(scope)}
            className="px-4 py-2 rounded-full text-xs font-semibold transition-opacity hover:opacity-90 disabled:opacity-60"
            style={
              isDestructiveClear
                ? {
                    backgroundColor: 'var(--warn-bg)',
                    color: 'var(--warn-fg)',
                    border: '1px solid var(--warn-fg)',
                  }
                : {
                    backgroundColor: 'var(--accent)',
                    color: 'var(--accent-fg)',
                  }
            }
          >
            {busy ? '初期化中...' : '初期化する'}
          </button>
        </div>
      </div>
    </div>
  );
}
