// すべての設定を初期状態に戻す確認モーダル（誤操作防止・警告表示付き）

import { AlertTriangle, X } from 'lucide-react';
import { useEscapeClose } from '../hooks/useEscapeClose';

interface ResetAllModalProps {
  open: boolean;
  busy: boolean;
  onClose: () => void;
  onConfirm: () => void;
}

export function ResetAllModal({
  open,
  busy,
  onClose,
  onConfirm,
}: ResetAllModalProps) {
  // Escape キーで閉じる（処理中はロック）
  useEscapeClose(open, onClose, busy);

  if (!open) return null;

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
        aria-labelledby="reset-all-title"
        className="w-full max-w-[420px] rounded-3xl border overflow-hidden"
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
                backgroundColor: 'var(--err-bg)',
                color: 'var(--err-fg)',
              }}
            >
              <AlertTriangle className="w-4 h-4" />
            </div>
            <h2 id="reset-all-title" className="text-sm font-semibold truncate">
              すべての設定を初期化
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
          <div
            className="rounded-2xl px-3.5 py-2.5 border text-xs font-medium"
            style={{
              backgroundColor: 'var(--err-bg)',
              borderColor: 'var(--err-fg)',
              color: 'var(--err-fg)',
            }}
          >
            すべての設定を初期状態に戻します。この操作は取り消せません。
          </div>

          <div
            className="rounded-2xl p-3.5 border space-y-2 text-xs"
            style={{
              backgroundColor: 'var(--bg)',
              borderColor: 'var(--border)',
              color: 'var(--text)',
            }}
          >
            <div className="font-semibold">初期化される内容</div>
            <ul
              className="list-disc pl-4 space-y-1"
              style={{ color: 'var(--muted)' }}
            >
              <li>全プロファイルと L0〜L2 キー配置（4種の初期プロファイルへ復旧）</li>
              <li>登録済みテンキーと接続オプション（共有キー・上段数字）</li>
              <li>テーマ・ミニ表示・自動切替アプリ設定</li>
            </ul>
          </div>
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
            onClick={onConfirm}
            className="px-4 py-2 rounded-full text-xs font-semibold border transition-opacity hover:opacity-90 disabled:opacity-60"
            style={{
              backgroundColor: 'var(--err-bg)',
              borderColor: 'var(--err-fg)',
              color: 'var(--err-fg)',
            }}
          >
            {busy ? '初期化中...' : 'すべて初期化する'}
          </button>
        </div>
      </div>
    </div>
  );
}
