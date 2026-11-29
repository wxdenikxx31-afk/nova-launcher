<script lang="ts">
  import { ExternalLink, House, LogIn, Newspaper, ScrollText, Settings, User } from '@lucide/svelte';
  import { app, type View } from '$lib/state/app.svelte';
  import { initials, num } from '$lib/format';
  import LogoSpin from './LogoSpin.svelte';

  let { logoVisible, reduced = false }: { logoVisible: boolean; reduced?: boolean } = $props();

  const nav: { id: View; label: string; icon: typeof House }[] = [
    { id: 'home', label: 'Главная', icon: House },
    { id: 'news', label: 'Новости', icon: Newspaper },
    { id: 'changelog', label: 'Обновления', icon: ScrollText },
    { id: 'profile', label: 'Профиль', icon: User },
  ];

  const links = [
    { key: 'forum', label: 'Форум' },
    { key: 'shop', label: 'Магазин' },
    { key: 'support', label: 'Поддержка' },
  ] as const;

  const active = $derived(app.article ? -1 : nav.findIndex((n) => n.id === app.view));

  function open(id: View) {
    if (id === 'profile' && !app.signedIn) app.requireAuth('profile');
    else app.go(id);
  }
</script>

<aside class="side">
  <div class="brand" data-tauri-drag-region>
    <button class="logo" id="brand-logo" style:opacity={logoVisible ? 1 : 0} onclick={() => app.go('home')} aria-label="На главную">
      <LogoSpin {reduced} />
    </button>
  </div>

  <nav aria-label="Разделы">
    <span class="marker" class:on={active >= 0} style:transform="translateY({Math.max(0, active) * 40}px)"></span>
    {#each nav as n, i (n.id)}
      <button class="item" class:active={i === active} aria-current={i === active ? 'page' : undefined} onclick={() => open(n.id)}>
        <n.icon size={18} strokeWidth={1.6} />
        {n.label}
      </button>
    {/each}
  </nav>

  <div class="links">
    {#each links as l (l.key)}
      {#if app.links[l.key]}
        <button class="link" onclick={() => app.open(l.key)}>
          {l.label}
          <ExternalLink size={13} strokeWidth={1.6} />
        </button>
      {/if}
    {/each}
  </div>

  <div class="foot">
    {#if app.signedIn}
      <button class="account" class:active={app.view === 'profile'} onclick={() => app.go('profile')}>
        <span class="avatar">{initials(app.login)}</span>
        <span class="who">
          <span class="name">{app.login}</span>
          <span class="coins tnum">{app.profile ? `${num(app.profile.coins)} NC` : 'NOVA ID'}</span>
        </span>
      </button>
    {:else}
      <button class="item" onclick={() => app.requireAuth(null)}>
        <LogIn size={18} strokeWidth={1.6} />
        Войти в NOVA ID
      </button>
    {/if}
    <button class="item" class:active={app.view === 'settings'} onclick={() => app.go('settings')}>
      <Settings size={18} strokeWidth={1.6} />
      Настройки
    </button>
  </div>
</aside>

<style>
  .side {
    display: flex;
    flex-direction: column;
    width: var(--side);
    height: 100%;
    padding: 0 12px 12px;
    background: var(--bg-deep);
    box-shadow: inset -1px 0 0 var(--line);
  }

  .brand {
    display: flex;
    align-items: center;
    height: 72px;
    padding: 0 8px;
  }

  .logo {
    width: 88px;
  }

  nav {
    position: relative;
    display: grid;
    margin-top: 8px;
  }

  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 40px;
    padding: 0 12px;
    border-radius: var(--r);
    font-size: 14px;
    font-weight: 500;
    text-align: left;
    color: var(--fg-2);
    transition:
      background-color var(--fast) var(--ease),
      color var(--fast) var(--ease);
  }

  .item :global(svg) {
    flex: none;
    color: var(--fg-3);
    transition: color var(--fast) var(--ease);
  }

  .item:hover {
    color: var(--fg);
    background: rgb(255 255 255 / 0.03);
  }

  .item.active {
    color: var(--fg);
    background: var(--raised);
  }

  .item.active :global(svg) {
    color: var(--nova);
  }

  .marker {
    position: absolute;
    top: 8px;
    left: 0;
    z-index: 1;
    width: 2px;
    height: 24px;
    background: var(--nova);
    opacity: 0;
    transition:
      transform var(--mid) var(--ease),
      opacity var(--fast) linear;
  }

  .marker.on {
    opacity: 1;
  }

  .links {
    display: grid;
    margin-top: 24px;
    padding-top: 16px;
    box-shadow: inset 0 1px 0 var(--line);
  }

  .link {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 32px;
    padding: 0 12px;
    border-radius: var(--r);
    font-size: 13px;
    color: var(--fg-3);
    transition:
      color var(--fast) var(--ease),
      background-color var(--fast) var(--ease);
  }

  .link:hover {
    color: var(--fg);
    background: rgb(255 255 255 / 0.03);
  }

  .foot {
    display: grid;
    gap: 4px;
    margin-top: auto;
    padding-top: 12px;
    box-shadow: inset 0 1px 0 var(--line);
  }

  .account {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 48px;
    padding: 0 8px;
    border-radius: var(--r);
    text-align: left;
    transition: background-color var(--fast) var(--ease);
  }

  .account:hover,
  .account.active {
    background: var(--raised);
  }

  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 32px;
    border-radius: var(--r);
    font-size: 12px;
    font-weight: 700;
    color: var(--nova-ink);
    background: var(--nova);
  }

  .who {
    display: grid;
    min-width: 0;
    line-height: 16px;
  }

  .name {
    overflow: hidden;
    font-size: 13.5px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .coins {
    font-size: 12px;
    color: var(--fg-3);
  }
</style>
