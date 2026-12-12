<script lang="ts">
  import { ChevronUp, Pause, Play, X } from '@lucide/svelte';
  import { app } from '$lib/state/app.svelte';
  import { bytes, duration, num } from '$lib/format';
  import GameSwitch from './GameSwitch.svelte';

  let now = $state(Date.now());

  $effect(() => {
    if (app.phase !== 'running') return;
    const t = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(t);
  });

  const pct = $derived(app.progress && app.progress.total ? app.progress.done / app.progress.total : 0);
  const eta = $derived(app.progress?.speed ? (app.progress.total - app.progress.done) / app.progress.speed : -1);

  const trail = $derived.by(() => {
    const t = app.speedTrail;
    if (t.length < 2) return '';
    const max = Math.max(...t);
    const min = Math.min(...t);
    return t.map((v, i) => `${((i / 47) * 64).toFixed(1)},${(15 - ((v - min) / (max - min || 1)) * 14).toFixed(1)}`).join(' ');
  });

  const label = $derived.by(() => {
    switch (app.phase) {
      case 'checking':
        return 'Проверка';
      case 'downloading':
      case 'verifying':
        return `${Math.floor(pct * 100)}%`;
      case 'launching':
        return 'Запуск';
      case 'running':
        return 'В игре';
      default:
        return 'Играть';
    }
  });

  const fill = $derived(
    app.phase === 'downloading' || app.phase === 'verifying' ? pct : app.phase === 'launching' ? 1 : 0,
  );
  const load = $derived(app.selected ? app.selected.online / (app.selected.maxPlayers || 1) : 0);
  const locked = $derived(app.busy || app.phase === 'running');
</script>

<footer class="dock">
  <div class="server-wrap">
    <button
      class="server"
      class:open={app.serversOpen}
      onclick={() => app.toggleServers()}
      disabled={locked}
      aria-expanded={app.serversOpen}
    >
      <span class="meta">
        <span class="caption">Сервер</span>
        {#if app.selected}
          {@const s = app.selected}
          <span class="row">
            <span class="sname">{s.name}</span>
            {#if s.multiplier > 1}<span class="tag tag-nova">x{s.multiplier} опыт</span>{/if}
          </span>
          <span class="row sub tnum">
            <span class="load"><span style:transform="scaleX({load})" class:hot={load > 0.9}></span></span>
            {num(s.online)}
            {#if s.queue}<span class="queue">очередь {num(s.queue)}</span>{/if}
          </span>
        {:else}
          <span class="sname">Выберите сервер</span>
        {/if}
      </span>
      <ChevronUp size={16} strokeWidth={1.6} class="chev" />
    </button>
  </div>

  <div class="status" aria-live="polite">
    {#if app.phase === 'downloading' && app.progress}
      {@const p = app.progress}
      <div class="line">
        <span class="what">{app.paused ? 'Загрузка на паузе' : 'Загрузка ресурсов'}</span>
        <span class="file mono">{p.file}</span>
      </div>
      <div class="track"><div class="fillbar" style:transform="scaleX({pct})"></div></div>
      <div class="line stats tnum">
        <span>{bytes(p.done, 2)} из {bytes(p.total, 2)}</span>
        <span class="speed">{app.paused ? '—' : `${bytes(p.speed)}/с`}</span>
        {#if trail}
          <svg class="spark" viewBox="0 0 64 16" preserveAspectRatio="none" aria-hidden="true"><polyline points={trail} /></svg>
        {/if}
        <span>{app.paused || eta < 0 ? 'пауза' : `осталось ${duration(eta)}`}</span>
      </div>
    {:else if app.phase === 'verifying' && app.progress}
      <div class="line"><span class="what">{app.progress.file}</span></div>
      <div class="track"><div class="fillbar" style:transform="scaleX({pct})"></div></div>
      <div class="line stats tnum"><span>{num(app.progress.files[0])} из {num(app.progress.files[1])} файлов</span></div>
    {:else if app.phase === 'checking' || app.phase === 'launching'}
      <div class="line">
        <span class="what">{app.phase === 'checking' ? 'Проверяем обновления клиента' : 'Запускаем RAGE:MP'}</span>
      </div>
      <div class="track"><div class="scan"></div></div>
      <div class="line stats">
        <span>{app.phase === 'checking' ? 'Сравниваем файлы с сервером' : `Подключаемся к ${app.selected?.name}`}</span>
      </div>
    {:else if app.phase === 'running'}
      <div class="line"><span class="what">Вы на сервере {app.selected?.name}</span></div>
      <div class="line stats tnum">
        <span>В игре {duration((now - app.sessionStarted) / 1000)}</span>
        {#if app.edition}<span>GTA V {app.edition === 'enhanced' ? 'Enhanced · DirectX 12' : 'Legacy · DirectX 11'}</span>{/if}
      </div>
    {:else}
      <div class="line">
        <span class="what">{app.status?.ragempPath ? 'Готово к запуску' : 'RAGE:MP не найден'}</span>
      </div>
      <div class="line stats">
        {#if app.status?.ragempPath}
          <GameSwitch />
        {:else}
          <span>Укажите папку RAGE:MP в настройках</span>
          <button class="link" onclick={() => app.go('settings')}>Настройки</button>
        {/if}
      </div>
    {/if}
  </div>

  <div class="actions">
    {#if app.phase === 'downloading'}
      <button class="icon-btn" aria-label={app.paused ? 'Продолжить' : 'Пауза'} onclick={() => app.togglePause()}>
        {#if app.paused}<Play size={16} strokeWidth={1.6} />{:else}<Pause size={16} strokeWidth={1.6} />{/if}
      </button>
    {/if}
    {#if app.busy}
      <button class="icon-btn" aria-label="Отменить" onclick={() => app.stop()}><X size={17} strokeWidth={1.6} /></button>
    {:else if app.phase === 'running'}
      <button class="btn btn-secondary btn-sm" onclick={() => app.stop()}>Закрыть игру</button>
    {/if}
  </div>

  <button
    class="cta"
    class:busy={app.busy}
    class:running={app.phase === 'running'}
    onclick={() => app.play()}
    disabled={locked}
  >
    <span class="cta-fill" style:transform="scaleX({fill})"></span>
    <span class="cta-label">
      {#if app.phase === 'running'}<span class="live"></span>{/if}
      {label}
    </span>
    {#if app.busy}
      <span class="cta-label ink" style:clip-path="inset(0 {100 - fill * 100}% 0 0)" aria-hidden="true">{label}</span>
    {/if}
  </button>
</footer>

<style>
  .dock {
    position: relative;
    z-index: 15;
    display: flex;
    align-items: center;
    gap: 20px;
    height: var(--dock);
    padding-left: 12px;
    background: var(--bg-deep);
    box-shadow: inset 0 1px 0 var(--line);
  }

  .server-wrap {
    position: relative;
    align-self: stretch;
    display: flex;
    align-items: center;
  }

  .server {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 220px;
    height: 60px;
    padding: 0 12px;
    border-radius: var(--r);
    text-align: left;
    transition: background-color var(--fast) var(--ease);
  }

  .server:hover:not(:disabled),
  .server.open {
    background: var(--raised);
  }

  .server:disabled {
    opacity: 0.55;
  }

  .server :global(.chev) {
    flex: none;
    color: var(--fg-3);
    transition: transform var(--mid) var(--ease);
  }

  .server.open :global(.chev) {
    transform: rotate(180deg);
  }

  .meta {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .sname {
    font-size: 15px;
    line-height: 20px;
    font-weight: 600;
  }

  .sub {
    font-size: 12px;
    line-height: 16px;
    color: var(--fg-3);
  }

  .load {
    position: relative;
    width: 40px;
    height: 2px;
    overflow: hidden;
    background: var(--line-2);
  }

  .load span {
    position: absolute;
    inset: 0;
    background: var(--ok);
    transform-origin: left;
    transition: transform 600ms var(--ease);
  }

  .load span.hot {
    background: var(--warn);
  }

  .queue {
    color: var(--warn);
  }

  .status {
    display: grid;
    flex: 1;
    gap: 6px;
    min-width: 0;
    overflow: hidden;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    white-space: nowrap;
  }

  .what {
    overflow: hidden;
    font-size: 14px;
    font-weight: 500;
    text-overflow: ellipsis;
  }

  .file {
    overflow: hidden;
    font-size: 11px;
    color: var(--fg-3);
    text-overflow: ellipsis;
  }

  .stats {
    font-size: 12px;
    line-height: 16px;
    color: var(--fg-3);
  }

  .speed {
    min-width: 68px;
    color: var(--fg-2);
  }

  .spark {
    width: 64px;
    height: 16px;
    margin-left: -4px;
  }

  .spark polyline {
    fill: none;
    stroke: var(--fg-3);
    stroke-width: 1.25;
    vector-effect: non-scaling-stroke;
  }

  .track {
    position: relative;
    height: 3px;
    overflow: hidden;
    background: var(--line-2);
  }

  .fillbar {
    position: absolute;
    inset: 0;
    transform-origin: left;
    background: var(--nova);
    transition: transform 120ms linear;
  }

  .scan {
    position: absolute;
    inset: 0;
    width: 28%;
    background: var(--nova);
    animation: scan 1.1s var(--ease) infinite;
  }

  @keyframes scan {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(360%);
    }
  }

  .link {
    color: var(--fg-2);
    text-decoration: underline;
    text-decoration-color: var(--line-3);
    text-underline-offset: 3px;
    transition: color var(--fast) var(--ease);
  }

  .link:hover {
    color: var(--fg);
  }

  .actions {
    display: flex;
    gap: 4px;
  }

  .cta {
    position: relative;
    align-self: stretch;
    flex: none;
    width: 220px;
    overflow: hidden;
    clip-path: polygon(16px 0, 100% 0, 100% 100%, 0 100%);
    background: var(--nova);
    color: var(--nova-ink);
    transition: background-color var(--fast) var(--ease);
  }

  .cta:hover:not(:disabled) {
    background: var(--nova-hi);
  }

  .cta:active:not(:disabled) .cta-label {
    transform: translateY(1px);
  }

  .cta.busy,
  .cta.running {
    background: var(--raised);
    color: var(--fg);
  }

  .cta-fill {
    position: absolute;
    inset: 0;
    transform-origin: left;
    background: var(--nova);
    transition: transform 140ms linear;
  }

  .cta-label {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding-left: 8px;
    font-size: 17px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    font-variant-numeric: tabular-nums;
  }

  .cta-label.ink {
    color: var(--nova-ink);
    transition: clip-path 140ms linear;
  }

  .live {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
  }

  @media (max-width: 1150px) {
    .dock {
      gap: 14px;
    }

    .server {
      width: 190px;
    }

    .cta {
      width: 190px;
    }
  }
</style>
