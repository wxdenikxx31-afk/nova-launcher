<script lang="ts">
  import { onMount } from 'svelte';
  import { bridge } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { applyTheme } from '$lib/theme/theme';
  import CollabSplash from '$lib/ui/CollabSplash.svelte';
  import Sidebar from '$lib/ui/Sidebar.svelte';
  import TopBar from '$lib/ui/TopBar.svelte';
  import PlayDock from '$lib/ui/PlayDock.svelte';
  import QueueDialog from '$lib/ui/QueueDialog.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import Winter from '$lib/ui/Winter.svelte';
  import Home from './views/Home.svelte';
  import News from './views/News.svelte';
  import Changelog from './views/Changelog.svelte';
  import Mods from './views/Mods.svelte';
  import Profile from './views/Profile.svelte';
  import Settings from './views/Settings.svelte';
  import Auth from './views/Auth.svelte';
  import Article from './views/Article.svelte';

  const views = { home: Home, news: News, changelog: Changelog, mods: Mods, profile: Profile, settings: Settings, auth: Auth };

  let splash = $state(true);
  let intro = $state(true);
  let systemReduced = $state(false);

  const reduced = $derived(
    app.settings.motion === 'reduced' || (app.settings.motion === 'system' && systemReduced),
  );
  const View = $derived(views[app.view]);

  $effect(() => {
    document.documentElement.dataset.motion = reduced ? 'reduced' : 'full';
  });

  $effect(() => {
    if (app.ready || app.settings.theme) applyTheme(app.settings.theme);
  });

  $effect(() => {
    document.documentElement.dataset.paused = String(app.windowHidden);
  });

  onMount(() => {
    const mq = matchMedia('(prefers-reduced-motion: reduce)');
    systemReduced = mq.matches;
    mq.onchange = () => (systemReduced = mq.matches);
    app.boot();

    const block = (e: MouseEvent) => import.meta.env.PROD && e.preventDefault();
    window.addEventListener('contextmenu', block);
    return () => {
      window.removeEventListener('contextmenu', block);
      app.dispose();
    };
  });
</script>

<div class="shell" class:intro>
  <Sidebar logoVisible={!splash} {reduced} />

  <div class="main">
    <TopBar />
    <main>
      {#key app.view}
        <div class="view">
          <View />
        </div>
      {/key}
      {#if app.article}
        <Article slug={app.article} />
      {/if}
    </main>
    {#if app.view !== 'auth'}
      <PlayDock />
    {/if}
  </div>
</div>

<Winter {reduced} />

{#if app.queueFor}
  <QueueDialog server={app.queueFor} />
{/if}
<Toasts />

{#if splash}
  <CollabSplash
    ready={app.ready}
    {reduced}
    onpaint={() => void bridge.app.windowReady()}
    onreveal={() => (intro = false)}
    onfinish={() => (splash = false)}
  />
{/if}

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--side) minmax(0, 1fr);
    height: 100vh;
    overflow: hidden;
  }

  .main {
    display: grid;
    grid-template-rows: var(--head) minmax(0, 1fr) auto;
    min-width: 0;
    min-height: 0;
  }

  main {
    position: relative;
    display: grid;
    min-height: 0;
  }

  .view {
    grid-area: 1 / 1;
    min-height: 0;
    overflow: hidden;
    animation: enter var(--slow) var(--ease) both;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .shell.intro .main,
  .shell.intro :global(.side nav),
  .shell.intro :global(.side .links),
  .shell.intro :global(.side .foot) {
    opacity: 0;
  }

  .main,
  .shell :global(.side nav),
  .shell :global(.side .links),
  .shell :global(.side .foot) {
    transition: opacity 360ms var(--ease) 80ms;
  }
</style>
