// モーダル表示中に Escape キーで閉じる共通フック

import { useEffect } from 'react';

export function useEscapeClose(
  open: boolean,
  onClose: () => void,
  disabled = false,
) {
  useEffect(() => {
    if (!open) return undefined;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !disabled) {
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose, disabled]);
}
