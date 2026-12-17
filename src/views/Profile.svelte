<script lang="ts">
  import { KeyRound, LockKeyhole, ShieldCheck, UserRound } from '@lucide/svelte';
</script>

<div class="page">
  <header>
    <h1 class="title">Профиль</h1>
  </header>

  <section class="stub">
    <span class="tile"><UserRound size={34} strokeWidth={1.4} /></span>
    <h2>Вход в NOVA ID пока недоступен</h2>
    <p>
      У NOVA RP нет открытого API для сторонних лаунчеров, а входить через чужой сайт в обход мы не будем: ваш
      аккаунт важнее. Если руководство проекта одобрит лаунчер и даст доступ к API, здесь появятся вход, профиль,
      персонажи и статистика.
    </p>
    <p class="play">Играть можно уже сейчас — вход в аккаунт лаунчеру не нужен.</p>

    <ul class="facts">
      <li><LockKeyhole size={15} strokeWidth={1.7} /> Лаунчер не спрашивает и не хранит ваш пароль</li>
      <li><ShieldCheck size={15} strokeWidth={1.7} /> Никаких входов через сторонние сайты</li>
      <li><KeyRound size={15} strokeWidth={1.7} /> Появится только с официальным API</li>
    </ul>
  </section>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 24px;
    padding: 32px 40px;
    height: 100%;
    box-sizing: border-box;
  }

  .stub {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    text-align: center;
    padding: 40px;
    border-radius: 4px;
    box-shadow: inset 0 0 0 1px var(--line-2);
    background: rgb(var(--fg-rgb) / 0.02);
  }

  .tile {
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    border-radius: 4px;
    color: var(--nova);
    background: rgb(var(--nova-rgb) / 0.1);
    box-shadow: inset 0 0 0 1px rgb(var(--nova-rgb) / 0.35);
  }

  h2 {
    margin: 6px 0 0;
    font-size: 22px;
    font-weight: 650;
  }

  p {
    max-width: 560px;
    margin: 0;
    font-size: 14px;
    line-height: 1.55;
    color: var(--fg-2);
    text-wrap: pretty;
  }

  .play {
    color: var(--fg);
    font-weight: 500;
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px 20px;
    margin: 10px 0 0;
    padding: 0;
    list-style: none;
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .facts li {
    display: inline-flex;
    align-items: center;
    gap: 7px;
  }

  .facts :global(svg) {
    color: var(--nova);
  }
</style>
