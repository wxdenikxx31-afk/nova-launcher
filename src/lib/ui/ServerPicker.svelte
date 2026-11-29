<script lang="ts">
  import { Check, Star } from '@lucide/svelte';
  import { app } from '$lib/state/app.svelte';
  import { num, waitTime } from '$lib/format';
  import { outside, pop } from './popover';

  const list = $derived(
    [...app.servers].sort((a, b) => {
      const fa = app.settings.favorites.includes(a.id) ? 0 : 1;
      const fb = app.settings.favorites.includes(b.id) ? 0 : 1;
      return fa - fb || a.id - b.id;
    }),
  );

  let root: HTMLDivElement;

  function keys(e: KeyboardEvent) {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    e.preventDefault();
    const rows = [...root.querySelectorAll<HTMLButtonElement>('.pick')];
    const i = rows.indexOf(document.activeElement as HTMLButtonElement);
    rows[(i + (e.key === 'ArrowDown' ? 1 : -1) + rows.length) % rows.length]?.focus();
  }

  $effect(() => {
    root.querySelector<HTMLButtonElement>('.pick.current')?.focus({ preventScroll: true });
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="picker"
  bind:this={root}
  transition:pop={{ origin: 'bottom left', y: 6, duration: 160 }}
  use:outside={() => (app.pickerOpen = false)}
  onkeydown={keys}
>
  <div class="head caption">
    <span></span>
    <span>Сервер</span>
    <span>Онлайн</span>
    <span>Вход</span>
    <span class="r">Пинг</span>
    <span></span>
  </div>

  <div role="listbox" aria-label="Сервера">
    {#each list as s (s.id)}
      {@const load = s.online / (s.maxPlayers || 1)}
      {@const fav = app.settings.favorites.includes(s.id)}
      {@const current = s.id === app.selectedId}
      <div class="row" class:current>
        <button
          class="fav"
          class:on={fav}
          aria-label={fav ? 'Убрать из избранного' : 'В избранное'}
          onclick={() => app.toggleFavorite(s.id)}
        >
          <Star size={14} strokeWidth={1.6} fill={fav ? 'currentColor' : 'none'} />
        </button>
        <button
          class="pick"
          class:current
          role="option"
          aria-selected={current}
          disabled={!s.isOnline}
          onclick={() => app.selectServer(s.id)}
        >
          <span class="name">
            {s.name}
            {#if s.recommended || s.multiplier > 1}
              <span class="perks">
                {[s.recommended && 'для новичков', s.multiplier > 1 && `x${s.multiplier} опыт`].filter(Boolean).join(', ')}
              </span>
            {/if}
          </span>
          <span class="online tnum">
            <span class="bar"><span style:transform="scaleX({load})" class:hot={load > 0.9}></span></span>
            {num(s.online)}<span class="max">/{num(s.maxPlayers)}</span>
          </span>
          <span class="entry tnum" class:wait={s.queue > 0}>
            {s.queue ? `очередь ${num(s.queue)}, ${waitTime(s.queue)}` : 'сразу'}
          </span>
          <span class="ping tnum r">{s.ping ?? '—'} мс</span>
          <span class="check">{#if current}<Check size={15} strokeWidth={2} />{/if}</span>
        </button>
      </div>
    {/each}
  </div>
</div>

<style>
  .picker {
    --cols: 32px minmax(0, 1.3fr) 150px 160px 56px 28px;
    position: absolute;
    left: 0;
    bottom: calc(100% + 1px);
    z-index: 30;
    width: 640px;
    padding: 4px 0;
    border-radius: var(--r-panel);
    background: var(--panel);
    box-shadow:
      inset 0 0 0 1px var(--line-2),
      0 -16px 40px -12px rgb(0 0 0 / 0.6);
  }

  .head,
  .pick {
    display: grid;
    grid-template-columns: var(--cols);
    align-items: center;
    column-gap: 12px;
  }

  .head {
    height: 32px;
    padding: 0 12px 0 0;
    box-shadow: inset 0 -1px 0 var(--line);
  }

  .r {
    text-align: right;
  }

  .row {
    position: relative;
  }

  .row + .row {
    box-shadow: inset 0 1px 0 var(--line);
  }

  .row.current::before {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    z-index: 1;
    width: 2px;
    background: var(--nova);
  }

  .pick {
    width: 100%;
    height: 52px;
    padding: 0 12px 0 0;
    text-align: left;
    transition: background-color var(--fast) var(--ease);
  }

  .pick > :first-child {
    grid-column: 2;
  }

  .pick:hover,
  .pick:focus-visible {
    outline: none;
    background: rgb(255 255 255 / 0.03);
  }

  .pick.current {
    background: var(--raised);
  }

  .fav {
    position: absolute;
    top: 0;
    left: 0;
    z-index: 2;
    display: grid;
    place-items: center;
    width: 32px;
    height: 52px;
    color: var(--fg-3);
    transition: color var(--fast) var(--ease);
  }

  .fav:hover {
    color: var(--fg);
  }

  .fav.on {
    color: var(--nova);
  }

  .name {
    display: grid;
    font-size: 14px;
    line-height: 18px;
    font-weight: 600;
  }

  .perks {
    font-size: 12px;
    line-height: 16px;
    font-weight: 500;
    color: var(--nova);
  }

  .online {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
  }

  .max {
    color: var(--fg-3);
  }

  .bar {
    position: relative;
    flex: none;
    width: 48px;
    height: 2px;
    overflow: hidden;
    background: var(--line-2);
  }

  .bar span {
    position: absolute;
    inset: 0;
    background: var(--ok);
    transform-origin: left;
  }

  .bar span.hot {
    background: var(--warn);
  }

  .entry {
    font-size: 12.5px;
    color: var(--fg-2);
  }

  .entry.wait {
    color: var(--warn);
  }

  .ping {
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .check {
    display: grid;
    place-items: center;
    color: var(--nova);
  }
</style>
