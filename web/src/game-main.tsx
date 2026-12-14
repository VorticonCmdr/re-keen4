import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import { GameApp } from './player/GameApp';

createRoot(document.getElementById('game-root')!).render(
  <StrictMode>
    <GameApp />
  </StrictMode>,
);
