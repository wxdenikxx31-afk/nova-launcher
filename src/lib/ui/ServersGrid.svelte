<script lang="ts">
  import { Check, Copy, Search, Star, X } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import type { Server } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { num, plural, waitTime } from '$lib/format';

  const GAP = 10;
  const MIN_W = 156;
  const MIN_H = 112;
  const MAX_COLS = 6;
  const ROW_MAX = 4; // до стольких серверов показываем широкими строками на всю ширину
  const ASPECT = 1.5; // желаемое соотношение ширины к высоте плитки

  const slug = (s: Server) => s.name.toLowerCase().replace(/[^a-z0-9а-я]/g, '');
  const logoOf = (s: Server) => s.logo || `media/servers/${slug(s)}.svg`;

  let broken = $state<Record<number, boolean>>({});
  let copied = $state<number | null>(null);
  let query = $state('');
  let W = $state(0);
  let H = $state(0);

  const all = $derived([...app.servers].sort((a, b) => a.id - b.id));
  const searchable = $derived(all.length > 8);
  const list = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return q ? all.filter((s) => s.name.toLowerCase().includes(q)) : all;
  });

  const grid = $derived.by(() => {
    const n = list.length;
    if (!n || W < 1 || H < 1) return { w: MIN_W, h: MIN_H, scroll: false, rows: false };
    if (n <= ROW_MAX) {
      const h = Math.max(84, Math.min(170, Math.floor((H - GAP * (n - 1)) / n)));
      return { w: Math.floor(W), h, scroll: h * n + GAP * (n - 1) > H, rows: true };
    }
    let best: { w: number; h: number; score: number } | null = null;
    for (let c = 1; c <= Math.min(n, MAX_COLS); c++) {
      const r = Math.ceil(n / c);
      const w = (W - GAP * (c - 1)) / c;
      const free = (H - GAP * (r - 1)) / r;
      if (w < MIN_W || free < MIN_H) continue;
      const h = Math.min(free, w / 1.05, 280);
      const empty = c * r - n;
      const score = Math.abs(Math.log(w / h / ASPECT)) + (empty / c) * 0.9 + (h < free ? (free - h) / H : 0) * 0.8;
      if (!best || score < best.score) best = { w: Math.floor(w), h: Math.floor(h), score };
    }
    if (best) return { w: best.w, h: best.h, scroll: false, rows: false };
    const room = W - 10; // место под полосу прокрутки
    const c = Math.max(1, Math.min(n, MAX_COLS, Math.floor((room + GAP) / (MIN_W + GAP))));
    const w = Math.floor((room - GAP * (c - 1)) / c);
    return { w, h: Math.max(MIN_H, Math.min(150, w / 1.6)), scroll: true, rows: false };
  });

  const size = $derived(grid.rows ? 'rows' : grid.h >= 168 && grid.w >= 250 ? 'lg' : grid.h < 140 || grid.w < 214 ? 'sm' : 'md');

  async function copy(e: Event, s: Server) {
    e.stopPropagation();
    await navigator.clipboard?.writeText(s.address).catch(() => {});
    copied = s.id;
    setTimeout(() => copied === s.id && (copied = null), 1400);
  }

  function choose(s: Server) {
    if (!s.isOnline) return;
    app.selectServer(s.id);
    app.serversOpen = false;
  }

  onMount(() => {
    const esc = (e: KeyboardEvent) => e.key === 'Escape' && (app.serversOpen = false);
    window.addEventListener('keydown', esc);
    return () => window.removeEventListener('keydown', esc);
  });
</script>

<div class="grid-wrap">
  <header>
    <div class="ttl">
      <h2>Выбор сервера</h2>
      <span class="sum tnum">
        {all.length} {plural(all.length, 'сервер', 'сервера', 'серверов')} · {num(app.online)} {plural(app.online, 'игрок', 'игрока', 'игроков')} онлайн
      </span>
    </div>
    {#if searchable}
      <label class="search">
        <Search size={14} strokeWidth={1.7} />
        <input bind:value={query} placeholder="Найти сервер" spellcheck="false" />
      </label>
    {/if}
    <button class="close" onclick={() => (app.serversOpen = false)} aria-label="Закрыть и вернуться к новостям">
      К новостям <X size={15} strokeWidth={1.8} />
    </button>
  </header>

  <div class="area" bind:clientWidth={W} bind:clientHeight={H}>
    <div
      class="cards {size}"
      class:scroll={grid.scroll}
      role="listbox"
      aria-label="Все серверы"
      style="--w: {grid.w}px; --h: {grid.h}px; --gap: {GAP}px; --logo: {Math.max(44, Math.min(76, grid.h - 40))}px"
    >
      {#each list as s, i (s.id)}
        {@const load = s.online / (s.maxPlayers || 1)}
        {@const current = s.id === app.selectedId}
        {@const fav = app.settings.favorites.includes(s.id)}
        <div
          class="card"
          class:current
          class:off={!s.isOnline}
          style="--i: {i}; --load: {load}"
          role="option"
          tabindex={s.isOnline ? 0 : -1}
          aria-selected={current}
          aria-disabled={!s.isOnline}
          onclick={() => choose(s)}
          onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && (e.preventDefault(), choose(s))}
        >
          <div class="top">
            <span class="logo">
              {#if broken[s.id]}
                <b>{s.name.slice(0, 1)}</b>
              {:else}
                <img src={logoOf(s)} alt="" draggable="false" onerror={() => (broken[s.id] = true)} />
              {/if}
            </span>
            <span class="flags">
              {#if s.multiplier > 1}<span class="mult">x{s.multiplier}</span>{/if}
              {#if s.isNew}<span class="new">NEW</span>{/if}
              <button
                class="fav"
                class:on={fav}
                aria-label={fav ? 'Убрать из избранного' : 'В избранное'}
                onclick={(e) => (e.stopPropagation(), app.toggleFavorite(s.id))}
              >
                <Star size={14} strokeWidth={1.7} fill={fav ? 'currentColor' : 'none'} />
              </button>
            </span>
          </div>

          <div class="name-row">
            <span class="name">{s.name}</span>
            {#if current}<span class="chosen" title="Выбран"><Check size={11} strokeWidth={2.6} />{#if size !== 'sm'} Выбран{/if}</span>{/if}
          </div>

          {#if size === 'lg' || size === 'rows'}
            <span class="addr">
              <span class="mono">{s.address}</span>
              <button class="copy" aria-label="Скопировать адрес" onclick={(e) => copy(e, s)}>
                {#if copied === s.id}<Check size={12} strokeWidth={2.2} />{:else}<Copy size={12} strokeWidth={1.7} />{/if}
              </button>
            </span>
          {/if}

          <div class="load">
            <span class="ticks" class:hot={load > 0.9}></span>
            <span class="count tnum">
              {#if s.isOnline}
                <span><b>{num(s.online)}</b><span class="max">/{num(s.maxPlayers)}</span></span>
                <span class="note" class:wait={s.queue > 0}>{s.queue ? (size === 'sm' ? waitTime(s.queue).replace(/ минут[аы]?$/, ' мин') : `очередь ${waitTime(s.queue)}`) : size === 'sm' ? '' : 'без очереди'}</span>
              {:else}
                <span class="note">Недоступен</span>
              {/if}
            </span>
          </div>
        </div>
      {:else}
        <div class="empty">
          {#if query}Ничего не нашлось{:else}{app.serversOk ? 'Серверов пока нет' : 'Не удалось получить список серверов'}{/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .grid-wrap {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    gap: 14px;
    padding: 18px 20px 20px;
    border-radius: var(--r-panel);
    background:
      radial-gradient(110% 70% at 50% -10%, rgb(var(--nova-rgb) / 0.07), transparent 60%),
      var(--panel);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  header {
    display: flex;
    align-items: center;
    gap: 16px;
    min-height: 32px;
  }

  .ttl {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    margin-right: auto;
  }

  h2 {
    margin: 0;
    font-size: 18px;
    line-height: 22px;
    font-weight: 650;
  }

  .sum {
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 200px;
    height: 32px;
    padding: 0 10px;
    border-radius: var(--r);
    color: var(--fg-3);
    background: rgb(var(--fg-rgb) / 0.03);
    box-shadow: inset 0 0 0 1px var(--line-2);
  }

  .search:focus-within {
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.5);
  }

  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    font: inherit;
    font-size: 13px;
    color: var(--fg);
    background: none;
  }

  .close {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 32px;
    padding: 0 10px 0 12px;
    border-radius: var(--r);
    font-size: 13px;
    color: var(--fg-2);
    box-shadow: inset 0 0 0 1px var(--line-2);
    transition:
      color var(--fast) var(--ease),
      background-color var(--fast) var(--ease);
  }

  .close:hover {
    color: var(--fg);
    background: var(--raised);
  }

  .area {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .cards {
    position: absolute;
    inset: 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-content: center;
    gap: var(--gap);
    overflow: hidden;
  }

  .cards.scroll {
    align-content: flex-start;
    overflow-y: auto;
    padding-right: 2px;
  }

  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: none;
    width: var(--w);
    height: var(--h);
    padding: 14px;
    border-radius: 10px;
    cursor: pointer;
    background: linear-gradient(180deg, rgb(var(--fg-rgb) / 0.04), rgb(var(--fg-rgb) / 0.015));
    box-shadow: inset 0 0 0 1px var(--line-2);
    animation: rise 420ms var(--ease) backwards;
    animation-delay: calc(min(var(--i), 12) * 35ms);
    transition:
      transform var(--mid) var(--ease),
      background-color var(--mid) var(--ease),
      box-shadow var(--mid) var(--ease);
  }

  .card:hover:not(.off) {
    transform: translateY(-2px);
    box-shadow: inset 0 0 0 1px var(--line-3);
  }

  .card:active:not(.off) {
    transform: translateY(0) scale(0.99);
  }

  .card:focus-visible {
    outline: 1px solid var(--nova);
    outline-offset: 2px;
  }

  .card.current {
    background: linear-gradient(180deg, rgb(var(--nova-rgb) / 0.08), rgb(var(--nova-rgb) / 0.02));
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.55);
  }

  .card.off {
    cursor: default;
    opacity: 0.5;
  }

  .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 8px;
  }

  .logo {
    display: grid;
    place-items: center;
    flex: none;
    width: 46px;
    height: 46px;
    border-radius: 9px;
    background: rgb(var(--fg-rgb) / 0.05);
  }

  .lg .logo {
    width: 58px;
    height: 58px;
    border-radius: 11px;
  }

  .sm .logo {
    width: 36px;
    height: 36px;
    border-radius: 8px;
  }

  .logo img {
    width: 78%;
    height: 78%;
    object-fit: contain;
    user-select: none;
    transition: transform var(--slow) var(--ease);
  }

  .card:hover:not(.off) .logo img {
    transform: scale(1.07);
  }

  .logo b {
    font-size: 20px;
    font-weight: 700;
    color: var(--nova);
  }

  .sm .logo b {
    font-size: 16px;
  }

  .flags {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .mult,
  .new {
    padding: 2px 7px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 700;
    line-height: 16px;
  }

  .mult {
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.12);
  }

  .new {
    letter-spacing: 0.04em;
    color: var(--ok);
    background: rgb(var(--ok-rgb) / 0.12);
  }

  .fav {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    margin: -2px -4px 0 0;
    border-radius: var(--r);
    color: var(--fg-3);
    transition:
      color var(--fast) var(--ease),
      transform var(--fast) var(--ease);
  }

  .fav:hover {
    color: var(--fg);
    transform: scale(1.12);
  }

  .fav.on {
    color: var(--nova);
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    margin-top: auto;
    padding-top: 10px;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 16px;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .lg .name {
    font-size: 19px;
  }

  .sm .name {
    font-size: 14px;
  }

  .chosen {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 3px;
    padding: 1px 6px 1px 4px;
    border-radius: 2px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--nova-ink);
    background: var(--nova);
  }

  .addr {
    display: flex;
    align-items: center;
    gap: 4px;
    min-width: 0;
    margin-top: 2px;
    font-size: 11.5px;
    color: var(--fg-3);
  }

  .addr .mono {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .copy {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: var(--r);
    color: var(--fg-3);
  }

  .copy:hover {
    color: var(--fg);
    background: var(--raised);
  }

  .load {
    display: grid;
    min-width: 0;
    gap: 6px;
    margin-top: 10px;
  }

  .sm .load {
    margin-top: 8px;
  }

  .count {
    min-width: 0;
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    font-size: 12px;
  }

  .count > span:first-child {
    flex: none;
  }

  .count b {
    font-size: 13.5px;
    font-weight: 700;
  }

  .max {
    color: var(--fg-3);
  }

  .note {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--fg-3);
  }

  .note.wait {
    color: var(--warn);
  }

  .ticks {
    position: relative;
    height: 8px;
    --on: #3fa9f5;
    background: repeating-linear-gradient(90deg, var(--line-2) 0 2px, transparent 2px 5px);
  }

  .ticks::after {
    content: '';
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(90deg, var(--on) 0 2px, transparent 2px 5px);
    clip-path: inset(0 calc((1 - var(--load)) * 100%) 0 0);
    animation: fill 900ms var(--ease) backwards;
    animation-delay: calc(min(var(--i), 12) * 35ms + 180ms);
    transition: clip-path 600ms var(--ease);
  }

  .ticks.hot {
    --on: var(--warn);
  }

  .empty {
    align-self: center;
    color: var(--fg-3);
  }

  .rows .card {
    display: grid;
    grid-template-columns: var(--logo) minmax(0, 1fr) minmax(200px, 36%) auto;
    grid-template-areas:
      'logo name load flags'
      'logo addr load flags';
    align-content: center;
    align-items: center;
    column-gap: 24px;
    row-gap: 4px;
    padding: 0 22px;
  }

  .rows .top {
    display: contents;
  }

  .rows .logo {
    grid-area: logo;
    width: var(--logo);
    height: var(--logo);
    border-radius: 14px;
  }

  .rows .logo b {
    font-size: 26px;
  }

  .rows .flags {
    grid-area: flags;
    justify-content: flex-end;
    gap: 10px;
    width: 128px;
  }

  .rows .fav {
    margin: 0;
  }

  .rows .name-row {
    grid-area: name;
    align-self: end;
    margin: 0;
    padding: 0;
  }

  .rows .name {
    font-size: 20px;
  }

  .rows .addr {
    grid-area: addr;
    align-self: start;
    margin: 0;
  }

  .rows .load {
    grid-area: load;
    gap: 8px;
    margin: 0;
  }

  .rows .count {
    font-size: 12.5px;
  }

  .rows .count b {
    font-size: 15px;
  }

  .rows .ticks {
    height: 10px;
  }

  .rows .card:hover:not(.off) {
    transform: translateX(2px);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }

  @keyframes fill {
    from {
      clip-path: inset(0 100% 0 0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .card,
    .ticks::after {
      animation: none;
    }
  }
</style>
