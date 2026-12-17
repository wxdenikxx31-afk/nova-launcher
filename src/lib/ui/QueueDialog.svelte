<script lang="ts">
  import { ArrowRight, Hourglass, Users, X, Zap } from '@lucide/svelte';
  import type { Server } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { num, waitTime } from '$lib/format';
  import Modal from './Modal.svelte';

  let { server }: { server: Server } = $props();

  const alt = $derived(
    app.servers
      .filter((s) => s.id !== server.id && s.isOnline && !s.queue)
      .sort((a, b) => Number(!!b.recommended) - Number(!!a.recommended) || a.online / a.maxPlayers - b.online / b.maxPlayers)[0],
  );

  const close = () => (app.queueFor = null);
</script>

<Modal onclose={close} width={520} label="Сервер переполнен">
  <div class="wrap">
    <button class="x icon-btn" aria-label="Закрыть" onclick={close}><X size={18} /></button>

    <div class="head">
      <span class="badge"><Hourglass size={22} /></span>
      <div>
        <h2>{server.name} переполнен</h2>
        <p>
          Сейчас в очереди <b class="tnum">{num(server.queue)}</b> игроков, ожидание
          <b>{waitTime(server.queue)}</b>. Пока ждёте, лаунчер можно свернуть — мы позовём, когда подойдёт очередь.
        </p>
      </div>
    </div>

    <div class="options">
      <button class="opt" onclick={() => app.play(true)}>
        <span class="opt-ico"><Users size={18} /></span>
        <span class="opt-txt">
          <span class="opt-t">Встать в очередь</span>
          <span class="opt-d tnum">Вы будете {num(server.queue + 1)}-м · {waitTime(server.queue)}</span>
        </span>
        <ArrowRight size={16} />
      </button>

      {#if alt}
        <button class="opt alt" data-autofocus onclick={() => app.switchAndPlay(alt.id)}>
          <span class="opt-ico"><Zap size={18} /></span>
          <span class="opt-txt">
            <span class="opt-t">Играть на {alt.name} сейчас</span>
            <span class="opt-d">
              Без очереди{alt.multiplier > 1 ? ` · x${alt.multiplier} опыт` : ''} · {Math.round((alt.online / alt.maxPlayers) * 100)}% заполнен
            </span>
          </span>
          <span class="rec">Советуем</span>
        </button>
      {/if}
    </div>
  </div>
</Modal>

<style>
  .wrap {
    position: relative;
    padding: 28px;
  }

  .x {
    position: absolute;
    top: 14px;
    right: 14px;
  }

  .head {
    display: flex;
    gap: 18px;
    padding-right: 30px;
  }

  .badge {
    flex: none;
    display: grid;
    place-items: center;
    width: 52px;
    height: 52px;
    border-radius: var(--r-panel);
    color: var(--warn);
    background: rgb(255 179 64 / 0.12);
    box-shadow: inset 0 0 0 1px rgb(255 179 64 / 0.2);
  }

  h2 {
    margin: 2px 0 8px;
    font-size: 21px;
    font-weight: 750;
  }

  p {
    margin: 0;
    font-size: 13.5px;
    color: var(--fg-3);
    text-wrap: pretty;
  }

  p b {
    color: var(--fg);
  }

  .options {
    display: grid;
    gap: 10px;
    margin-top: 24px;
  }

  .opt {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
    border-radius: var(--r-panel);
    text-align: left;
    color: var(--fg-2);
    background: rgb(var(--hl-rgb) / 0.04);
    box-shadow: inset 0 0 0 1px var(--line);
    transition:
      background-color 160ms ease,
      box-shadow 160ms ease,
      transform 160ms var(--ease);
  }

  .opt:hover {
    background: rgb(var(--hl-rgb) / 0.07);
  }

  .opt:active {
    transform: scale(0.985);
  }

  .opt.alt {
    background: rgb(var(--nova-rgb) / 0.1);
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.35);
  }

  .opt.alt:hover {
    background: rgb(var(--nova-rgb) / 0.18);
  }

  .opt-ico {
    display: grid;
    place-items: center;
    flex: none;
    width: 38px;
    height: 38px;
    border-radius: var(--r-panel);
    background: rgb(var(--hl-rgb) / 0.06);
  }

  .alt .opt-ico {
    color: var(--nova-ink);
    background: var(--nova);
  }

  .opt-txt {
    display: grid;
    flex: 1;
    gap: 2px;
  }

  .opt-t {
    font-size: 14.5px;
    font-weight: 650;
    color: var(--fg);
  }

  .opt-d {
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .rec {
    font-size: 12px;
    font-weight: 600;
    color: var(--nova);
  }
</style>
