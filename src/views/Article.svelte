<script lang="ts">
  import { ArrowLeft, Clock, ExternalLink, Eye } from '@lucide/svelte';
  import { bridge, type Article } from '$lib/bridge';
  import { app } from '$lib/state/app.svelte';
  import { dateLong, num, plural } from '$lib/format';
  import { sanitize } from '$lib/sanitize';

  let { slug }: { slug: string } = $props();

  let article = $state<Article | null>(null);
  let failed = $state(false);
  let scroller: HTMLDivElement;
  let progress = $state(0);

  $effect(() => {
    const s = slug;
    article = null;
    failed = false;
    bridge.net.article(s).then((a) => {
      if (s !== slug) return;
      if (a.ok) article = a;
      else failed = true;
    });
  });

  function onscroll() {
    const max = scroller.scrollHeight - scroller.clientHeight;
    progress = max > 0 ? scroller.scrollTop / max : 0;
  }

  function links(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest('a');
    if (!a) return;
    e.preventDefault();
    if (a.href) bridge.app.openExternal(a.href);
  }

  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape') app.article = null;
  }
</script>

<svelte:window onkeydown={onkey} />

<div class="reader" bind:this={scroller} {onscroll}>
  <div class="bar" style:transform="scaleX({progress})"></div>

  <div class="top">
    <button class="btn btn-secondary btn-sm" onclick={() => (app.article = null)}><ArrowLeft size={14} /> Назад</button>
    {#if article?.url}
      <button class="btn btn-quiet btn-sm" onclick={() => bridge.app.openExternal(article!.url)}>
        Открыть на сайте <ExternalLink size={13} />
      </button>
    {/if}
  </div>

  {#if article}
    <article>
      <div class="cover"><img src={article.img} alt="" /></div>
      <div class="head">
        <span class="tag tag-nova">{article.category}</span>
        <h1 class="title">{article.title}</h1>
        <p class="lead">{article.description}</p>
        <div class="meta">
          <span>{dateLong(article.date)}</span>
          <span><Clock size={13} /> {article.readMinutes} {plural(article.readMinutes, 'минута', 'минуты', 'минут')}</span>
          {#if article.views}<span><Eye size={13} /> {num(article.views)}</span>{/if}
        </div>
      </div>
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="content" onclick={links}>{@html sanitize(article.content)}</div>
    </article>
  {:else if failed}
    <div class="state">Не удалось загрузить статью</div>
  {:else}
    <div class="loading">
      <div class="skeleton" style="height: 300px; border-radius: 22px"></div>
      <div class="skeleton" style="height: 40px; width: 70%; border-radius: 10px"></div>
      <div class="skeleton" style="height: 16px; width: 90%; border-radius: 6px"></div>
      <div class="skeleton" style="height: 16px; width: 80%; border-radius: 6px"></div>
    </div>
  {/if}
</div>

<style>
  .reader {
    position: absolute;
    inset: 0;
    z-index: 5;
    overflow-y: auto;
    background: var(--bg);
    animation: open 380ms var(--ease) both;
  }

  @keyframes open {
    from {
      opacity: 0;
      transform: translateY(24px);
    }
  }

  .bar {
    position: sticky;
    top: 0;
    z-index: 2;
    height: 2px;
    background: var(--nova);
    transform-origin: left;
  }

  .top {
    position: sticky;
    top: 2px;
    z-index: 2;
    display: flex;
    justify-content: space-between;
    padding: 10px 24px;
    background: linear-gradient(var(--bg) 60%, transparent);
  }

  article,
  .loading {
    max-width: 760px;
    margin: 0 auto;
    padding: 0 24px 60px;
  }

  .loading {
    display: grid;
    gap: 16px;
  }

  .cover {
    overflow: hidden;
    border-radius: var(--r-panel);
    aspect-ratio: 21 / 9;
    background: var(--panel);
  }

  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: settle 1.2s var(--ease) both;
  }

  @keyframes settle {
    from {
      transform: scale(1.08);
    }
  }

  .head {
    padding: 26px 0 8px;
  }

  h1 {
    margin: 14px 0 12px;
    font-size: 36px;
    text-wrap: balance;
  }

  .lead {
    margin: 0;
    font-size: 16px;
    color: var(--fg-2);
    text-wrap: pretty;
  }

  .meta {
    display: flex;
    gap: 18px;
    margin-top: 16px;
    padding-bottom: 22px;
    border-bottom: 1px solid var(--line);
    font-size: 12.5px;
    color: var(--fg-3);
  }

  .meta span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .content {
    font-size: 15px;
    line-height: 1.7;
    color: var(--fg-2);
    user-select: text;
  }

  .content :global(h3) {
    margin: 28px 0 8px;
    font-size: 18px;
    color: var(--fg);
  }

  .content :global(b),
  .content :global(strong) {
    color: var(--fg);
  }

  .content :global(ul) {
    padding-left: 0;
    list-style: none;
  }

  .content :global(li) {
    position: relative;
    padding-left: 22px;
    margin: 6px 0;
  }

  .content :global(li)::before {
    content: '';
    position: absolute;
    left: 4px;
    top: 0.72em;
    width: 8px;
    height: 2px;
    background: var(--nova);
    transform: skewX(calc(var(--cut) * -1));
  }

  .content :global(a) {
    color: var(--nova);
  }

  .state {
    padding: 80px;
    text-align: center;
    color: var(--fg-3);
  }
</style>
