import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import { MiniOverlay } from './components/MiniOverlay';
import './index.css';

const isMiniOverlay =
  new URLSearchParams(window.location.search).get('view') === 'mini';

// 初期描画の白フラッシュを防ぐため React マウント前に透過用クラスを付与
if (isMiniOverlay) {
  document.documentElement.classList.add('mini-overlay-mode');
}

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    {isMiniOverlay ? <MiniOverlay /> : <App />}
  </React.StrictMode>,
);
