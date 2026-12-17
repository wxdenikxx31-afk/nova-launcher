<script lang="ts">
  import { onMount } from 'svelte';
  import {
    Award, Backpack, Briefcase, Car, ChevronDown, Coins, Compass, Crosshair, Flame, Fuel, Gift,
    HeartPulse, House, Lock, MapPin, Megaphone, Monitor, PawPrint, Plus, RefreshCw, Shield, Shirt,
    Smartphone, Snowflake, Sparkles, Trophy, Wrench,
  } from '@lucide/svelte';
  import {
    bridge,
    type BulletKind,
    type ChangeKind,
    type ChangelogRelease,
    type ChangelogSection,
    type FeedSource,
    type PatchScale,
    type SectionIcon,
  } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { ago, dateLong, plural } from '$lib/format';
  import PatchText from '$lib/ui/PatchText.svelte';
  import Segmented from '$lib/ui/Segmented.svelte';

  type Tab = 'game' | 'launcher';

  const KINDS: { id: ChangeKind; title: string; icon: typeof Plus }[] = [
    { id: 'added', title: 'Добавлено', icon: Plus },
    { id: 'changed', title: 'Изменено', icon: RefreshCw },
    { id: 'fixed', title: 'Исправлено', icon: Wrench },
  ];

  const ICONS: Record<SectionIcon, typeof Sparkles> = {
    shirt: Shirt,
    car: Car,
    shield: Shield,
    crosshair: Crosshair,
    snowflake: Snowflake,
    gift: Gift,
    trophy: Trophy,
    monitor: Monitor,
    wrench: Wrench,
    coins: Coins,
    paw: PawPrint,
    map: MapPin,
    phone: Smartphone,
    award: Award,
    briefcase: Briefcase,
    home: House,
    fuel: Fuel,
    sparkles: Sparkles,
    backpack: Backpack,
    flame: Flame,
    megaphone: Megaphone,
    lock: Lock,
    heart: HeartPulse,
    compass: Compass,
  };

  const ICON_TONE: Partial<Record<SectionIcon, 'gold' | 'ice' | 'ok' | 'warm'>> = {
    trophy: 'gold',
    gift: 'gold',
    award: 'gold',
    coins: 'gold',
    snowflake: 'ice',
    monitor: 'ice',
    phone: 'ice',
    lock: 'ice',
    heart: 'ok',
    shield: 'ok',
    crosshair: 'warm',
    flame: 'warm',
    megaphone: 'warm',
  };

  const SCALE_LABEL: Record<PatchScale, string> = {
    major: 'Крупное',
    patch: 'Обновление',
    hotfix: 'Хотфикс',
  };

  const BULLET_LABEL: Record<BulletKind, string> = {
    new: 'Новое',
    balance: 'Баланс',
    fix: 'Фикс',
    change: 'Изменено',
  };

  const SOURCES: Record<Tab, string> = {
    game: 'Сводка игровых обновлений NOVA RP',
    launcher: 'Релизы лаунчера с GitHub',
  };

  let tab = $state<Tab>('game');
  let releases = $state<ChangelogRelease[]>([]);
  let loading = $state(true);
  let failed = $state(false);
  let source = $state<FeedSource>('demo');
  let page = $state(1);
  let lastPage = $state(1);
  let open = $state<Record<number, boolean>>({});
  let token = 0;

  async function load(next: number) {
    const mine = ++token;
    loading = true;
    failed = false;
    const res = await (tab === 'game' ? bridge.net.changelog(next, 10, server || undefined) : bridge.net.launcherReleases(next, 10)).catch(() => null);
    if (mine !== token) return;
    if (!res?.ok) {
      failed = true;
      if (next === 1) releases = [];
    } else {
      releases = next === 1 ? res.items : [...releases, ...res.items];
      if (next === 1 && res.items[0]) open[res.items[0].id] = true;
      page = res.currentPage;
      lastPage = res.lastPage;
      source = res.source ?? 'remote';
    }
    loading = false;
  }

  const SERVERS = ['New Era', 'Mirage', 'Horizon'];
  let server = $state(SERVERS.includes(app.selected?.name ?? '') ? app.selected!.name : '');

  function switchServer(next: string) {
    server = next;
    releases = [];
    load(1);
  }

  function switchTab(next: Tab) {
    tab = next;
    releases = [];
    load(1);
  }

  function formatVer(r: ChangelogRelease) {
    if (tab === 'launcher') return `v${r.version}`;
    return /^\d{1,2}\.\d{1,2}$/.test(r.version) ? r.version : `v${r.version}`;
  }

  function totalChanges(r: ChangelogRelease) {
    if (r.sections?.length) return r.sections.reduce((n, s) => n + s.items.length, 0);
    return r.entries.length;
  }

  type PackedRow =
    | { kind: 'full'; sec: ChangelogSection; twoCols: boolean }
    | { kind: 'masonry'; left: ChangelogSection[]; right: ChangelogSection[] };

  function estimateWeight(sec: ChangelogSection): number {
    let lines = 3.4;
    for (const it of sec.items) {
      const chars = (it.subject ? it.subject.length + 3 : 0) + it.text.length;
      lines += Math.max(1.2, Math.ceil(chars / 44) * 1.15) + 0.45;
    }
    return lines;
  }

  function isFullSection(sec: ChangelogSection, total: number): boolean {
    if (total === 1) return true;
    const w = estimateWeight(sec);
    return sec.items.length >= 6 || w >= 22;
  }

  function balanceTwoCols(group: ChangelogSection[]): { left: ChangelogSection[]; right: ChangelogSection[] } {
    const n = group.length;
    const weights = group.map(estimateWeight);
    const total = weights.reduce((a, b) => a + b, 0);

    if (n <= 12) {
      let bestMask = 0;
      let bestScore = Infinity;
      const limit = 1 << n;
      for (let mask = 1; mask < limit - 1; mask++) {
        if ((mask & 1) === 0) continue;
        let leftSum = 0;
        let leftCount = 0;
        for (let i = 0; i < n; i++) {
          if (mask & (1 << i)) {
            leftSum += weights[i];
            leftCount++;
          }
        }
        const rightSum = total - leftSum;
        const diff = Math.abs(leftSum - rightSum);
        const bias = leftSum < rightSum ? 0.35 : 0;
        const countBias = Math.abs(leftCount - (n - leftCount)) * 0.05;
        const score = diff + bias + countBias;
        if (score < bestScore) {
          bestScore = score;
          bestMask = mask;
        }
      }
      const left: ChangelogSection[] = [];
      const right: ChangelogSection[] = [];
      for (let i = 0; i < n; i++) {
        if (bestMask & (1 << i)) left.push(group[i]);
        else right.push(group[i]);
      }
      return { left, right };
    }

    const left: ChangelogSection[] = [];
    const right: ChangelogSection[] = [];
    let lw = 0;
    let rw = 0;
    group.forEach((sec, i) => {
      if (lw <= rw) {
        left.push(sec);
        lw += weights[i];
      } else {
        right.push(sec);
        rw += weights[i];
      }
    });
    return { left, right };
  }

  function packSections(all: ChangelogSection[]): PackedRow[] {
    const rows: PackedRow[] = [];
    let buffer: ChangelogSection[] = [];

    const flush = () => {
      if (!buffer.length) return;
      if (buffer.length === 1) {
        const only = buffer[0];
        rows.push({ kind: 'full', sec: only, twoCols: only.items.length >= 4 });
      } else {
        const { left, right } = balanceTwoCols(buffer);
        rows.push({ kind: 'masonry', left, right });
      }
      buffer = [];
    };

    for (const sec of all) {
      if (isFullSection(sec, all.length)) {
        flush();
        const avgLen =
          sec.items.reduce((n, i) => n + i.text.length + (i.subject?.length ?? 0), 0) / Math.max(1, sec.items.length);
        rows.push({ kind: 'full', sec, twoCols: sec.items.length >= 6 && avgLen < 120 });
      } else {
        buffer.push(sec);
      }
    }
    flush();
    return rows;
  }

  onMount(() => {
    load(1);
  });

  const current = $derived(app.info.version.replace(/^v/i, ''));
</script>

{#snippet sectionCard(sec: ChangelogSection, twoCols = false)}
  {@const Icon = ICONS[sec.icon] ?? Sparkles}
  {@const tone = ICON_TONE[sec.icon] ?? 'base'}
  <section class="sec" class:cols-2={twoCols}>
    <div class="sec-head">
      <span class="sec-ico tone-{tone}"><Icon size={15} strokeWidth={1.9} /></span>
      <h3>{sec.title}</h3>
      <span class="sec-n tnum">{sec.items.length}</span>
    </div>
    <ul class="bullets">
      {#each sec.items as item (item.id)}
        <li class="k-{item.kind}">
          <span class="dot" title={BULLET_LABEL[item.kind]} aria-hidden="true"></span>
          <span class="b-txt">
            {#if item.subject}<b class="subj">{item.subject}</b><span class="colon">—</span>{/if}
            <PatchText text={item.text} />
          </span>
        </li>
      {/each}
    </ul>
  </section>
{/snippet}

<div class="page">
  <header>
    <div>
      <h1 class="title">Обновления</h1>
      <p>
        {SOURCES[tab]}
        {#if source === 'cache' && !failed}<span class="stale">· показаны сохранённые данные, нет связи</span>{/if}
      </p>
    </div>
    <div class="hctl">
      {#if tab === 'game'}
        <Segmented
          size="sm"
          options={['', ...SERVERS]}
          value={server}
          labels={{ '': 'Общие', 'New Era': 'New Era', Mirage: 'Mirage', Horizon: 'Horizon' }}
          onchange={switchServer}
        />
      {/if}
      <Segmented
        options={['game', 'launcher'] as Tab[]}
        value={tab}
        labels={{ game: 'Игра', launcher: 'Лаунчер' }}
        onchange={switchTab}
      />
    </div>
  </header>

  <ol class="timeline">
    {#each releases as r, i (r.id)}
      {@const isOpen = !!open[r.id]}
      {@const count = totalChanges(r)}
      {@const isMajor = r.scale === 'major'}
      <li style="--i: {i}" class:first={i === 0} class:major={isMajor}>
        <div class="rail">
          <span class="node"></span>
          <span class="date">{dateLong(r.publishedAt)}</span>
          <span class="ago">{ago(r.publishedAt)}</span>
        </div>

        <article class="panel release" class:open={isOpen} class:major={isMajor}>
          <button class="head" onclick={() => (open[r.id] = !isOpen)} aria-expanded={isOpen}>
            <div class="head-top">
              <div class="pills">
                <span class="ver mono">{formatVer(r)}</span>
                {#if r.server}<span class="srv-tag">{r.server}</span>{/if}
                {#if r.scale}
                  <span class="scale sc-{r.scale}">{SCALE_LABEL[r.scale]}</span>
                {/if}
                {#if tab === 'launcher' && r.version === current}
                  <span class="tag tag-ok">Установлена</span>
                {/if}
              </div>

              <div class="head-right">
                {#if count}
                  <span class="stat tnum">{count} {plural(count, 'пункт', 'пункта', 'пунктов')}</span>
                {/if}
                <span class="chev"><ChevronDown size={18} /></span>
              </div>
            </div>

            <div class="titles">
              <span class="r-title">{r.title}</span>
              {#if r.summary}
                <span class="summary">{r.summary}</span>
              {/if}
            </div>

            {#if r.highlights?.length}
              <div class="chips">
                {#each r.highlights as h (h)}
                  <span class="chip">{h}</span>
                {/each}
              </div>
            {/if}
          </button>

          <div class="body">
            <div class="inner">
              {#if r.sections?.length}
                {@const rows = packSections(r.sections)}
                <div class="sections">
                  {#each rows as row, ri (ri)}
                    {#if row.kind === 'full'}
                      {@render sectionCard(row.sec, row.twoCols)}
                    {:else}
                      <div class="masonry">
                        <div class="col">
                          {#each row.left as sec (sec.id)}
                            {@render sectionCard(sec, false)}
                          {/each}
                        </div>
                        <div class="col">
                          {#each row.right as sec (sec.id)}
                            {@render sectionCard(sec, false)}
                          {/each}
                        </div>
                      </div>
                    {/if}
                  {/each}
                </div>
              {:else}
                <div class="legacy-grid">
                  {#each KINDS as k (k.id)}
                    {@const items = r.entries.filter((e) => e.type === k.id)}
                    {#if items.length}
                      <section class="sec">
                        <div class="sec-head">
                          <span class="sec-ico leg-{k.id}"><k.icon size={13} strokeWidth={2.5} /></span>
                          <h3>{k.title}</h3>
                          <span class="sec-n tnum">{items.length}</span>
                        </div>
                        <ul class="bullets">
                          {#each items as e (e.id)}
                            <li class="k-{k.id === 'added' ? 'new' : k.id === 'fixed' ? 'fix' : 'change'}">
                              <span class="dot" aria-hidden="true"></span>
                              <span class="b-txt"><PatchText text={e.content} /></span>
                            </li>
                          {/each}
                        </ul>
                      </section>
                    {/if}
                  {/each}
                </div>
              {/if}
            </div>
          </div>
        </article>
      </li>
    {:else}
      {#if loading}
        {#each [0, 1, 2] as i (i)}<li><div></div><div class="skeleton sk"></div></li>{/each}
      {:else}
        <li class="empty">
          <div></div>
          <div class="panel empty-box">
            <span class="r-title">{failed ? 'Не удалось загрузить обновления' : 'Пока нет записей'}</span>
            <span class="summary">{failed ? 'Проверьте подключение к интернету и попробуйте ещё раз' : 'Как только выйдет обновление, оно появится здесь'}</span>
            {#if failed}<button class="btn btn-secondary btn-sm" onclick={() => load(1)}>Повторить</button>{/if}
          </div>
        </li>
      {/if}
    {/each}
  </ol>

  {#if page < lastPage && releases.length}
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

  h1.title {
    margin: 0;
    font-size: 32px;
  }

  header p {
    margin: 8px 0 0;
    color: var(--fg-3);
  }

  .stale {
    color: var(--nova);
  }

  .timeline {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .timeline > li {
    display: grid;
    grid-template-columns: 142px minmax(0, 1fr);
    gap: 18px;
    animation: in 420ms var(--ease) both;
    animation-delay: calc(var(--i, 0) * 45ms);
  }

  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(10px);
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

  .first .node,
  li.major .node {
    box-shadow: inset 0 0 0 2px var(--nova);
  }

  li.major .node {
    background: rgb(var(--nova-rgb) / 0.25);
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
    position: relative;
    margin-bottom: 14px;
    overflow: hidden;
    transition: box-shadow var(--fast) var(--ease);
  }

  .release.major {
    box-shadow:
      inset 0 0 0 1px rgb(var(--nova-rgb) / 0.22),
      inset 0 2px 0 var(--nova);
  }

  .release.major .head {
    background:
      linear-gradient(105deg, rgb(var(--nova-rgb) / 0.08), transparent 48%),
      repeating-linear-gradient(135deg, rgb(var(--nova-rgb) / 0.06) 0 1px, transparent 1px 11px);
  }

  .head {
    display: grid;
    gap: 10px;
    width: 100%;
    padding: 16px 20px;
    text-align: left;
    transition: background-color 160ms ease;
  }

  .head:hover {
    background-color: rgb(var(--hl-rgb) / 0.02);
  }

  .head-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .pills {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .ver {
    display: inline-flex;
    align-items: center;
    height: 24px;
    padding: 0 9px;
    border-radius: var(--r);
    font-size: 12px;
    font-weight: 700;
    color: var(--fg-2);
    background: rgb(var(--hl-rgb) / 0.06);
  }

  .first .ver,
  .release.major .ver {
    color: var(--nova-ink);
    background: var(--nova);
  }

  .scale {
    display: inline-flex;
    align-items: center;
    height: 22px;
    padding: 0 8px;
    border-radius: var(--r);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
  }

  .sc-major {
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.12);
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.35);
  }

  .sc-patch {
    color: #9dc4f2;
    background: rgb(127 178 229 / 0.1);
    box-shadow: inset 0 0 0 1px rgb(127 178 229 / 0.25);
  }

  .sc-hotfix {
    color: var(--ok);
    background: rgb(var(--ok-rgb) / 0.1);
    box-shadow: inset 0 0 0 1px rgb(var(--ok-rgb) / 0.28);
  }

  .head-right {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .stat {
    font-size: 12px;
    color: var(--fg-3);
  }

  .chev {
    display: grid;
    color: var(--fg-3);
    transition: transform 280ms var(--ease);
  }

  .open .chev {
    transform: rotate(180deg);
  }

  .titles {
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .r-title {
    font-size: 17px;
    font-weight: 700;
    line-height: 1.3;
    color: var(--fg);
  }

  .summary {
    font-size: 13px;
    line-height: 1.45;
    color: var(--fg-3);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 2px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    height: 22px;
    padding: 0 8px;
    border-radius: 5px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--fg-2);
    background: rgb(var(--hl-rgb) / 0.035);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .body {
    display: grid;
    grid-template-rows: 0fr;
    transition: grid-template-rows 340ms var(--ease);
  }

  .open .body {
    grid-template-rows: 1fr;
  }

  .inner {
    min-height: 0;
    overflow: hidden;
    padding: 0 20px;
    opacity: 0;
    transition:
      opacity 220ms ease,
      padding 340ms var(--ease);
  }

  .open .inner {
    padding: 4px 20px 20px;
    opacity: 1;
  }

  .sections {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 14px;
    box-shadow: inset 0 1px 0 var(--line);
  }

  .masonry {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    align-items: stretch;
    gap: 12px;
  }

  .col {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }

  .col > .sec:last-child {
    flex: 1;
  }

  .legacy-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 12px;
    padding-top: 14px;
    box-shadow: inset 0 1px 0 var(--line);
  }

  .sec {
    display: grid;
    align-content: start;
    gap: 12px;
    padding: 14px 16px;
    border-radius: var(--r);
    background: rgb(var(--hl-rgb) / 0.02);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .sec-head {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .sec-ico {
    display: grid;
    flex: none;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 7px;
    color: var(--fg-2);
    background: var(--raised);
    box-shadow: inset 0 0 0 1px var(--line-2);
  }

  .tone-gold,
  .leg-changed {
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.1);
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.25);
  }

  .tone-ice,
  .leg-fixed {
    color: #8cc4ff;
    background: rgb(140 196 255 / 0.1);
    box-shadow: inset 0 0 0 1px rgb(140 196 255 / 0.24);
  }

  .tone-ok,
  .leg-added {
    color: var(--ok);
    background: rgb(var(--ok-rgb) / 0.1);
    box-shadow: inset 0 0 0 1px rgb(var(--ok-rgb) / 0.25);
  }

  .tone-warm {
    color: #ffab5e;
    background: rgb(255 171 94 / 0.1);
    box-shadow: inset 0 0 0 1px rgb(255 171 94 / 0.25);
  }

  h3 {
    flex: 1;
    margin: 0;
    font-size: 13.5px;
    font-weight: 700;
    color: var(--fg);
  }

  .sec-n {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--fg-3);
  }

  .bullets {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .cols-2 .bullets {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px 20px;
  }

  .bullets li {
    display: grid;
    grid-template-columns: 6px minmax(0, 1fr);
    align-items: start;
    gap: 10px;
    font-size: 13px;
    line-height: 1.5;
    color: var(--fg-2);
  }

  .dot {
    width: 5px;
    height: 5px;
    margin-top: 7px;
    border-radius: 50%;
    background: var(--fg-3);
  }

  .k-new .dot {
    background: var(--ok);
  }

  .k-balance .dot {
    background: var(--nova);
  }

  .k-fix .dot {
    background: #7fb2e5;
  }

  .b-txt {
    min-width: 0;
  }

  .subj {
    font-weight: 600;
    color: var(--fg);
  }

  .colon {
    margin: 0 6px;
    color: var(--fg-3);
  }

  .empty-box {
    display: grid;
    justify-items: start;
    gap: 6px;
    padding: 20px 22px;
  }

  .sk {
    height: 106px;
    margin-bottom: 14px;
    border-radius: var(--r-panel);
  }

  .more {
    display: flex;
    justify-content: center;
    padding-top: 6px;
  }

  @media (max-width: 980px) {
    .masonry,
    .cols-2 .bullets {
      grid-template-columns: 1fr;
    }
  }
  .hctl {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .srv-tag {
    padding: 2px 8px;
    border-radius: var(--r);
    font-size: 11px;
    font-weight: 700;
    color: var(--nova-ink);
    background: var(--nova);
  }
</style>
