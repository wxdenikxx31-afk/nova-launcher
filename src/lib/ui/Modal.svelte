<script lang="ts">
  import type { Snippet } from 'svelte';
  import { cubicOut } from 'svelte/easing';
  import { fade } from 'svelte/transition';

  interface Props {
    onclose: () => void;
    width?: number;
    align?: 'center' | 'top';
    label: string;
    children: Snippet;
  }

  let { onclose, width = 480, align = 'center', label, children }: Props = $props();

  let panel: HTMLDivElement;

  function enter(_: Element) {
    return {
      duration: 300,
      easing: (t: number) => 1 - Math.pow(1 - t, 4),
      css: (t: number, u: number) => `opacity:${t};transform:translateY(${u * 12}px) scale(${0.97 + 0.03 * t})`,
    };
  }

  function leave(_: Element) {
    return {
      duration: 160,
      easing: cubicOut,
      css: (t: number) => `opacity:${t};transform:scale(${0.98 + 0.02 * t})`,
    };
  }

  $effect(() => {
    const prev = document.activeElement as HTMLElement | null;
    (panel.querySelector<HTMLElement>('[data-autofocus]') ?? panel.querySelector<HTMLElement>('input, button'))?.focus();
    return () => prev?.focus?.();
  });

  function keydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      e.stopPropagation();
      onclose();
    }
    if (e.key !== 'Tab') return;
    const items = [...panel.querySelectorAll<HTMLElement>('button, input, [tabindex="0"]')].filter((el) => !el.hasAttribute('disabled'));
    if (!items.length) return;
    const first = items[0];
    const last = items[items.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
</script>

<div class="layer {align}">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scrim" transition:fade={{ duration: 200 }} onclick={onclose}></div>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="panel"
    bind:this={panel}
    style:width="{width}px"
    role="dialog"
    aria-modal="true"
    aria-label={label}
    tabindex="-1"
    onkeydown={keydown}
    in:enter
    out:leave
  >
    {@render children()}
  </div>
</div>

<style>
  .layer {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: grid;
    justify-items: center;
    align-items: center;
  }

  .layer.top {
    align-items: start;
    padding-top: 86px;
  }

  .scrim {
    position: absolute;
    inset: 0;
    background: rgb(5 5 7 / 0.72);
  }

  .panel {
    position: relative;
    max-width: calc(100vw - 48px);
    border-radius: var(--r-panel);
    background: var(--raised);
    box-shadow:
      inset 0 0 0 1px var(--line-2),
      0 40px 100px -20px rgb(0 0 0 / 0.85);
  }

  .panel:focus {
    outline: none;
  }
</style>
