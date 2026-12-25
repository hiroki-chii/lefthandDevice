// ライト / ダーク / システム の3モード切替フック

import { useEffect } from 'react';
import type { ThemeMode } from '../types/config';

export function useTheme(mode: ThemeMode) {
  useEffect(() => {
    const root = document.documentElement;
    const mq = window.matchMedia('(prefers-color-scheme: dark)');

    const apply = () => {
      const useDark = mode === 'dark' || (mode === 'system' && mq.matches);
      root.classList.toggle('dark', useDark);
    };

    apply();
    if (mode === 'system') {
      mq.addEventListener('change', apply);
      return () => mq.removeEventListener('change', apply);
    }
    return undefined;
  }, [mode]);
}
