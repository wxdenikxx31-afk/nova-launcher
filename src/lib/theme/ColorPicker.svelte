<script lang="ts">
  import { untrack } from 'svelte';
  import { isHex, parseHex, toHex } from './theme';

  let { value, onchange, swatches = [] }: { value: string; onchange: (hex: string) => void; swatches?: string[] } = $props();

  type HSV = { h: number; s: number; v: number };

  function toHsv(hex: string): HSV {
    const [r, g, b] = (parseHex(hex) ?? [0, 0, 0]).map((x) => x / 255);
    const max = Math.max(r, g, b);
    const d = max - Math.min(r, g, b);
    let h = 0;
    if (d) {
      if (max === r) h = ((g - b) / d) % 6;
      else if (max === g) h = (b - r) / d + 2;
      else h = (r - g) / d + 4;
      h *= 60;
      if (h < 0) h += 360;
    }
    return { h, s: max ? d / max : 0, v: max };
  }

  function fromHsv({ h, s, v }: HSV): string {
    const f = (n: number) => {
      const k = (n + h / 60) % 6;
      return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
    };
    return toHex([f(5) * 255, f(3) * 255, f(1) * 255]);
  }

  const initial = untrack(() => value);
  let hsv = $state<HSV>(toHsv(initial));
  let text = $state(initial);
  let last = initial;

  $effect(() => {
    if (value !== last) {
      last = value;
      const next = toHsv(value);
      if (next.s === 0 || next.v === 0) next.h = hsv.h;
      hsv = next;
      text = value;
    }
  });

  function emit() {
    const hex = fromHsv(hsv);
    last = hex;
    text = hex;
    onchange(hex);
  }

  function drag(e: PointerEvent, apply: (x: number, y: number) => void) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const move = (ev: PointerEvent) => {
      const r = el.getBoundingClientRect();
      apply(Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (ev.clientY - r.top) / r.height)));
      emit();
    };
    move(e);
    const up = () => {
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', up);
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', up);
  }

  function key(e: KeyboardEvent, axis: 'sv' | 'h') {
    const step = e.shiftKey ? 0.1 : 0.02;
    const map: Record<string, () => void> = axis === 'h'
      ? { ArrowLeft: () => (hsv.h = (hsv.h + 360 - step * 360) % 360), ArrowRight: () => (hsv.h = (hsv.h + step * 360) % 360) }
      : {
          ArrowLeft: () => (hsv.s = Math.max(0, hsv.s - step)),
          ArrowRight: () => (hsv.s = Math.min(1, hsv.s + step)),
          ArrowUp: () => (hsv.v = Math.min(1, hsv.v + step)),
          ArrowDown: () => (hsv.v = Math.max(0, hsv.v - step)),
        };
    if (map[e.key]) {
      e.preventDefault();
      map[e.key]();
      emit();
    }
  }

  function typed(e: Event) {
    const raw = (e.currentTarget as HTMLInputElement).value.trim();
    text = raw;
    const hex = raw.startsWith('#') ? raw : '#' + raw;
    if (isHex(hex) && (hex.length === 7 || hex.length === 4)) {
      const norm = toHex(parseHex(hex)!);
      hsv = toHsv(norm);
      last = norm;
      onchange(norm);
    }
  }
</script>

<div class="picker">
  <div
    class="sv"
    style="--hue: {hsv.h}"
    role="slider"
    tabindex="0"
    aria-label="Насыщенность и яркость"
    aria-valuenow={Math.round(hsv.s * 100)}
    onpointerdown={(e) => drag(e, (x, y) => ((hsv.s = x), (hsv.v = 1 - y)))}
    onkeydown={(e) => key(e, 'sv')}
  >
    <span class="knob" style="left: {hsv.s * 100}%; top: {(1 - hsv.v) * 100}%; background: {fromHsv(hsv)}"></span>
  </div>
  <div
    class="hue"
    role="slider"
    tabindex="0"
    aria-label="Оттенок"
    aria-valuenow={Math.round(hsv.h)}
    onpointerdown={(e) => drag(e, (x) => (hsv.h = Math.min(359.9, x * 360)))}
    onkeydown={(e) => key(e, 'h')}
  >
    <span class="knob" style="left: {(hsv.h / 360) * 100}%; background: hsl({hsv.h} 100% 50%)"></span>
  </div>
  <div class="foot">
    <span class="chip" style="background: {value}"></span>
    <input class="hex mono" value={text} oninput={typed} maxlength="7" spellcheck="false" aria-label="HEX-код цвета" />
    {#if swatches.length}
      <div class="swatches">
        {#each swatches as s (s)}
          <button class="sw" class:on={s === value} style="background: {s}" title={s} aria-label={s} onclick={() => onchange(s)}></button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .picker {
    display: grid;
    gap: 10px;
    width: 100%;
    max-width: 420px;
  }

  .sv {
    position: relative;
    height: 132px;
    border-radius: var(--r-panel);
    background:
      linear-gradient(to top, #000, transparent),
      linear-gradient(to right, #fff, hsl(var(--hue) 100% 50%));
    cursor: crosshair;
    touch-action: none;
  }

  .hue {
    position: relative;
    height: 12px;
    border-radius: 99px;
    background: linear-gradient(90deg, #f00, #ff0 17%, #0f0 33%, #0ff 50%, #00f 67%, #f0f 83%, #f00);
    cursor: ew-resize;
    touch-action: none;
  }

  .sv:focus-visible,
  .hue:focus-visible {
    outline: 2px solid var(--nova);
    outline-offset: 2px;
  }

  .knob {
    position: absolute;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    box-shadow:
      0 0 0 2px #fff,
      0 1px 6px rgb(0 0 0 / 0.5);
    transform: translate(-50%, -50%);
    pointer-events: none;
  }

  .hue .knob {
    top: 50%;
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .chip {
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: var(--r);
    box-shadow: inset 0 0 0 1px var(--line-2);
  }

  .hex {
    width: 92px;
    height: 28px;
    padding: 0 8px;
    border: 0;
    border-radius: var(--r);
    background: var(--raised);
    color: var(--fg);
    font-size: 12.5px;
    text-transform: uppercase;
    box-shadow: inset 0 0 0 1px var(--line-2);
    user-select: text;
  }

  .hex:focus {
    outline: none;
    box-shadow: inset 0 0 0 1px var(--nova);
  }

  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-left: 4px;
  }

  .sw {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.25);
    transition: transform 120ms var(--ease);
  }

  .sw:hover {
    transform: scale(1.12);
  }

  .sw.on {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 3px var(--fg);
  }
</style>
