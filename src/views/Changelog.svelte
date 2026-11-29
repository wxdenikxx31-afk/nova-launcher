<script lang="ts">
  import { onMount } from 'svelte';
  import { ChevronDown, Plus, RefreshCw, Wrench } from '@lucide/svelte';
  import { bridge, type ChangeKind, type ChangelogRelease } from '$lib/bridge';
  import { ago, dateLong, plural } from '$lib/format';
  import Segmented from '$lib/ui/Segmented.svelte';

  type Filter = 'all' | ChangeKind;

  const KINDS: { id: ChangeKind; title: string; icon: typeof Plus }[] = [
    { id: 'added', title: 'Добавлено', icon: Plus },
    { id: 'changed', title: 'Изменено', icon: RefreshCw },
    { id: 'fixed', title: 'Исправлено', icon: Wrench },
  ];

  let releases = $state<ChangelogRelease[]>([]);
  let loading = $state(true);
  let page = $state(1);
  let lastPage = $state(1);
  let filter = $state<Filter>('all');
  let open = $state<Record<number, boolean>>({});

  async function load(next: number) {
    loading = true;
    const res = await bridge.net.changelog(next, 10);
    releases = next === 1 ? res.items : [...releases, ...res.items];
    if (next === 1 && res.items[0]) open[res.items[0].id] = true;
    page = res.currentPage;
    lastPage = res.lastPage;
    loading = false;
  }

  onMount(() => {
    load(1);
  });

  const totals = $derived.by(() => {
    const t = { all: 0, added: 0, fixed: 0, changed: 0 };
    for (const r of releases) for (const e of r.entries) {
      t[e.type]++;
      t.all++;
    }
    return t;
  });

  const visible = $derived(
    filter === 'all' ? releases : releases.filter((r) => r.entries.some((e) => e.type === filter)),
  );
</script>

<div class="page">
  <header>
    <div>
      <h1 class="title">Обновления</h1>
      <p>История изменений игры — что добавили, поменяли и починили</p>
    </div>
    <Segmented
      options={['all', 'added', 'changed', 'fixed'] as Filter[]}
      bind:value={filter}
      labels={{
        all: `Все · ${totals.all}`,
        added: `Добавлено · ${totals.added}`,
        changed: `Изменено · ${totals.changed}`,
        fixed: `Исправлено · ${totals.fixed}`,
      }}
    />
  </header>

  <ol class="timeline">
    {#each visible as r, i (r.id)}
      {@const isOpen = !!open[r.id]}
      <li style="--i: {i}" class:first={i === 0}>
        <div class="rail">
          <span class="node"></span>
          <span class="date">{dateLong(r.publishedAt)}</span>
          <span class="ago">{ago(r.publishedAt)}</span>
        </div>

        <div class="panel release" class:open={isOpen}>
          <button class="head" onclick={() => (open[r.id] = !isOpen)} aria-expanded={isOpen}>
            <span class="ver mono">v{r.version}</span>
            <span class="titles">
              <span class="title">{r.title}</span>
              <span class="summary">{r.summary}</span>
            </span>
            <span class="badges">
              {#each KINDS as k (k.id)}
                {@const n = r.entries.filter((e) => e.type === k.id).length}
                {#if n}
                  <span class="badge b-{k.id}"><k.icon size={11} strokeWidth={2.6} /> {n}</span>
                {/if}
              {/each}
            </span>
            <span class="chev"><ChevronDown size={18} /></span>
          </button>

          <div class="body">
            <div class="inner">
              {#each KINDS as k (k.id)}
                {@const items = r.entries.filter((e) => e.type === k.id)}
                {#if items.length && (filter === 'all' || filter === k.id)}
                  <section>
                    <h3 class="h-{k.id}">
                      <span class="tile"><k.icon size={13} strokeWidth={2.6} /></span>
                      {k.title}
                      <em>{items.length} {plural(items.length, 'пункт', 'пункта', 'пунктов')}</em>
                    </h3>
                    <ul>
                      {#each items as e (e.id)}<li>{e.content}</li>{/each}
                    </ul>
                  </section>
                {/if}
              {/each}
            </div>
          </div>
        </div>
      </li>
    {:else}
      {#if loading}
        {#each [0, 1, 2] as i (i)}<li><div></div><div class="skeleton sk"></div></li>{/each}
      {/if}
    {/each}
  </ol>

  {#if page < lastPage}
    <div class="more">
      <button class="btn btn-secondary" onclick={() => load(page + 1)} disabled={loading}>Показать ещё</button>
    </div>
  {/if}
</div>

<style>
  .page {
    height: 100%;
    overflow-y: auto;
    padding: 10px 24px 28px;
  }

  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
    margin-bottom: 24px;
  }

  h1 {
    margin: 0;
    font-size: 32px;
  }

  header p {
    margin: 8px 0 0;
    color: var(--fg-3);
  }

  .timeline {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .timeline > li {
    display: grid;
    grid-template-columns: 150px minmax(0, 1fr);
    gap: 18px;
    animation: in 460ms var(--ease) both;
    animation-delay: calc(var(--i, 0) * 50ms);
  }

  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }

  .rail {
    position: relative;
    display: grid;
    align-content: start;
    gap: 2px;
    padding: 20px 0 0 26px;
  }

  .rail::before {
    content: '';
    position: absolute;
    left: 6px;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--line-2);
  }

  .first .rail::before {
    top: 26px;
  }

  .node {
    position: absolute;
    left: 1px;
    top: 22px;
    width: 11px;
    height: 11px;
    border-radius: 50%;
    background: var(--bg);
    box-shadow: inset 0 0 0 2px var(--line-3);
  }

  .first .node {
    box-shadow: inset 0 0 0 2px var(--nova);
  }

  .date {
    font-size: 13px;
    font-weight: 600;
  }

  .ago {
    font-size: 12px;
    color: var(--fg-3);
  }

  .release {
    margin-bottom: 12px;
    overflow: hidden;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 16px;
    width: 100%;
    padding: 16px 18px;
    text-align: left;
    transition: background-color 160ms ease;
  }

  .head:hover {
    background: rgb(255 255 255 / 0.02);
  }

  .ver {
    flex: none;
    padding: 6px 9px;
    border-radius: var(--r);
    font-size: 12px;
    font-weight: 700;
    color: var(--fg-2);
    background: rgb(255 255 255 / 0.05);
  }

  .first .ver {
    color: var(--nova-ink);
    background: var(--nova);
  }

  .titles {
    display: grid;
    flex: 1;
    gap: 3px;
    min-width: 0;
  }

  .title {
    font-size: 16px;
    font-weight: 700;
  }

  .summary {
    font-size: 13px;
    color: var(--fg-3);
  }

  .badges {
    display: flex;
    gap: 12px;
  }

  .badge {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12.5px;
    font-weight: 600;
  }

  .b-added,
  .h-added .tile {
    color: var(--ok);
  }

  .b-fixed,
  .h-fixed .tile {
    color: #7fb2e5;
  }

  .b-changed,
  .h-changed .tile {
    color: var(--nova);
  }

  .chev {
    color: var(--fg-3);
    transition: transform 300ms var(--ease);
  }

  .open .chev {
    transform: rotate(180deg);
  }

  .body {
    display: grid;
    grid-template-rows: 0fr;
    transition: grid-template-rows 360ms var(--ease);
  }

  .open .body {
    grid-template-rows: 1fr;
  }

  .inner {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 20px;
    min-height: 0;
    overflow: hidden;
    padding: 0 18px;
    opacity: 0;
    transition:
      opacity 240ms ease,
      padding 360ms var(--ease);
  }

  .open .inner {
    padding: 4px 18px 20px;
    opacity: 1;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 9px;
    margin: 0 0 10px;
    font-size: 13px;
    font-weight: 700;
  }

  .tile {
    display: grid;
  }

  h3 em {
    font-style: normal;
    font-weight: 500;
    color: var(--fg-3);
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ul li {
    position: relative;
    padding-left: 14px;
    font-size: 13px;
    color: var(--fg-2);
  }

  ul li::before {
    content: '';
    position: absolute;
    left: 0;
    top: 9px;
    width: 6px;
    height: 1px;
    background: var(--fg-3);
  }

  .sk {
    height: 76px;
    margin-bottom: 12px;
    border-radius: var(--r-panel);
  }

  .more {
    display: flex;
    justify-content: center;
    padding-top: 6px;
  }
</style>
