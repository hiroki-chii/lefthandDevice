// 穏やかな通知・エラー案内バナー（エラーコード非露出）

import { AlertCircle, CheckCircle2, Info, X } from 'lucide-react';

export interface NoticeMessage {
  tone: 'info' | 'warn' | 'error' | 'success';
  text: string;
}

interface ToastBannerProps {
  notice: NoticeMessage | null;
  onDismiss: () => void;
}

export function ToastBanner({ notice, onDismiss }: ToastBannerProps) {
  if (!notice) return null;

  const palette =
    notice.tone === 'error'
      ? { bg: 'var(--err-bg)', fg: 'var(--err-fg)', Icon: AlertCircle }
      : notice.tone === 'warn'
        ? { bg: 'var(--warn-bg)', fg: 'var(--warn-fg)', Icon: AlertCircle }
        : notice.tone === 'success'
          ? { bg: 'var(--success-bg)', fg: 'var(--success-fg)', Icon: CheckCircle2 }
          : { bg: 'var(--tonal)', fg: 'var(--tonal-fg)', Icon: Info };

  const { Icon } = palette;

  return (
    <div className="px-4 sm:px-6 pt-3">
      <div
        className="mx-auto max-w-[820px] rounded-2xl px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs"
        style={{ backgroundColor: palette.bg, color: palette.fg }}
        role="status"
      >
        <div className="flex items-center gap-2 min-w-0">
          <Icon className="w-4 h-4 shrink-0" />
          <span className="truncate sm:whitespace-normal">{notice.text}</span>
        </div>
        <button
          type="button"
          onClick={onDismiss}
          className="w-6 h-6 rounded-full flex items-center justify-center shrink-0 opacity-80 hover:opacity-100"
          aria-label="通知を閉じる"
        >
          <X className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  );
}
