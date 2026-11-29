<script lang="ts">
  import { Check, Copy, Gamepad2, Laptop, Lock, LogOut, ShieldCheck, Smartphone, Trophy } from '@lucide/svelte';
  import { bridge } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { ago, dateLong, initials, money, num } from '$lib/format';

  const p = $derived(app.profile);
  let copied = $state(false);
  let revoking = $state<string | null>(null);

  $effect(() => {
    if (app.signedIn && !app.profile) app.loadProfile();
  });

  async function copyId() {
    if (!p) return;
    await navigator.clipboard?.writeText(p.novaId).catch(() => {});
    copied = true;
    setTimeout(() => (copied = false), 1400);
  }

  async function revoke(id: string) {
    revoking = id;
    const ok = await bridge.auth.revokeSession(id);
    revoking = null;
    if (ok) {
      app.toast('success', 'Сессия завершена');
      app.loadProfile();
    }
  }

  const DAYS = ['понедельник', 'вторник', 'среда', 'четверг', 'пятница', 'суббота', 'воскресенье'];

  const weeks = $derived.by(() => {
    const a = p?.activity ?? [];
    const out: number[][] = [];
    for (let i = 0; i < a.length; i += 7) out.push(a.slice(i, i + 7));
    return out;
  });
  const recent = $derived(Math.round((p?.activity ?? []).reduce((s, v) => s + v, 0)));
  const avg = $derived(recent / Math.max(1, p?.activity.length ?? 1));
  const busiest = $derived.by(() => {
    const sums = Array(7).fill(0);
    (p?.activity ?? []).forEach((h, i) => (sums[i % 7] += h));
    return DAYS[sums.indexOf(Math.max(...sums))];
  });
  const done = $derived(p?.achievements.filter((a) => a.done).length ?? 0);
  const level = (h: number) => (h === 0 ? 0 : h < 2 ? 1 : h < 4 ? 2 : h < 6 ? 3 : 4);
  const device = (d: string) => (/chrome|safari|firefox/i.test(d) ? Laptop : /android|ios/i.test(d) ? Smartphone : Gamepad2);
</script>

<div class="page">
  {#if p}
    <header class="head">
      <span class="avatar">{initials(p.login)}</span>
      <div class="ident">
        <div class="name-row">
          <h1 class="title">{p.login}</h1>
          {#if p.status !== 'player'}<span class="tag tag-nova">VIP до {dateLong(p.vipUntil ?? '')}</span>{/if}
        </div>
        <div class="sub">
          <button class="nid tnum" onclick={copyId} title="Скопировать NOVA ID">
            {p.novaId}
            {#if copied}<Check size={13} strokeWidth={1.6} />{:else}<Copy size={13} strokeWidth={1.6} />{/if}
          </button>
          <span class="email">{p.email}</span>
          <span>С нами с {dateLong(p.createdAt)}</span>
        </div>
      </div>
    </header>

    <dl class="stats">
      <div><dt>В игре</dt><dd class="tnum">{num(p.hoursTotal)} ч</dd></div>
      <div><dt>Персонажи</dt><dd class="tnum">{p.characters.length}</dd></div>
      <div><dt>Достижения</dt><dd class="tnum">{done} из {p.achievements.length}</dd></div>
      <div class="coins">
        <dt>NOVA Coins</dt>
        <dd class="tnum">{num(p.coins)}</dd>
        <button class="btn btn-secondary btn-sm" onclick={() => app.open('shop')}>Пополнить</button>
      </div>
    </dl>

    <section>
      <h2>Персонажи</h2>
      <div class="table panel">
        <div class="tr th caption">
          <span>Персонаж</span><span>Сервер</span><span class="r">Уровень</span><span class="r">Наличные</span><span class="r">Банк</span><span class="r">В игре</span><span class="r">Заходил</span>
        </div>
        {#each p.characters as c (c.id)}
          <div class="tr tnum">
            <span class="who">
              <b>{c.name}</b>
              <span>{c.job}{c.faction !== '—' ? `, ${c.faction}` : ''}</span>
            </span>
            <span>{c.server}</span>
            <span class="r">{c.level}</span>
            <span class="r">{money(c.cash)}</span>
            <span class="r">{money(c.bank)}</span>
            <span class="r">{num(c.hours)} ч</span>
            <span class="r dim">{ago(c.lastSeen)}</span>
          </div>
        {/each}
      </div>
    </section>

    <div class="cols">
      <section class="panel block">
        <header>
          <h2>Активность</h2>
          <span class="caption tnum">{recent} ч за 15 недель</span>
        </header>
        <div class="activity">
          <div>
            <div class="heat" role="img" aria-label="Часы в игре по дням">
              {#each weeks as w, wi (wi)}
                <div class="week">
                  {#each w as h, di (di)}<span class="cell l{level(h)}" title="{h} ч"></span>{/each}
                </div>
              {/each}
            </div>
            <div class="legend caption">
              меньше
              {#each [0, 1, 2, 3, 4] as l (l)}<span class="cell l{l}"></span>{/each}
              больше
            </div>
          </div>
          <dl class="facts">
            <div><dt>В среднем</dt><dd class="tnum">{avg.toFixed(1).replace('.', ',')} ч в день</dd></div>
            <div><dt>Чаще всего</dt><dd>{busiest}</dd></div>
          </dl>
        </div>

        <h2 class="sub-h">Достижения</h2>
        <ul class="ach">
          {#each p.achievements as a (a.id)}
            <li class:done={a.done} title={a.hint}>
              <Trophy size={16} strokeWidth={1.6} />
              <span class="a-txt">
                <span class="a-t">{a.title}</span>
                <span class="caption">{a.done ? a.hint : a.progress ? `${a.progress}%` : 'не начато'}</span>
              </span>
            </li>
          {/each}
        </ul>
      </section>

      <section class="panel block">
        <header><h2>Безопасность</h2></header>
        <div class="srow">
          <ShieldCheck size={18} strokeWidth={1.6} class={p.twoFactor ? 'ok' : ''} />
          <span class="s-txt">
            <span>Код из письма при входе</span>
            <span class="caption">{p.twoFactor ? 'Включён для каждого нового устройства' : 'Выключен'}</span>
          </span>
        </div>
        <div class="srow">
          <Lock size={18} strokeWidth={1.6} />
          <span class="s-txt">
            <span>Пароль</span>
            <span class="caption">Меняется на сайте или через восстановление</span>
          </span>
          <button class="btn btn-secondary btn-sm" onclick={() => app.open('recover')}>Сменить</button>
        </div>

        <h2 class="sub-h">Активные сессии</h2>
        {#each p.sessions as s (s.id)}
          {@const Icon = device(s.device)}
          <div class="srow">
            <Icon size={18} strokeWidth={1.6} />
            <span class="s-txt">
              <span>{s.device}</span>
              <span class="caption">{s.location}, {s.lastActive}</span>
            </span>
            {#if s.current}
              <span class="caption">Это устройство</span>
            {:else}
              <button class="btn btn-quiet btn-sm" disabled={revoking === s.id} onclick={() => revoke(s.id)}>Завершить</button>
            {/if}
          </div>
        {/each}

        <button class="btn btn-danger out" onclick={() => app.signOut()}><LogOut size={15} strokeWidth={1.6} /> Выйти из NOVA ID</button>
      </section>
    </div>
  {:else}
    <div class="skeleton" style="height: 72px"></div>
    <div class="skeleton" style="height: 64px; margin-top: 16px"></div>
    <div class="skeleton" style="height: 160px; margin-top: 16px"></div>
  {/if}
</div>

<style>
  .page {
    height: 100%;
    overflow-y: auto;
    padding: 24px;
  }

  h2 {
    margin: 0 0 12px;
    font-size: 14px;
    font-weight: 600;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: 64px;
    height: 64px;
    border-radius: var(--r-panel);
    font-size: 22px;
    font-weight: 700;
    color: var(--nova-ink);
    background: var(--nova);
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .sub {
    display: flex;
    align-items: center;
    gap: 16px;
    margin-top: 6px;
    font-size: 12.5px;
    color: var(--fg-3);
    white-space: nowrap;
  }

  .nid {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--fg-2);
    transition: color var(--fast) var(--ease);
  }

  .nid:hover {
    color: var(--fg);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(3, 1fr) 1.3fr;
    margin: 24px 0 32px;
    border-radius: var(--r-panel);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .stats > div {
    position: relative;
    padding: 14px 16px;
  }

  .stats > div + div {
    box-shadow: inset 1px 0 0 var(--line);
  }

  dt {
    font-size: 12px;
    color: var(--fg-3);
  }

  dd {
    margin: 2px 0 0;
    font-size: 22px;
    line-height: 28px;
    font-weight: 600;
  }

  .coins dd {
    color: var(--nova);
  }

  .coins .btn {
    position: absolute;
    right: 16px;
    top: 50%;
    translate: 0 -50%;
  }

  .table {
    overflow: hidden;
  }

  .tr {
    display: grid;
    grid-template-columns: minmax(0, 2fr) 1fr 72px 1fr 1.1fr 80px 1fr;
    align-items: center;
    column-gap: 16px;
    min-height: 52px;
    padding: 0 16px;
    font-size: 13px;
  }

  .tr + .tr {
    box-shadow: inset 0 1px 0 var(--line);
  }

  .th {
    min-height: 36px;
  }

  .who {
    display: grid;
    min-width: 0;
    line-height: 18px;
  }

  .who b {
    font-weight: 600;
  }

  .who span {
    font-size: 12px;
    color: var(--fg-3);
  }

  .r {
    text-align: right;
  }

  .dim {
    color: var(--fg-3);
  }

  .cols {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: 16px;
    margin-top: 32px;
  }

  .block {
    padding: 16px;
  }

  .block header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }

  .sub-h {
    margin-top: 24px;
  }

  .activity {
    display: flex;
    gap: 32px;
  }

  .heat {
    display: flex;
    gap: 3px;
  }

  .week {
    display: grid;
    gap: 3px;
  }

  .cell {
    display: block;
    width: 13px;
    height: 13px;
    border-radius: 1px;
    background: rgb(255 255 255 / 0.05);
  }

  .l1 {
    background: rgb(255 195 0 / 0.22);
  }

  .l2 {
    background: rgb(255 195 0 / 0.45);
  }

  .l3 {
    background: rgb(255 195 0 / 0.7);
  }

  .l4 {
    background: var(--nova);
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 3px;
    margin-top: 8px;
  }

  .legend .cell {
    width: 10px;
    height: 10px;
  }

  .facts {
    display: grid;
    align-content: start;
    gap: 12px;
    margin: 0;
  }

  .facts dd {
    font-size: 14px;
    line-height: 20px;
  }

  .ach {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 16px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .ach li {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 0;
    color: var(--fg-3);
  }

  .ach li.done :global(svg) {
    color: var(--nova);
  }

  .a-txt {
    display: grid;
    min-width: 0;
    line-height: 16px;
  }

  .a-t {
    font-size: 13px;
    font-weight: 500;
  }

  .done .a-t {
    color: var(--fg);
  }

  .a-txt .caption {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .srow {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 52px;
    color: var(--fg-3);
  }

  .srow + .srow {
    box-shadow: inset 0 1px 0 var(--line);
  }

  .srow :global(svg.ok) {
    color: var(--ok);
  }

  .s-txt {
    display: grid;
    flex: 1;
    min-width: 0;
    font-size: 13px;
    color: var(--fg);
    line-height: 18px;
  }

  .out {
    width: 100%;
    margin-top: 16px;
  }

  @media (max-width: 1160px) {
    .email {
      display: none;
    }
  }
</style>
