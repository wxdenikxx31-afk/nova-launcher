<script lang="ts">
  import { flip } from 'svelte/animate';
  import { cubicOut } from 'svelte/easing';
  import { CircleCheck, Info, TriangleAlert, X } from '@lucide/svelte';
  import { app } from '$lib/state/app.svelte';

  const icons = { success: CircleCheck, info: Info, error: TriangleAlert };

  const enter = (_: Element) => ({
    duration: 320,
    easing: cubicOut,
    css: (t: number, u: number) => `opacity:${t};transform:translateY(${u * 14}px) scale(${0.96 + 0.04 * t})`,
  });
  const leave = (_: Element) => ({
    duration: 200,
    easing: cubicOut,
    css: (t: number, u: number) => `opacity:${t};transform:translateX(${u * 28}px)`,
  });
</script>

<div class="toasts" aria-live="polite">
  {#each app.toasts as t (t.id)}
    {@const Icon = icons[t.kind]}
    <div class="toast k-{t.kind}" in:enter out:leave animate:flip={{ duration: 260, easing: cubicOut }}>
      <span class="ico"><Icon size={17} /></span>
      <div class="txt">
        <div class="title">{t.title}</div>
        {#if t.text}<div class="text">{t.text}</div>{/if}
      </div>
      {#if t.action}
        <button
          class="btn btn-secondary btn-sm"
          onclick={() => {
            t.action?.run();
            app.dismiss(t.id);
          }}>{t.action.label}</button
        >
      {/if}
      <button class="x" aria-label="Закрыть" onclick={() => app.dismiss(t.id)}><X size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 24px;
    bottom: calc(var(--dock) + 16px);
    z-index: 80;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
    pointer-events: none;
  }

  .toast {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 360px;
    padding: 12px 12px 12px 14px;
    border-radius: var(--r-panel);
    background: var(--raised-2);
    box-shadow:
      inset 0 0 0 1px var(--line-2),
      0 18px 50px -12px rgb(0 0 0 / 0.7);
    pointer-events: auto;
  }

  .ico {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: var(--r);
  }

  .k-success .ico {
    color: var(--ok);
    background: rgb(61 220 151 / 0.12);
  }

  .k-info .ico {
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.1);
  }

  .k-error .ico {
    color: var(--bad);
    background: rgb(255 100 100 / 0.12);
  }

  .txt {
    flex: 1;
    min-width: 0;
  }

  .title {
    font-size: 13.5px;
    font-weight: 650;
  }

  .text {
    margin-top: 1px;
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .x {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: var(--r);
    color: var(--fg-3);
    transition:
      color 140ms ease,
      background-color 140ms ease;
  }

  .x:hover {
    color: var(--fg);
    background: rgb(var(--hl-rgb) / 0.06);
  }
</style>
