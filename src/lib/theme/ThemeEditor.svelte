<script lang="ts">
  import { slide } from 'svelte/transition';
  import { ChevronDown, ClipboardPaste, Copy, Dices, RotateCcw, TriangleAlert, Undo2 } from '@lucide/svelte';
  import { app } from '$lib/state/app.svelte';
  import Switch from '$lib/ui/Switch.svelte';
  import ColorPicker from './ColorPicker.svelte';
  import {
    DEFAULT_THEME, PRESETS, TOKEN_LABELS, contrast, decodeTheme, deriveTokens, encodeTheme, normalizeTheme, randomTheme,
    sameTheme, type Theme, type TokenKey,
  } from './theme';

  const theme = $derived(normalizeTheme(app.settings.theme ?? DEFAULT_THEME));
  const tokens = $derived(deriveTokens(theme));
  const active = $derived(PRESETS.find((p) => sameTheme(p.theme, theme))?.id ?? 'custom');

  type BaseKey = 'accent' | 'bg' | 'text' | 'ok' | 'warn' | 'bad';
  const BASE: { key: BaseKey; title: string; hint: string }[] = [
    { key: 'accent', title: 'Акцент', hint: 'Кнопки, выделение, активные пункты меню' },
    { key: 'bg', title: 'Фон', hint: 'Из него выводятся панели и карточки' },
    { key: 'text', title: 'Текст', hint: 'Второстепенный текст и подписи — его оттенки' },
    { key: 'ok', title: 'Успех', hint: 'Онлайн, готово, установлено' },
    { key: 'warn', title: 'Предупреждение', hint: 'Очередь, внимание' },
    { key: 'bad', title: 'Ошибка', hint: 'Сбои, удаление' },
  ];
  const ACCENTS = ['#ffc300', '#ff7a45', '#ef4444', '#ff7eb6', '#a78bfa', '#5ac8fa', '#3ddc97', '#b4f03c', '#e5e5e5'];
  const BGS = ['#0d0d0e', '#000000', '#0a0d12', '#0e0c14', '#120d0b', '#0a0f0d', '#16181d', '#f1efe9'];

  let open = $state<BaseKey | TokenKey | null>(null);
  let fine = $state(false);
  let code = $state('');
  let history = $state<Theme[]>([]);

  function set(next: Theme, remember = false) {
    if (remember) history = [...history.slice(-19), theme];
    app.setTheme(next);
  }

  function base(key: BaseKey, hex: string) {
    set({ ...theme, [key]: hex });
  }

  function override(key: TokenKey, hex: string | null) {
    const overrides = { ...theme.overrides };
    if (hex) overrides[key] = hex;
    else delete overrides[key];
    set({ ...theme, overrides });
  }

  function toggle(key: BaseKey | TokenKey) {
    if (open !== key) history = [...history.slice(-19), theme];
    open = open === key ? null : key;
  }

  function undo() {
    const prev = history.at(-1);
    if (!prev) return;
    history = history.slice(0, -1);
    app.setTheme(prev);
  }

  async function copyCode() {
    const c = encodeTheme(theme);
    try {
      await navigator.clipboard.writeText(c);
      app.toast('success', 'Код темы скопирован', 'Отправьте его другу — он вставит его у себя в настройках');
    } catch {
      code = c;
      app.toast('info', 'Скопируйте код из поля ниже');
    }
  }

  function applyCode() {
    const t = decodeTheme(code);
    if (!t) {
      app.toast('error', 'Код не подошёл', 'Нужна строка, которая начинается с NOVA-THEME:');
      return;
    }
    set(t, true);
    code = '';
    app.toast('success', 'Тема применена');
  }

  const warnText = $derived(contrast(tokens.bg, tokens.fg) < 4.5);
  const warnInk = $derived(contrast(tokens.nova, tokens.novaInk) < 3);
  const warnAccent = $derived(contrast(tokens.nova, tokens.bg) < 2);
</script>

<div class="editor">
  <div class="presets">
    {#each PRESETS as p (p.id)}
      {@const k = deriveTokens(p.theme)}
      <button
        class="preset"
        class:on={active === p.id}
        onclick={() => set(p.theme, true)}
        aria-pressed={active === p.id}
        style="--p-bg: {k.bg}; --p-panel: {k.panel}; --p-raised: {k.raised}; --p-fg: {k.fg}; --p-fg3: {k.fg3}; --p-nova: {k.nova}; --p-r: {p.theme.radius}px"
      >
        <span class="mini" aria-hidden="true">
          <span class="m-side"><i></i><i class="hot"></i><i></i></span>
          <span class="m-body">
            <span class="m-line w70"></span>
            <span class="m-line w40"></span>
            <span class="m-card"><span class="m-btn"></span></span>
          </span>
        </span>
        <span class="p-name">{p.name}</span>
      </button>
    {/each}
    <button class="preset custom" class:on={active === 'custom'} onclick={() => set(randomTheme(), true)} title="Случайная тема">
      <span class="mini rnd" aria-hidden="true"><Dices size={22} /></span>
      <span class="p-name">{active === 'custom' ? 'Своя' : 'Случайная'}</span>
    </button>
  </div>

  <div class="rows">
    {#each BASE as b (b.key)}
      <div class="row">
        <button class="swatch" style="background: {theme[b.key]}" onclick={() => toggle(b.key)} aria-expanded={open === b.key} aria-label="Изменить: {b.title}"></button>
        <button class="txt" onclick={() => toggle(b.key)}>
          <span class="t">{b.title}</span>
          <span class="d">{b.hint}</span>
        </button>
        <span class="hexv mono">{theme[b.key].toUpperCase()}</span>
      </div>
      {#if open === b.key}
        <div class="pick" transition:slide={{ duration: 180 }}>
          <ColorPicker
            value={theme[b.key]}
            onchange={(hex) => base(b.key, hex)}
            swatches={b.key === 'accent' ? ACCENTS : b.key === 'bg' ? BGS : []}
          />
        </div>
      {/if}
    {/each}
  </div>

  <div class="sliders">
    <label>
      <span class="t">Глубина панелей</span>
      <input type="range" min="0.3" max="3" step="0.05" value={theme.depth} style="--v: {((theme.depth - 0.3) / 2.7) * 100}%" oninput={(e) => set({ ...theme, depth: +e.currentTarget.value })} />
      <span class="val tnum">{theme.depth.toFixed(2)}×</span>
    </label>
    <label>
      <span class="t">Подсветка акцентом</span>
      <input type="range" min="0" max="2" step="0.05" value={theme.glow} style="--v: {(theme.glow / 2) * 100}%" oninput={(e) => set({ ...theme, glow: +e.currentTarget.value })} />
      <span class="val tnum">{Math.round(theme.glow * 100)}%</span>
    </label>
    <label>
      <span class="t">Скругление углов</span>
      <input type="range" min="0" max="16" step="1" value={theme.radius} style="--v: {(theme.radius / 16) * 100}%" oninput={(e) => set({ ...theme, radius: +e.currentTarget.value })} />
      <span class="val tnum">{theme.radius} px</span>
    </label>
    <div class="sw-row">
      <span class="t">Логотип NOVA в цвет акцента</span>
      <Switch label="Логотип в цвет акцента" checked={theme.logoAccent} onchange={(v) => set({ ...theme, logoAccent: v })} />
    </div>
  </div>

  {#if warnText || warnInk || warnAccent}
    <div class="warn" transition:slide={{ duration: 160 }}>
      <TriangleAlert size={15} />
      <span>
        {#if warnText}Текст плохо читается на этом фоне. {/if}
        {#if warnInk}Надписи на кнопках сливаются с акцентом. {/if}
        {#if warnAccent}Акцент почти не виден на фоне.{/if}
      </span>
    </div>
  {/if}

  <button class="fine-toggle" onclick={() => (fine = !fine)} aria-expanded={fine}>
    <ChevronDown size={15} style="transform: rotate({fine ? 180 : 0}deg); transition: transform 160ms" />
    Тонкая настройка: каждый цвет по отдельности
    {#if Object.keys(theme.overrides).length}<span class="tag">{Object.keys(theme.overrides).length} изменено</span>{/if}
  </button>
  {#if fine}
    <div class="fine" transition:slide={{ duration: 200 }}>
      {#each Object.keys(TOKEN_LABELS) as TokenKey[] as key (key)}
        {@const own = theme.overrides[key]}
        <div class="frow">
          <button class="swatch sm" style="background: {tokens[key]}" onclick={() => toggle(key)} aria-label="Изменить: {TOKEN_LABELS[key]}"></button>
          <button class="ft" onclick={() => toggle(key)}>{TOKEN_LABELS[key]}</button>
          <span class="hexv mono" class:own>{tokens[key].toUpperCase()}</span>
          {#if own}
            <button class="btn btn-quiet btn-sm" onclick={() => override(key, null)} title="Вернуть вычисленный цвет"><RotateCcw size={13} /></button>
          {/if}
        </div>
        {#if open === key}
          <div class="pick" transition:slide={{ duration: 180 }}>
            <ColorPicker value={tokens[key]} onchange={(hex) => override(key, hex)} />
          </div>
        {/if}
      {/each}
    </div>
  {/if}

  <div class="actions">
    <button class="btn btn-secondary btn-sm" onclick={copyCode}><Copy size={14} /> Поделиться темой</button>
    <div class="paste">
      <input class="mono" placeholder="NOVA-THEME:… — вставьте код друга" bind:value={code} spellcheck="false" onkeydown={(e) => e.key === 'Enter' && applyCode()} />
      <button class="btn btn-secondary btn-sm" onclick={applyCode} disabled={!code.trim()}><ClipboardPaste size={14} /> Применить</button>
    </div>
    <span class="grow"></span>
    <button class="btn btn-quiet btn-sm" onclick={undo} disabled={!history.length}><Undo2 size={14} /> Отменить</button>
    <button class="btn btn-quiet btn-sm" onclick={() => set(DEFAULT_THEME, true)} disabled={active === 'nova'}><RotateCcw size={14} /> Вернуть NOVA</button>
  </div>
</div>

<style>
  .editor {
    display: grid;
    gap: 16px;
    padding: 16px 0;
  }

  .presets {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: 10px;
  }

  .preset {
    display: grid;
    gap: 6px;
    padding: 6px;
    border-radius: var(--r-panel);
    text-align: left;
    box-shadow: inset 0 0 0 1px var(--line);
    transition:
      box-shadow var(--fast) var(--ease),
      transform var(--fast) var(--ease);
  }

  .preset:hover {
    box-shadow: inset 0 0 0 1px var(--line-3);
    transform: translateY(-1px);
  }

  .preset.on {
    box-shadow:
      inset 0 0 0 1px var(--nova),
      0 0 0 3px rgb(var(--nova-rgb) / 0.15);
  }

  .mini {
    display: grid;
    grid-template-columns: 22% 1fr;
    height: 58px;
    overflow: hidden;
    border-radius: var(--p-r);
    background: var(--p-bg);
  }

  .mini.rnd {
    display: grid;
    place-items: center;
    grid-template-columns: 1fr;
    color: var(--fg-2);
    background: conic-gradient(from 90deg, #ff7a4533, #a78bfa33, #5ac8fa33, #3ddc9733, #ffc30033, #ff7a4533);
  }

  .m-side {
    display: grid;
    align-content: start;
    gap: 4px;
    padding: 8px 4px;
    background: var(--p-panel);
  }

  .m-side i {
    height: 3px;
    border-radius: 2px;
    background: var(--p-fg3);
    opacity: 0.6;
  }

  .m-side i.hot {
    background: var(--p-nova);
    opacity: 1;
  }

  .m-body {
    display: grid;
    align-content: start;
    gap: 4px;
    padding: 8px 6px;
  }

  .m-line {
    height: 4px;
    border-radius: 2px;
    background: var(--p-fg);
  }

  .m-line.w40 {
    width: 40%;
    background: var(--p-fg3);
  }

  .m-line.w70 {
    width: 70%;
  }

  .m-card {
    display: flex;
    justify-content: flex-end;
    margin-top: 3px;
    padding: 4px;
    border-radius: calc(var(--p-r) * 0.8);
    background: var(--p-raised);
  }

  .m-btn {
    width: 22px;
    height: 8px;
    border-radius: calc(var(--p-r) * 0.6);
    background: var(--p-nova);
  }

  .p-name {
    padding: 0 2px 2px;
    font-size: 12px;
    font-weight: 600;
  }

  .rows,
  .fine {
    display: grid;
  }

  .row,
  .frow {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 9px 0;
  }

  .row + .row,
  .pick + .row {
    border-top: 1px solid var(--line);
  }

  .swatch {
    flex: none;
    width: 34px;
    height: 34px;
    border-radius: var(--r-panel);
    box-shadow:
      inset 0 0 0 1px rgb(var(--hl-rgb) / 0.12),
      0 2px 8px rgb(0 0 0 / 0.3);
    transition: transform var(--fast) var(--ease);
  }

  .swatch:hover {
    transform: scale(1.06);
  }

  .swatch.sm {
    width: 22px;
    height: 22px;
  }

  .txt {
    display: grid;
    flex: 1;
    gap: 2px;
    min-width: 0;
    text-align: left;
  }

  .t {
    font-size: 13.5px;
    font-weight: 600;
  }

  .d {
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .hexv {
    font-size: 12px;
    color: var(--fg-3);
  }

  .hexv.own {
    color: var(--nova);
  }

  .pick {
    padding: 4px 0 14px 46px;
  }

  .fine .pick {
    padding-left: 34px;
  }

  .ft {
    flex: 1;
    font-size: 13px;
    text-align: left;
    color: var(--fg-2);
  }

  .sliders {
    display: grid;
    gap: 6px;
    padding-top: 12px;
    border-top: 1px solid var(--line);
  }

  .sliders label,
  .sw-row {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 36px;
  }

  .sliders .t {
    flex: 1;
  }

  .val {
    min-width: 54px;
    font-size: 12.5px;
    text-align: right;
    color: var(--fg-2);
  }

  input[type='range'] {
    width: 220px;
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
  }

  .warn {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--r-panel);
    font-size: 12.5px;
    color: var(--warn);
    background: rgb(var(--warn-rgb) / 0.1);
  }

  .fine-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 0 0;
    border-top: 1px solid var(--line);
    font-size: 13px;
    font-weight: 600;
    color: var(--fg-2);
  }

  .fine-toggle:hover {
    color: var(--fg);
  }

  .fine-toggle .tag {
    margin-left: 4px;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding-top: 14px;
    border-top: 1px solid var(--line);
  }

  .paste {
    display: flex;
    gap: 6px;
  }

  .paste input {
    width: 250px;
    height: 30px;
    padding: 0 10px;
    border: 0;
    border-radius: var(--r);
    background: var(--raised);
    color: var(--fg);
    font-size: 12px;
    box-shadow: inset 0 0 0 1px var(--line-2);
    user-select: text;
  }

  .paste input:focus {
    outline: none;
    box-shadow: inset 0 0 0 1px var(--nova);
  }

  .grow {
    flex: 1;
  }
</style>
