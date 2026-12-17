<script lang="ts">
  import { TriangleAlert } from '@lucide/svelte';
  import type { GameCopy, GameEdition } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';

  const EDITION: Record<GameEdition, { name: string; api: string }> = {
    legacy: { name: 'Legacy', api: 'DirectX 11' },
    enhanced: { name: 'Enhanced', api: 'DirectX 12' },
  };
  const PLATFORM = { steam: 'Steam', epic: 'Epic Games', rockstar: 'Rockstar' } as const;

  const locked = $derived(app.busy || app.phase === 'running');
  const cur = $derived(app.currentCopy);
  const isCur = (g: GameCopy) => g.path.toLowerCase() === app.currentGame.toLowerCase();
  const label = (g: GameCopy) => {
    const twin = app.games.filter((x) => x.edition === g.edition).length > 1;
    return twin ? `${EDITION[g.edition].name} · ${PLATFORM[g.platform]}` : EDITION[g.edition].name;
  };
  const hint = (g: GameCopy) => `${EDITION[g.edition].name} · ${EDITION[g.edition].api} · ${PLATFORM[g.platform]}\n${g.path}`;
  const platformShown = $derived(cur && app.games.every((g) => g.platform === cur.platform) ? PLATFORM[cur.platform] : '');
</script>

{#if !app.games.length}
  <button class="warn" onclick={() => app.go('settings')}>
    <TriangleAlert size={13} strokeWidth={1.8} /> GTA V не найдена — указать папку
  </button>
{:else if app.games.length === 1}
  {@const g = app.games[0]}
  <span class="one" title={hint(g)}>GTA V <b>{EDITION[g.edition].name}</b> · {PLATFORM[g.platform]}</span>
{:else}
  <span class="row">
    <span class="lbl">GTA V</span>
    <span class="seg" role="radiogroup" aria-label="Какую GTA V запускать">
      {#each app.games as g (g.path)}
        {@const on = isCur(g)}
        <button
          class="opt"
          class:on
          role="radio"
          aria-checked={on}
          title={hint(g)}
          disabled={locked}
          onclick={() => !on && app.selectGame(g)}
        >
          <i class="dot" data-ed={g.edition}></i>{label(g)}
        </button>
      {/each}
    </span>
    {#if platformShown}<span class="plat">{platformShown}</span>{/if}
  </span>
{/if}

<style>
  .row,
  .one,
  .warn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    font-size: 12px;
    line-height: 16px;
    color: var(--fg-3);
    white-space: nowrap;
  }

  .one b {
    font-weight: 600;
    color: var(--fg-2);
  }

  .warn {
    gap: 6px;
    color: var(--warn);
  }

  .warn:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .seg {
    display: inline-flex;
    padding: 2px;
    border-radius: 4px;
    background: rgb(var(--fg-rgb) / 0.04);
  }

  .opt {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 20px;
    padding: 0 9px 0 7px;
    border-radius: 3px;
    font-size: 12px;
    font-weight: 500;
    color: var(--fg-3);
    transition:
      color var(--fast) var(--ease),
      background-color var(--fast) var(--ease);
  }

  .opt:hover:not(:disabled):not(.on) {
    color: var(--fg-2);
  }

  .opt.on {
    color: var(--fg);
    background: var(--raised);
    box-shadow: 0 1px 0 rgb(0 0 0 / 0.3);
  }

  .opt:disabled:not(.on) {
    opacity: 0.5;
  }

  .dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--line-3);
    transition: background-color var(--fast) var(--ease);
  }

  .opt.on .dot {
    background: var(--nova);
  }

  .plat {
    color: var(--fg-3);
  }
</style>
