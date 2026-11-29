import { cubicOut } from 'svelte/easing';
import type { TransitionConfig } from 'svelte/transition';

export function pop(node: Element, { origin = 'top right', y = -6, duration = 180 } = {}): TransitionConfig {
  (node as HTMLElement).style.transformOrigin = origin;
  return {
    duration,
    easing: cubicOut,
    css: (t) => `opacity:${t};transform:translateY(${(1 - t) * y}px) scale(${0.96 + 0.04 * t})`,
  };
}

export function rise(node: Element, { delay = 0, y = 10, duration = 420 } = {}): TransitionConfig {
  return {
    delay,
    duration,
    easing: (t) => 1 - Math.pow(1 - t, 4),
    css: (t, u) => `opacity:${t};transform:translateY(${u * y}px);filter:blur(${u * 4}px)`,
  };
}

export function outside(node: HTMLElement, cb: () => void) {
  const scope = node.parentElement ?? node;
  const handler = (e: PointerEvent) => {
    if (!scope.contains(e.target as Node)) cb();
  };
  const key = (e: KeyboardEvent) => e.key === 'Escape' && cb();
  setTimeout(() => {
    document.addEventListener('pointerdown', handler, true);
    document.addEventListener('keydown', key);
  });
  return {
    destroy() {
      document.removeEventListener('pointerdown', handler, true);
      document.removeEventListener('keydown', key);
    },
  };
}
