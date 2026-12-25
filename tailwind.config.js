/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        sans: [
          '"Segoe UI"',
          '"Hiragino Sans"',
          '"Yu Gothic UI"',
          '"Meiryo"',
          'system-ui',
          'sans-serif',
        ],
        mono: [
          '"Cascadia Mono"',
          '"Consolas"',
          'ui-monospace',
          'monospace',
        ],
      },
    },
  },
  plugins: [],
};
