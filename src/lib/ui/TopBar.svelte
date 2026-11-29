<script lang="ts">
  import { Bell, Download, Minus, Square, X } from '@lucide/svelte';
  import { bridge } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { num } from '$lib/format';
  import Notices from './Notices.svelte';

</script>

<header class="bar" data-tauri-drag-region>
  <span class="drag" data-tauri-drag-region></span>

  <span class="online tnum" title="Игроков на всех серверах">
    <span class="dot" class:off={!app.serversOk}></span>
    {app.serversOk ? num(app.online) : '—'} онлайн
  </span>

  {#if app.update}
    <button class="upd" onclick={() => app.installUpdate()} disabled={app.update.busy}>
      <Download size={15} strokeWidth={1.8} />
      {app.update.busy ? 'Обновляем…' : `Обновить до ${app.update.version}`}
    </button>
  {/if}

  <div class="bell">
    <button class="icon-btn" class:lit={app.noticesOpen} aria-label="Уведомления" onclick={() => (app.noticesOpen = !app.noticesOpen)}>
      <Bell size={17} strokeWidth={1.6} />
      {#if app.unread}<span class="count tnum">{app.unread}</span>{/if}
    </button>
    {#if app.noticesOpen}<Notices />{/if}
  </div>

  <div class="win">
    <button class="wbtn" aria-label="Свернуть" onclick={() => bridge.app.minimize()}><Minus size={16} strokeWidth={1.6} /></button>
    {#if bridge.runtime === 'tauri'}
      <button class="wbtn" aria-label="Развернуть" onclick={() => bridge.app.toggleMaximize()}><Square size={12} strokeWidth={1.6} /></button>
    {/if}
    <button class="wbtn close" aria-label="Закрыть" onclick={() => bridge.app.close()}><X size={17} strokeWidth={1.6} /></button>
  </div>
</header>

<style>
  .bar {
    position: relative;
    z-index: 20;
    display: flex;
    align-items: center;
    gap: 8px;
    height: var(--head);
    padding-left: 24px;
    box-shadow: inset 0 -1px 0 var(--line);
  }

  .upd {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 12px;
    font-size: 12.5px;
    font-weight: 600;
    border-radius: var(--r);
    color: var(--nova-ink);
    background: var(--nova);
    transition: background var(--fast) var(--ease);
  }

  .upd:hover:not(:disabled) {
    background: var(--nova-hi);
  }

  .upd:disabled {
    opacity: 0.7;
    cursor: progress;
  }

  .drag {
    flex: 1;
    align-self: stretch;
  }

  .online {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    font-size: 12.5px;
    color: var(--fg-2);
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--ok);
  }

  .dot.off {
    background: var(--fg-3);
  }

  .bell {
    position: relative;
  }

  .icon-btn.lit {
    color: var(--fg);
    background: var(--raised);
  }

  .count {
    position: absolute;
    top: 3px;
    right: 2px;
    min-width: 14px;
    height: 14px;
    padding: 0 3px;
    border-radius: var(--r);
    font-size: 10px;
    font-weight: 700;
    line-height: 14px;
    color: var(--nova-ink);
    background: var(--nova);
  }

  .win {
    display: flex;
    align-self: stretch;
    margin-left: 8px;
    box-shadow: inset 1px 0 0 var(--line);
  }

  .wbtn {
    display: grid;
    place-items: center;
    width: 46px;
    color: var(--fg-3);
    transition:
      background-color var(--fast) var(--ease),
      color var(--fast) var(--ease);
  }

  .wbtn:hover {
    color: var(--fg);
    background: var(--raised);
  }

  .wbtn.close:hover {
    color: #fff;
    background: #c42b1c;
  }
</style>
