<script lang="ts">
  import { UserRound } from '@lucide/svelte';
</script>

<div class="page">
  <header>
    <h1 class="title">Профиль</h1>
  </header>

  <section class="stub">
    <span class="tile"><UserRound size={34} strokeWidth={1.4} /></span>
    <h2>Профиль NOVA ID скоро появится</h2>
    <p>
      Вход в NOVA ID и личный профиль мы подключим, когда у проекта появится официальный API. Играть можно уже сейчас —
      вход в аккаунт лаунчеру не нужен. Следите за вкладкой «Обновления».
    </p>
    <span class="soon">Скоро</span>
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
    background: rgb(236 236 236 / 0.02);
  }

  .tile {
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    border-radius: 4px;
    color: var(--nova);
    background: rgb(255 195 0 / 0.1);
    box-shadow: inset 0 0 0 1px rgb(255 195 0 / 0.35);
  }

  h2 {
    margin: 6px 0 0;
    font-size: 22px;
    font-weight: 650;
  }

  p {
    margin: 0;
    max-width: 520px;
    line-height: 1.55;
    color: var(--fg-2);
  }

  .soon {
    margin-top: 6px;
    padding: 4px 12px;
    border-radius: 2px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--nova);
    box-shadow: inset 0 0 0 1px rgb(255 195 0 / 0.4);
  }
</style>
