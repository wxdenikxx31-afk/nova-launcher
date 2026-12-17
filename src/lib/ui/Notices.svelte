<script lang="ts">
  import { BellOff, Download, Gamepad2, Newspaper, ShieldCheck } from '@lucide/svelte';
  import { app } from '$lib/state/app.svelte';
  import { ago } from '$lib/format';
  import { outside, pop } from './popover';

  const icons = { update: Download, news: Newspaper, game: Gamepad2, security: ShieldCheck };

  $effect(() => () => app.markAllRead());
</script>

<div class="panel" transition:pop use:outside={() => (app.noticesOpen = false)} role="dialog" aria-label="Уведомления">
  <header>
    <span class="title">Уведомления</span>
    {#if app.unread}
      <button class="btn btn-quiet btn-sm" onclick={() => app.markAllRead()}>Прочитать все</button>
    {/if}
  </header>

  {#if app.notices.length}
    <ul>
      {#each app.notices as n (n.id)}
        {@const Icon = icons[n.icon]}
        <li class:unread={!n.read}>
          <span class="ico i-{n.icon}"><Icon size={16} /></span>
          <div class="body">
            <div class="head">
              <span class="t">{n.title}</span>
              <span class="at">{ago(new Date(n.at).toISOString())}</span>
            </div>
            <p>{n.text}</p>
          </div>
        </li>
      {/each}
    </ul>
  {:else}
    <div class="empty">
      <BellOff size={22} />
      <span>Пока тихо</span>
    </div>
  {/if}
</div>

<style>
  .panel {
    position: absolute;
    top: calc(100% + 8px);
    right: -6px;
    z-index: 40;
    width: 360px;
    overflow: hidden;
    border-radius: var(--r-panel);
    background: var(--raised);
    box-shadow:
      inset 0 0 0 1px var(--line-2),
      0 24px 60px -12px rgb(0 0 0 / 0.7);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 48px;
    padding: 0 8px 0 16px;
    border-bottom: 1px solid var(--line);
  }

  .title {
    font-weight: 600;
  }

  ul {
    max-height: 380px;
    margin: 0;
    padding: 6px;
    overflow: auto;
    list-style: none;
  }

  li {
    position: relative;
    display: flex;
    gap: 12px;
    padding: 12px 10px;
    border-radius: var(--r-panel);
    transition: background-color 140ms ease;
  }

  li:hover {
    background: rgb(var(--hl-rgb) / 0.035);
  }

  li.unread::before {
    content: '';
    position: absolute;
    top: 20px;
    right: 12px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--nova);
  }

  .ico {
    flex: none;
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: var(--r);
    color: var(--fg-2);
    background: rgb(var(--hl-rgb) / 0.05);
  }

  .i-update {
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.1);
  }

  .i-game {
    color: var(--ok);
    background: rgb(61 220 151 / 0.1);
  }

  .body {
    min-width: 0;
    padding-right: 14px;
  }

  .head {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .t {
    overflow: hidden;
    font-size: 13px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .at {
    flex: none;
    font-size: 11px;
    color: var(--fg-3);
  }

  p {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: var(--fg-3);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .empty {
    display: grid;
    justify-items: center;
    gap: 8px;
    padding: 40px 0;
    color: var(--fg-3);
  }
</style>
