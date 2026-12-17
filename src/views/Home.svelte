<script lang="ts">
  import { onMount } from 'svelte';
  import { RefreshCw } from '@lucide/svelte';
  import { cubicIn, cubicOut } from 'svelte/easing';
  import { bridge, type ChangelogRelease } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { ago, dateShort, num, plural, waitTime } from '$lib/format';
  import BrandIcon from '$lib/ui/BrandIcon.svelte';
  import ServersGrid from '$lib/ui/ServersGrid.svelte';

  const SLIDE_MS = 8000;

  const slides = $derived(app.news.slice(0, 3));
  const rest = $derived(app.news.slice(3, 6));

  let index = $state(0);
  let hovering = $state(false);
  let release = $state<ChangelogRelease | null>(null);
  let now = $state(Date.now());

  const event = $derived(app.news.find((n) => n.endsAt && Date.parse(n.endsAt) > now));

  onMount(() => {
    bridge.net.changelog(1, 1).then((r) => (release = r.items[0] ?? null));
    const t = setInterval(() => (now = Date.now()), 30_000);
    return () => clearInterval(t);
  });

  $effect(() => {
    if (hovering || app.serversOpen || slides.length < 2) return;
    const t = setTimeout(() => (index = (index + 1) % slides.length), SLIDE_MS);
    return () => clearTimeout(t);
  });

  function left(to: string) {
    const m = Math.max(0, Math.floor((Date.parse(to) - now) / 60000));
    const d = Math.floor(m / 1440);
    const h = Math.floor((m % 1440) / 60);
    return d ? `${d} д ${h} ч` : `${h} ч ${m % 60} мин`;
  }

  function swap(_node: Element, { show }: { show: boolean }) {
    return {
      duration: show ? 220 : 200,
      easing: show ? cubicOut : cubicIn,
      css: (t: number) => `opacity: ${t}; transform: translateY(${(1 - t) * 10}px) scale(${0.98 + t * 0.02})`,
    };
  }

  const isDateVer = (v: string) => /^\d{1,2}\.\d{1,2}$/.test(v);

  const topServers = $derived.by(() => {
    if (app.servers.length <= 3) return app.servers;
    const fav = new Set(app.settings.favorites);
    return [...app.servers]
      .sort((a, b) => {
        const ra = a.id === app.selectedId ? 0 : fav.has(a.id) ? 1 : 2;
        const rb = b.id === app.selectedId ? 0 : fav.has(b.id) ? 1 : 2;
        return ra - rb || a.id - b.id;
      })
      .slice(0, 3);
  });

  const counts = $derived.by(() => {
    const c = { added: 0, fixed: 0, changed: 0 };
    for (const e of release?.entries ?? []) c[e.type]++;
    return c;
  });
</script>

<div class="home">
  <section
    class="hero"
    onpointerenter={() => (hovering = true)}
    onpointerleave={() => (hovering = false)}
    aria-roledescription="carousel"
    aria-label="Главные новости"
  >
    {#if slides.length}
      {#each slides as s, i (s.slug)}
        <img class="shot" class:on={i === index} src={s.img} alt="" />
      {/each}
      <div class="scrim"></div>

      {#key index}
        {@const s = slides[index]}
        <div class="copy">
          <span class="kicker">{s.category}, {ago(s.date)}</span>
          <h1>{s.title}</h1>
          <p>{s.description}</p>
          <button class="btn btn-secondary btn-lg" onclick={() => app.openArticle(s.slug)}>Читать новость</button>
        </div>
      {/key}

      <div class="segs" role="tablist">
        {#each slides as s, i (s.slug)}
          <button
            class="seg"
            class:on={i === index}
            class:hold={hovering}
            role="tab"
            aria-selected={i === index}
            aria-label={s.title}
            style="--ms: {SLIDE_MS}ms"
            onclick={() => (index = i)}
          ><span></span></button>
        {/each}
      </div>
    {:else}
      <div class="skeleton fill"></div>
    {/if}
  </section>

  {#if app.serversOpen}
    <div class="swap" in:swap={{ show: true }} out:swap={{ show: false }}><ServersGrid /></div>
  {/if}

  <aside class="side">
    <section class="panel block">
      <header>
        <h2>Сервера</h2>
        <span class="srv-actions">
          <button class="icon-btn" aria-label="Обновить" onclick={() => app.refreshServers()}><RefreshCw size={14} strokeWidth={1.6} /></button>
        </span>
      </header>
      {#each topServers as s (s.id)}
        {@const load = s.online / (s.maxPlayers || 1)}
        <button class="srv" class:current={s.id === app.selectedId} onclick={() => app.selectServer(s.id)}>
          <span class="srv-top">
            <span class="srv-name">{s.name}</span>
            <span class="srv-on tnum">{num(s.online)}</span>
          </span>
          <span class="meter"><span style:transform="scaleX({load})" class:hot={load > 0.9}></span></span>
          <span class="srv-note">
            {#if s.queue}<span class="wait">Очередь {waitTime(s.queue)}</span>{:else if s.recommended}<span class="rec">Рекомендуем новичкам</span>{:else}Без очереди{/if}
          </span>
        </button>
      {:else}
        {#each [0, 1, 2] as i (i)}<div class="skeleton srv-sk"></div>{/each}
      {/each}
    </section>

    {#if release}
      <button class="panel block release" onclick={() => app.go('changelog')}>
        <span class="caption">
          {isDateVer(release.version) ? `Обновление от ${release.version}` : `Обновление ${release.version}, ${dateShort(release.publishedAt)}`}
        </span>
        <span class="rel-title">{release.title}</span>
        <span class="rel-counts tnum">
          <span><b class="c-add">{counts.added}</b> {plural(counts.added, 'новое', 'новых', 'новых')}</span>
          <span><b class="c-chg">{counts.changed}</b> {plural(counts.changed, 'изменение', 'изменения', 'изменений')}</span>
          <span><b class="c-fix">{counts.fixed}</b> {plural(counts.fixed, 'исправление', 'исправления', 'исправлений')}</span>
        </span>
      </button>
    {/if}

    {#if event}
      <button class="panel event" onclick={() => app.openArticle(event.slug)}>
        <img src={event.img} alt="" />
        <span class="ev-body">
          <span class="caption ev-live">Идёт событие</span>
          <span class="ev-title">{event.title}</span>
          <span class="ev-left tnum">Осталось {left(event.endsAt!)}</span>
        </span>
      </button>
    {/if}

    <div class="socials">
      {#if app.links.discord}
        <button class="btn btn-secondary soc" onclick={() => app.open('discord')}><BrandIcon name="discord" size={16} /> Discord</button>
      {/if}
      {#if app.links.telegram}
        <button class="btn btn-secondary soc" onclick={() => app.open('telegram')}><BrandIcon name="telegram" size={15} /> Telegram</button>
      {/if}
    </div>
  </aside>

  <section class="feed">
    <header>
      <h2>Свежее</h2>
      <span class="feed-actions">
        <button class="icon-btn" aria-label="Обновить новости" disabled={app.newsLoading} onclick={() => app.refreshNews(true)}>
          <RefreshCw size={14} strokeWidth={1.6} class={app.newsLoading ? 'is-spinning' : ''} />
        </button>
        <button class="more" onclick={() => app.go('news')}>Все новости</button>
      </span>
    </header>
    <div class="cards">
      {#each rest as n (n.slug)}
        <button class="news" onclick={() => app.openArticle(n.slug)}>
          <img src={n.img} alt="" loading="lazy" />
          <span class="n-body">
            <span class="n-title">{n.title}</span>
            <span class="caption">{n.category}, {dateShort(n.date)}</span>
          </span>
        </button>
      {:else}
        {#if app.newsLoading || !app.ready}
          {#each [0, 1, 2] as i (i)}<div class="skeleton news-sk"></div>{/each}
        {:else}
          <div class="feed-empty">
            <span>{app.newsOk ? 'Свежих новостей пока нет' : 'Не удалось загрузить новости'}</span>
            <button class="btn btn-secondary btn-sm" onclick={() => app.refreshNews(true)}>Повторить</button>
          </div>
        {/if}
      {/each}
    </div>
  </section>
</div>

<style>
  .feed-actions {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .feed-empty {
    display: flex;
    grid-column: 1 / -1;
    align-items: center;
    gap: 14px;
    color: var(--fg-3);
    font-size: 13px;
  }

  .home {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 272px;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 16px;
    height: 100%;
    padding: 16px 24px 20px;
  }

  h2 {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }

  .hero {
    grid-area: 1 / 1 / 2 / 2;
    position: relative;
    overflow: hidden;
    border-radius: var(--r-panel);
    background: var(--panel);
    isolation: isolate;
  }

  .shot {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 35%;
    opacity: 0;
    transition: opacity 600ms var(--ease);
    z-index: -2;
  }

  .shot.on {
    opacity: 1;
  }

  .scrim {
    position: absolute;
    inset: 0;
    z-index: -1;
    background:
      linear-gradient(90deg, rgb(var(--bg-deep-rgb) / 0.88), rgb(var(--bg-deep-rgb) / 0.5) 45%, rgb(var(--bg-deep-rgb) / 0) 75%),
      linear-gradient(0deg, rgb(var(--bg-deep-rgb) / 0.6), rgb(var(--bg-deep-rgb) / 0) 50%);
  }

  .copy {
    position: absolute;
    left: 32px;
    bottom: 32px;
    max-width: 440px;
    animation: copy var(--slow) var(--ease) both;
  }

  @keyframes copy {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  .kicker {
    font-size: 12.5px;
    color: var(--nova);
  }

  h1 {
    margin: 8px 0 8px;
    font-size: 32px;
    line-height: 36px;
    font-weight: 600;
    letter-spacing: -0.015em;
    text-wrap: balance;
  }

  .copy p {
    margin: 0 0 20px;
    font-size: 14px;
    color: var(--fg-2);
    text-wrap: pretty;
  }

  .segs {
    position: absolute;
    right: 24px;
    bottom: 24px;
    display: flex;
    gap: 4px;
  }

  .seg {
    display: grid;
    align-items: center;
    width: 32px;
    height: 16px;
  }

  .seg span {
    position: relative;
    height: 2px;
    overflow: hidden;
    background: rgb(var(--hl-rgb) / 0.25);
  }

  .seg span::after {
    content: '';
    position: absolute;
    inset: 0;
    background: var(--fg);
    transform: scaleX(0);
    transform-origin: left;
  }

  .seg.on span::after {
    animation: seg var(--ms) linear forwards;
  }

  .seg.hold span::after {
    animation-play-state: paused;
  }

  @keyframes seg {
    to {
      transform: scaleX(1);
    }
  }

  .fill {
    position: absolute;
    inset: 0;
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: 12px;
    grid-area: 1 / 2 / 3 / 3;
    min-height: 0;
  }

  .block {
    padding: 12px;
  }

  .block header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 28px;
    margin: -4px -4px 4px 4px;
  }

  .swap {
    grid-area: 1 / 1 / 3 / 3;
    position: relative;
    z-index: 3;
    min-height: 0;
  }

  .feed {
    grid-area: 2 / 1 / 3 / 2;
  }

  .srv-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .srv {
    display: grid;
    gap: 6px;
    width: 100%;
    padding: 8px;
    border-radius: var(--r);
    text-align: left;
    transition: background-color var(--fast) var(--ease);
  }

  .srv:hover {
    background: rgb(var(--hl-rgb) / 0.03);
  }

  .srv.current {
    background: var(--raised);
  }

  .srv-top {
    display: flex;
    justify-content: space-between;
  }

  .srv-name {
    font-weight: 600;
  }

  .current .srv-name {
    color: var(--nova);
  }

  .srv-on {
    font-size: 13px;
    color: var(--fg-2);
  }

  .meter {
    position: relative;
    height: 2px;
    overflow: hidden;
    background: var(--line-2);
  }

  .meter span {
    position: absolute;
    inset: 0;
    background: var(--ok);
    transform-origin: left;
    transition: transform 600ms var(--ease);
  }

  .meter span.hot {
    background: var(--warn);
  }

  .srv-note {
    font-size: 12px;
    line-height: 16px;
    color: var(--fg-3);
  }

  .wait {
    color: var(--warn);
  }

  .rec {
    color: var(--nova);
  }

  .srv-sk {
    height: 52px;
    margin-top: 4px;
  }

  .release {
    display: grid;
    gap: 4px;
    padding: 12px 16px;
    text-align: left;
    transition: background-color var(--fast) var(--ease);
  }

  .release:hover {
    background: var(--raised);
  }

  .rel-title {
    font-size: 15px;
    font-weight: 600;
  }

  .rel-counts {
    display: grid;
    gap: 2px;
    margin-top: 4px;
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .rel-counts b {
    font-weight: 600;
  }

  .c-add {
    color: var(--ok);
  }

  .c-chg {
    color: var(--nova);
  }

  .c-fix {
    color: #7fb2e5;
  }

  .event {
    position: relative;
    flex: 1;
    min-height: 104px;
    overflow: hidden;
    text-align: left;
    isolation: isolate;
  }

  .event img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    z-index: -2;
    opacity: 0.55;
    transition: opacity var(--mid) var(--ease);
  }

  .event:hover img {
    opacity: 0.7;
  }

  .event::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(0deg, rgb(var(--bg-deep-rgb) / 0.95), rgb(var(--bg-deep-rgb) / 0.2));
  }

  .ev-body {
    position: absolute;
    left: 16px;
    right: 16px;
    bottom: 12px;
    display: grid;
    gap: 2px;
  }

  .ev-live {
    color: #f07b7e;
  }

  .ev-title {
    font-size: 14px;
    font-weight: 600;
  }

  .ev-left {
    font-size: 12.5px;
    color: var(--fg-2);
  }

  .socials {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: auto;
  }

  .soc {
    color: var(--fg-2);
  }

  .feed header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  .more {
    font-size: 12.5px;
    color: var(--fg-3);
    transition: color var(--fast) var(--ease);
  }

  .more:hover {
    color: var(--fg);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .news {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px;
    border-radius: var(--r-panel);
    text-align: left;
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--line);
    transition: background-color var(--fast) var(--ease);
  }

  .news:hover {
    background: var(--raised);
  }

  .news img {
    flex: none;
    width: 64px;
    height: 56px;
    border-radius: var(--r);
    object-fit: cover;
  }

  .n-body {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .n-title {
    font-size: 13px;
    font-weight: 500;
    line-height: 18px;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .news-sk {
    height: 72px;
  }

  @media (max-width: 1140px) {
    .cards {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .cards > :nth-child(3) {
      display: none;
    }
  }

  @media (max-height: 700px) {
    .srv {
      padding: 6px 8px;
    }

    .srv-note {
      display: none;
    }
  }
</style>
