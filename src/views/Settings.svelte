<script lang="ts">
  import { onMount } from 'svelte';
  import {
    CircleCheck, Cpu, Folder, Gamepad2, HardDrive, Info, MemoryStick, Monitor, Paintbrush, Palette, RefreshCw, Rocket,
    Search, TriangleAlert, Wrench,
  } from '@lucide/svelte';
  import { bridge, type SystemInfo } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { bytes } from '$lib/format';
  import Segmented from '$lib/ui/Segmented.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import ThemeEditor from '$lib/theme/ThemeEditor.svelte';

  type Section = 'game' | 'launcher' | 'look' | 'ui' | 'system' | 'about';

  const sections: { id: Section; title: string; icon: typeof Gamepad2 }[] = [
    { id: 'game', title: 'Игра', icon: Gamepad2 },
    { id: 'launcher', title: 'Лаунчер', icon: Rocket },
    { id: 'look', title: 'Оформление', icon: Paintbrush },
    { id: 'ui', title: 'Интерфейс', icon: Palette },
    { id: 'system', title: 'Компьютер', icon: Monitor },
    { id: 'about', title: 'О лаунчере', icon: Info },
  ];

  let section = $state<Section>('game');
  let sys = $state<SystemInfo | null>(null);
  let detecting = $state(false);
  let checking = $state(false);
  let scroller: HTMLDivElement;

  const GB = 1024 ** 3;

  let core = $state({ running: false, dir: '' });
  async function connectCore() {
    const { invoke } = await import('@tauri-apps/api/core');
    const dir = await invoke<string | null>('core_pick_dir', { title: 'Папка NOVA RP Launcher' });
    if (!dir) return;
    try {
      core = await invoke('core_connect', { dir });
      app.toast('success', 'Ядро подключено', 'Перезапустите лаунчер, чтобы загрузить настоящие данные');
    } catch (e) {
      app.toast('error', 'Не та папка', String(e));
    }
  }

  onMount(() => {
    bridge.system.info().then((s) => (sys = s));
    app.refreshGames();
    if (bridge.runtime === 'tauri') import('@tauri-apps/api/core').then(({ invoke }) => invoke<typeof core>('core_status').then((s) => (core = s)));
  });

  function jump(id: Section) {
    section = id;
    scroller.querySelector(`#s-${id}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }

  function onscroll() {
    const top = scroller.getBoundingClientRect().top;
    let current: Section = 'game';
    for (const s of sections) {
      const el = scroller.querySelector(`#s-${s.id}`);
      if (el && el.getBoundingClientRect().top - top < 120) current = s.id;
    }
    section = current;
  }

  async function detect() {
    detecting = true;
    const path = await bridge.game.detectGta();
    detecting = false;
    if (path) {
      app.toast('success', 'GTA V найдена', path);
      app.refreshStatus();
      app.refreshGames();
    } else {
      app.toast('error', 'GTA V не найдена', 'Укажите папку с игрой вручную');
    }
  }

  async function pick(kind: 'gta' | 'ragemp') {
    const res = kind === 'gta' ? await bridge.game.pickGta() : await bridge.game.pickRagemp();
    if (res.canceled) return;
    if (!res.valid) {
      app.toast('error', 'Не та папка', kind === 'gta' ? 'В ней нет GTA5.exe' : 'В ней нет updater.exe от RAGE:MP');
      return;
    }
    app.toast('success', 'Путь сохранён', res.path);
    app.refreshStatus();
  }

  async function checkUpdates() {
    checking = true;
    await app.checkUpdate(true);
    checking = false;
  }

  const checks = $derived.by(() => {
    if (!sys) return [];
    const st = app.status;
    return [
      { ok: sys.ramTotal >= 8 * GB || !sys.ramTotal, warn: sys.ramTotal > 0 && sys.ramTotal < 16 * GB, title: 'Оперативная память', text: sys.ramTotal ? `${bytes(sys.ramTotal, 0)} · рекомендуем от 16 ГБ` : 'Не удалось определить' },
      { ok: sys.diskFree >= 35 * GB, warn: false, title: 'Свободное место', text: `${bytes(sys.diskFree, 0)} на ${sys.diskMount} · нужно ~35 ГБ` },
      { ok: app.games.length > 0, warn: false, title: 'GTA V', text: app.games.length ? `Найдено копий: ${app.games.length}` : 'Не найдена — укажите папку' },
      { ok: !!st?.ragempPath, warn: false, title: 'RAGE Multiplayer', text: st?.ragempPath ? 'Установлен' : 'Лаунчер установит его при первом запуске' },
    ];
  });

  const ready = $derived(checks.filter((c) => c.ok).length);
</script>

<div class="settings">
  <nav>
    <h1 class="title">Настройки</h1>
    {#each sections as s (s.id)}
      <button class:on={section === s.id} onclick={() => jump(s.id)}>
        <s.icon size={16} />
        {s.title}
      </button>
    {/each}
  </nav>

  <div class="content" bind:this={scroller} {onscroll}>
    <section id="s-game">
      <h2>Игра</h2>
      <div class="panel group">
        {#each [['legacy', 'Legacy'], ['enhanced', 'Enhanced']] as const as [ed, name] (ed)}
          {@const copies = app.games.filter((g) => g.edition === ed)}
          {#each copies as g (g.path)}
            <div class="row">
              <div class="txt">
                <span class="t">GTA V {name} · {g.platform === 'steam' ? 'Steam' : g.platform === 'epic' ? 'Epic Games' : 'Rockstar'}</span>
                <span class="path mono">{g.path}</span>
              </div>
              {#if g.path.toLowerCase() === app.currentGame.toLowerCase()}
                <span class="tag tag-ok">Используется</span>
              {:else}
                <button class="btn btn-secondary btn-sm" onclick={() => app.selectGame(g)} disabled={app.busy || app.phase === 'running'}>Выбрать</button>
              {/if}
              <button class="btn btn-quiet btn-sm" onclick={() => app.pickGame(ed)}><Folder size={14} /> Изменить</button>
            </div>
          {:else}
            <div class="row">
              <div class="txt">
                <span class="t">GTA V {name}</span>
                <span class="d">Не найдена — укажите папку, где лежит {ed === 'enhanced' ? 'GTA5_Enhanced.exe' : 'GTA5.exe'}</span>
              </div>
              <button class="btn btn-secondary btn-sm" onclick={() => app.pickGame(ed)}><Folder size={14} /> Указать папку</button>
            </div>
          {/each}
        {/each}
        <div class="row">
          <div class="txt">
            <span class="t">Поиск GTA V</span>
            <span class="d">Steam, Epic Games и Rockstar Launcher: найдём обе версии сами</span>
          </div>
          <button class="btn btn-quiet btn-sm" onclick={detect} disabled={detecting}>
            <Search size={14} class={detecting ? 'spin' : ''} /> Найти
          </button>
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Папка RAGE:MP</span>
            <span class="path mono">{app.status?.ragempPath || 'Не установлен'}</span>
          </div>
          <button class="btn btn-secondary btn-sm" onclick={() => pick('ragemp')}><Folder size={14} /> Изменить</button>
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Проверка файлов</span>
            <span class="d">Сверим контрольные суммы и докачаем только повреждённые файлы — не всю игру</span>
          </div>
          <button class="btn btn-secondary btn-sm" onclick={() => app.repair()} disabled={app.busy}><Wrench size={14} /> Проверить</button>
        </div>
      </div>
    </section>

    <section id="s-launcher">
      <h2>Лаунчер</h2>
      <div class="panel group">
        <div class="row">
          <div class="txt">
            <span class="t">После запуска игры</span>
            <span class="d">Что делать с окном лаунчера, когда игра открылась</span>
          </div>
          <Segmented
            size="sm"
            options={['minimize', 'tray', 'keep'] as const}
            value={app.settings.afterLaunch}
            labels={{ minimize: 'Свернуть', tray: 'В трей', keep: 'Оставить' }}
            onchange={(v) => app.saveSettings({ afterLaunch: v })}
          />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Ограничение скорости загрузки</span>
            <span class="d">Чтобы не мешать другим в сети, пока качаются ресурсы</span>
          </div>
          <div class="slider">
            <input
              type="range"
              min="0"
              max="200"
              step="10"
              value={app.settings.speedLimit}
              style="--v: {app.settings.speedLimit / 2}%"
              oninput={(e) => app.saveSettings({ speedLimit: +e.currentTarget.value })}
            />
            <span class="tnum">{app.settings.speedLimit ? `${app.settings.speedLimit} МБ/с` : 'Без ограничений'}</span>
          </div>
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Запускать вместе с Windows</span>
            <span class="d">Лаунчер стартует свёрнутым и заранее докачивает обновления</span>
          </div>
          <Switch label="Автозапуск" checked={app.settings.autostart} onchange={(v) => app.saveSettings({ autostart: v })} />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Обновлять автоматически</span>
            <span class="d">Новая версия ставится при следующем запуске, без лишних окон</span>
          </div>
          <Switch label="Автообновление" checked={app.settings.autoUpdate} onchange={(v) => app.saveSettings({ autoUpdate: v })} />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Анонимная статистика</span>
            <span class="d">Случайный номер установки, версия лаунчера, версия GTA V и сервер при запуске игры. Без ника, почты, IP и данных NOVA ID — помогает автору понять, сколько нас и что чинить</span>
          </div>
          <Switch label="Анонимная статистика" checked={app.settings.telemetry} onchange={(v) => app.saveSettings({ telemetry: v })} />
        </div>
      </div>
    </section>

    <section id="s-look">
      <h2>Оформление</h2>
      <p class="lead">Готовая тема или своя — цвет за цветом. Всё меняется сразу, сохраняется само</p>
      <div class="panel group">
        <ThemeEditor />
      </div>
    </section>

    <section id="s-ui">
      <h2>Интерфейс</h2>
      <div class="panel group">
        <div class="row">
          <div class="txt">
            <span class="t">Анимации</span>
            <span class="d">«Как в системе» учитывает настройку Windows «Эффекты анимации»</span>
          </div>
          <Segmented
            size="sm"
            options={['system', 'full', 'reduced'] as const}
            value={app.settings.motion}
            labels={{ system: 'Как в системе', full: 'Все', reduced: 'Минимум' }}
            onchange={(v) => app.saveSettings({ motion: v })}
          />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Зимний режим</span>
            <span class="d">Лёгкий снегопад поверх интерфейса. «Авто» включает его с декабря по февраль. Пока окно свёрнуто или скрыто, снег стоит и ничего не нагружает. Снежинки разлетаются от курсора</span>
          </div>
          <Segmented
            size="sm"
            options={['auto', 'on', 'off'] as const}
            value={app.settings.winter}
            labels={{ auto: 'Авто', on: 'Вкл', off: 'Выкл' }}
            onchange={(v) => app.saveSettings({ winter: v })}
          />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Дайджест новостей</span>
            <span class="d">Показывать уведомление о главных новостях за неделю</span>
          </div>
          <Switch label="Дайджест" checked={app.settings.newsDigest} onchange={(v) => app.saveSettings({ newsDigest: v })} />
        </div>
        <div class="row">
          <div class="txt">
            <span class="t">Язык</span>
            <span class="d">English появится вместе с переводом игры</span>
          </div>
          <Segmented
            size="sm"
            options={['ru', 'en'] as const}
            value={app.settings.language}
            labels={{ ru: 'Русский', en: 'English' }}
            onchange={(v) => v === 'ru' && app.saveSettings({ language: v })}
          />
        </div>
      </div>
    </section>

    <section id="s-system">
      <h2>Компьютер</h2>
      <div class="panel group sys">
        {#if sys}
          <div class="ready">
            <div class="ring" style="--p: {ready / Math.max(1, checks.length)}"></div>
            <div>
              <span class="t big">{ready === checks.length ? 'Компьютер готов к игре' : 'Почти готово'}</span>
              <span class="d">Проверяем то, из-за чего чаще всего не запускается игра</span>
            </div>
          </div>
          <div class="checks">
            {#each checks as c (c.title)}
              <div class="check" class:ok={c.ok && !c.warn} class:warn={c.warn || !c.ok}>
                {#if c.ok && !c.warn}<CircleCheck size={16} />{:else}<TriangleAlert size={16} />{/if}
                <span class="txt"><span class="t">{c.title}</span><span class="d">{c.text}</span></span>
              </div>
            {/each}
          </div>
          <div class="specs">
            <div><Cpu size={15} /><span class="txt"><span class="d">Процессор</span><span class="t">{sys.cpu}{sys.cores ? ` · ${sys.cores} потоков` : ''}</span></span></div>
            <div><Monitor size={15} /><span class="txt"><span class="d">Видеокарта</span><span class="t">{sys.gpu}</span></span></div>
            <div><MemoryStick size={15} /><span class="txt"><span class="d">Память</span><span class="t">{sys.ramTotal ? bytes(sys.ramTotal, 0) : '—'}{sys.ramFree ? ` · свободно ${bytes(sys.ramFree, 1)}` : ''}</span></span></div>
            <div><HardDrive size={15} /><span class="txt"><span class="d">Диск {sys.diskMount}</span><span class="t">{bytes(sys.diskFree, 0)} свободно из {bytes(sys.diskTotal, 0)}</span></span></div>
          </div>
        {:else}
          <div class="skeleton" style="height: 180px; border-radius: 12px"></div>
        {/if}
      </div>
    </section>

    <section id="s-about">
      <h2>О лаунчере</h2>
      <div class="panel group">
        <div class="row">
          <div class="txt">
            <span class="t">NOVA Launcher {app.info.version}</span>
            <span class="d">{app.info.engine} · {app.info.runtime === 'tauri' ? 'ядро на Rust' : app.info.runtime === 'electron' ? 'совместимый режим' : 'демо-режим'}</span>
          </div>
          <button class="btn btn-secondary btn-sm" onclick={checkUpdates} disabled={checking}>
            <RefreshCw size={14} class={checking ? 'spin' : ''} /> Проверить обновления
          </button>
        </div>
        {#if bridge.runtime === 'tauri'}
          <div class="row">
            <div class="txt">
              <span class="t">Ядро NOVA</span>
              <span class="d">{core.running ? `Подключено: ${core.dir}` : 'Не найдено — укажите папку установленного NOVA RP Launcher'}</span>
            </div>
            <button class="btn btn-secondary btn-sm" onclick={connectCore}><Folder size={14} /> {core.running ? 'Сменить' : 'Указать папку'}</button>
          </div>
        {/if}
        <div class="row">
          <div class="txt">
            <span class="t">Сбросить настройки</span>
            <span class="d">Пути к игре и вход в NOVA ID не затронет</span>
          </div>
          <button
            class="btn btn-quiet btn-sm"
            onclick={() => {
              app.saveSettings({ afterLaunch: 'minimize', autostart: false, autoUpdate: true, speedLimit: 0, motion: 'system', newsDigest: true, telemetry: true });
              app.toast('info', 'Настройки сброшены');
            }}>Сбросить</button
          >
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    height: 100%;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 16px 24px 24px;
  }

  nav h1 {
    margin: 0 0 18px;
    font-size: 28px;
  }

  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 38px;
    padding: 0 12px;
    border-radius: var(--r);
    font-size: 13.5px;
    font-weight: 550;
    color: var(--fg-3);
    transition:
      background-color 140ms ease,
      color 140ms ease;
  }

  nav button:hover {
    color: var(--fg-2);
    background: rgb(var(--hl-rgb) / 0.035);
  }

  nav button.on {
    color: var(--fg);
    background: rgb(var(--hl-rgb) / 0.06);
  }

  nav button.on :global(svg) {
    color: var(--nova);
  }

  .content {
    overflow-y: auto;
    padding: 10px 24px 40vh 8px;
    scroll-behavior: smooth;
  }

  section + section {
    margin-top: 28px;
  }

  .lead {
    margin: -6px 0 10px;
    font-size: 12.5px;
    color: var(--fg-3);
  }

  h2 {
    margin: 4px 0 10px;
    font-size: 14px;
    font-weight: 600;
  }

  .group {
    padding: 4px 18px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 68px;
    padding: 12px 0;
  }

  .row + .row {
    border-top: 1px solid var(--line);
  }

  .txt {
    display: grid;
    flex: 1;
    gap: 3px;
    min-width: 0;
  }

  .t {
    font-size: 13.5px;
    font-weight: 600;
  }

  .t.big {
    display: block;
    font-size: 16px;
    font-weight: 700;
  }

  .d {
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .path {
    overflow: hidden;
    font-size: 12px;
    color: var(--fg-2);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row :global(.spin) {
    animation: spin 900ms linear infinite;
  }

  .slider {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .slider span {
    min-width: 116px;
    font-size: 12.5px;
    color: var(--fg-2);
  }

  input[type='range'] {
    width: 180px;
    height: 20px;
    margin: 0;
    background: none;
    appearance: none;
    cursor: pointer;
  }

  input[type='range']::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: var(--r);
    background: linear-gradient(90deg, var(--nova) var(--v), rgb(var(--hl-rgb) / 0.1) var(--v));
  }

  input[type='range']::-webkit-slider-thumb {
    width: 18px;
    height: 18px;
    margin-top: -7px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.4);
    appearance: none;
    transition: transform 140ms var(--ease);
  }

  input[type='range']:active::-webkit-slider-thumb {
    transform: scale(1.15);
  }

  .sys {
    padding: 18px;
  }

  .ready {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .ring {
    display: grid;
    place-items: center;
    width: 58px;
    height: 58px;
    border-radius: 50%;
    background: conic-gradient(var(--nova) calc(var(--p) * 360deg), rgb(var(--hl-rgb) / 0.08) 0);
    mask: radial-gradient(circle, transparent 22px, #000 23px);
  }

  .ready > div:last-child {
    display: grid;
    gap: 3px;
  }

  .checks {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin: 18px 0;
  }

  .check {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px;
    border-radius: var(--r-panel);
    background: rgb(var(--hl-rgb) / 0.03);
  }

  .check.ok :global(svg) {
    color: var(--ok);
  }

  .check.warn :global(svg) {
    color: var(--warn);
  }

  .check :global(svg) {
    flex: none;
    margin-top: 1px;
  }

  .specs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px 20px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }

  .specs > div {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    color: var(--fg-3);
  }

  .specs :global(svg) {
    flex: none;
    margin-top: 3px;
  }
</style>
