<script lang="ts">
  import { app } from '$lib/state/app.svelte';
  import { ago, dateLong } from '$lib/format';
  import Segmented from '$lib/ui/Segmented.svelte';

  let filter = $state('Все');

  const categories = $derived(['Все', ...new Set(app.news.map((n) => n.category))]);
  const list = $derived(filter === 'Все' ? app.news : app.news.filter((n) => n.category === filter));
</script>

<div class="page">
  <header>
    <div>
      <h1 class="title">Новости</h1>
      <p>Всё, что происходит в NOVA — обновления, ивенты и жизнь сообщества</p>
    </div>
    <Segmented options={categories} bind:value={filter} />
  </header>

  <div class="grid">
    {#each list as n, i (n.slug)}
      <button class="panel item" class:wide={i === 0} onclick={() => app.openArticle(n.slug)} style="--i: {i}">
        <span class="media"><img src={n.img} alt="" loading="lazy" /></span>
        <span class="body">
          <span class="meta">
            <span class="tag" class:chip-nova={i === 0}>{n.category}</span>
            <span title={dateLong(n.date)}>{ago(n.date)}</span>
          </span>
          <span class="title">{n.title}</span>
          <span class="desc">{n.description}</span>
        </span>
      </button>
    {:else}
      {#each [0, 1, 2, 3, 4] as i (i)}<div class="skeleton sk" class:wide={i === 0}></div>{/each}
    {/each}
  </div>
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
    margin-bottom: 20px;
  }

  h1 {
    margin: 0;
    font-size: 32px;
  }

  header p {
    margin: 8px 0 0;
    color: var(--fg-3);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    grid-auto-rows: 214px;
    gap: 14px;
  }

  .item {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    text-align: left;
    animation: in 460ms var(--ease) both;
    animation-delay: calc(var(--i) * 40ms);
    transition:
      background-color 160ms ease,
      transform 160ms var(--ease);
  }

  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }

  .item:hover {
    background: var(--raised);
  }

  .item:active {
    transform: scale(0.985);
  }

  .wide {
    grid-column: span 2;
    grid-row: span 2;
  }

  .media {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
    background: var(--raised-2);
  }

  .item.wide {
    position: relative;
    justify-content: flex-end;
  }

  .item:not(.wide) .desc {
    display: none;
  }

  .wide .media {
    position: absolute;
    inset: 0;
    aspect-ratio: auto;
  }

  .wide .body {
    position: relative;
    padding: 90px 24px 22px;
    background: linear-gradient(180deg, transparent, rgb(9 9 11 / 0.92) 55%);
  }

  .wide .desc {
    max-width: 520px;
    color: var(--fg-2);
  }

  .media img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    transition: transform 700ms var(--ease);
  }

  .item:hover .media img {
    transform: scale(1.05);
  }

  .body {
    display: grid;
    gap: 7px;
    padding: 14px 16px 16px;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--fg-3);
  }

  .title {
    font-size: 15px;
    font-weight: 700;
    line-height: 1.3;
  }

  .wide .title {
    font-size: 22px;
  }

  .desc {
    font-size: 13px;
    color: var(--fg-3);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .sk {
    border-radius: var(--r-panel);
  }
</style>
