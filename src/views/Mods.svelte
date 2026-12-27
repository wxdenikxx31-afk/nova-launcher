<script lang="ts">
  import { ArrowUpRight, BookOpen, Clapperboard, Coins, Music, NotebookPen, Timer } from '@lucide/svelte';
  import { bridge } from '$lib/bridge';
  import HelpMark from '$lib/ui/HelpMark.svelte';

  const SITE = 'nh.wxdenixx.xyz';
  const DOWNLOAD = `https://${SITE}/download`;

  const features = [
    { icon: BookOpen, title: 'Правила и законы', text: 'Правила сервера и кодексы с поиском по статьям.' },
    { icon: Coins, title: 'Цены скупщиков', text: 'Кому выгоднее сдать улов, шкуры и урожай. Обновляются каждый час.' },
    { icon: Timer, title: 'Таймеры', text: 'Напомнят про аренду и работу, даже если игра свёрнута.' },
    { icon: NotebookPen, title: 'Заметки', text: 'Списки дел, которые можно закрепить поверх игры.' },
    { icon: Clapperboard, title: 'Запись и откаты', text: 'Alt+R сохраняет последние минуты игры.' },
    { icon: Music, title: 'Музыка', text: 'Пульт для Spotify, Яндекс Музыки, YouTube Music и VK.' },
  ];
</script>

<div class="page">
  <h1 class="title">Модификации</h1>

  <section class="hero">
    <div class="about">
      <div class="name">
        <HelpMark size={34} />
        <h2>Nova Help</h2>
      </div>
      <p class="lead">
        Помощник по NOVA RP поверх игры: правила, цены скупщиков, таймеры и заметки. Открывается одной клавишей.
      </p>
      <p class="terms">Бесплатно, для Windows 10 и 11. Вход открыт подписчикам канала @wxdenixx.</p>
      <button class="btn btn-primary btn-lg" onclick={() => bridge.app.openExternal(DOWNLOAD)}>
        Скачать на официальном сайте <ArrowUpRight size={17} strokeWidth={2} />
      </button>
      <p class="site">Откроется <span>{SITE}</span> в браузере</p>
    </div>
    <div class="shot">
      <img src="media/nova-help-hub.webp" alt="Окно Nova Help с ценами скупщиков" width="1280" height="777" draggable="false" />
    </div>
  </section>

  <ul class="features">
    {#each features as f (f.title)}
      <li>
        <f.icon size={18} strokeWidth={1.6} />
        <div>
          <h3>{f.title}</h3>
          <p>{f.text}</p>
        </div>
      </li>
    {/each}
  </ul>

  <p class="note">
    Nova Help — отдельная программа, лаунчер её не скачивает и не устанавливает. Берите установщик только с {SITE}.
    Неофициальный проект, не связан с администрацией NOVA RP.
  </p>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 20px;
    height: 100%;
    padding: 22px 40px 18px;
    overflow-y: auto;
  }

  .hero {
    display: grid;
    flex: none;
    grid-template-columns: minmax(300px, 5fr) 6fr;
    min-height: 282px;
    overflow: hidden;
    border-radius: var(--r-panel);
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .about {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    padding: 20px 8px 20px 26px;
  }

  .name {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h2 {
    margin: 0;
    font-size: 28px;
    line-height: 34px;
    font-weight: 700;
    letter-spacing: -0.015em;
  }

  .lead {
    margin: 12px 0 0;
    max-width: 46ch;
    font-size: 15px;
    line-height: 23px;
    text-wrap: pretty;
  }

  .terms {
    margin: 6px 0 16px;
    max-width: 44ch;
    color: var(--fg-2);
  }

  .site {
    margin: 8px 0 0;
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .site span {
    color: var(--fg-2);
    user-select: text;
  }

  .shot {
    position: relative;
    overflow: hidden;
  }

  .shot img {
    position: absolute;
    top: 24px;
    left: 20px;
    width: 780px;
    max-width: none;
    height: auto;
    border-radius: 10px;
    box-shadow: 0 18px 40px rgb(0 0 0 / 0.45);
    user-select: none;
  }

  .features {
    display: grid;
    flex: none;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px 28px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .features li {
    display: flex;
    gap: 12px;
  }

  .features :global(svg) {
    flex: none;
    margin-top: 1px;
    color: var(--nova);
  }

  h3 {
    margin: 0;
    font-size: 14px;
    line-height: 20px;
    font-weight: 600;
  }

  .features p {
    margin: 2px 0 0;
    font-size: 13px;
    line-height: 19px;
    color: var(--fg-2);
    text-wrap: pretty;
  }

  .note {
    margin: auto 0 0;
    padding-top: 4px;
    max-width: 100ch;
    font-size: 12px;
    line-height: 18px;
    color: var(--fg-3);
  }
</style>
