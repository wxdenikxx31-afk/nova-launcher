import { createDemoBridge } from './demo';
import { createElectronBridge } from './electron';
import { createTauriBridge } from './tauri';
import { withCore } from './core';
import type { Bridge } from './types';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
    launcher?: Parameters<typeof createElectronBridge>[0];
  }
}

function pick(): Bridge {
  if (window.__TAURI_INTERNALS__) return withCore(createTauriBridge());
  if (window.launcher) return createElectronBridge(window.launcher);
  return createDemoBridge();
}

export const bridge = pick();
export type * from './types';
