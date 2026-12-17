<script lang="ts">
  import { onMount } from 'svelte';
  import { ALL, MATERIALS, VIEWBOX, materialUrl, type MaterialId } from '$lib/brand/glyphs';

  let { reduced = false }: { reduced?: boolean } = $props();

  const DEPTH = 9;
  const STEP = 0.7;
  const HOLD = 560;
  const uid = $props.id();

  let rig: HTMLDivElement;
  let shine: SVGRectElement;
  let material = $state<(typeof MATERIALS)[number] | null>(null);
  let tilt = $state({ x: 0, y: 0 });
  let hovering = false;
  let running = false;
  let deck: (typeof MATERIALS)[number][] = [];

  const edge = $derived(material?.edge ?? '#6b4c00');

  onMount(() => {
    for (const m of MATERIALS) new Image().src = materialUrl(m.id);
  });

  function next() {
    if (!deck.length) deck = [...MATERIALS].sort(() => Math.random() - 0.5);
    return deck.pop()!;
  }

  async function turn(to: (typeof MATERIALS)[number] | null) {
    const out = rig.animate([{ transform: 'rotateY(0deg)' }, { transform: 'rotateY(-90deg)' }], {
      duration: 190,
      easing: 'cubic-bezier(0.55, 0, 1, 0.45)',
      fill: 'forwards',
    });
    await out.finished;
    material = to;
    const back = rig.animate([{ transform: 'rotateY(90deg)' }, { transform: 'rotateY(0deg)' }], {
      duration: 460,
      easing: 'cubic-bezier(0.2, 1.35, 0.4, 1)',
    });
    out.cancel();
    shine?.animate([{ transform: 'translateX(-90px)' }, { transform: 'translateX(330px)' }], {
      duration: 620,
      delay: 120,
      easing: 'cubic-bezier(0.3, 0, 0.2, 1)',
    });
    await back.finished;
  }

  async function loop() {
    if (running) return;
    running = true;
    while (hovering) {
      await turn(next());
      const until = performance.now() + HOLD;
      while (hovering && performance.now() < until) await new Promise((r) => setTimeout(r, 40));
    }
    if (material) await turn(null);
    running = false;
  }

  function enter() {
    if (reduced) return;
    hovering = true;
    loop();
  }

  function leave() {
    hovering = false;
    tilt = { x: 0, y: 0 };
  }

  function move(e: PointerEvent) {
    if (reduced) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    tilt = { x: ((e.clientY - r.top) / r.height - 0.5) * -18, y: ((e.clientX - r.left) / r.width - 0.5) * 26 };
  }
</script>

<div class="spin" role="presentation" onpointerenter={enter} onpointerleave={leave} onpointermove={move}>
  <div class="tilt" style:transform="rotateX({tilt.x}deg) rotateY({tilt.y}deg)">
    <div class="rig" bind:this={rig}>
      {#each Array(DEPTH) as _, i (i)}
        <svg
          class="layer"
          viewBox={VIEWBOX}
          aria-hidden="true"
          style:transform="translateZ({-(i + 1) * STEP}px)"
          style:fill="color-mix(in srgb, {edge} {100 - i * 7}%, black)"
        >
          {#each ALL as d (d)}<path {d} fill-rule="evenodd" />{/each}
        </svg>
      {/each}

      <svg class="face" viewBox={VIEWBOX} role="img" aria-label="NOVA">
        <defs>
          <linearGradient id="{uid}-fold" x1="28" y1="8" x2="50" y2="60" gradientUnits="userSpaceOnUse">
            <stop offset="0" stop-color="var(--logo-fold-a, #a77a00)" />
            <stop offset="0.55" stop-color="var(--logo-fold-b, #e0aa00)" />
            <stop offset="1" stop-color="var(--logo-fill, #ffc300)" />
          </linearGradient>
          <linearGradient id="{uid}-rise" x1="62" y1="2" x2="48" y2="52" gradientUnits="userSpaceOnUse">
            <stop offset="0.25" stop-color="var(--logo-fill, #ffc300)" />
            <stop offset="1" stop-color="var(--logo-rise, #c99300)" />
          </linearGradient>
          <linearGradient id="{uid}-shine" x1="0" x2="1" y1="0" y2="0">
            <stop offset="0" stop-color="#fff" stop-opacity="0" />
            <stop offset="0.5" stop-color="#fff" stop-opacity="0.55" />
            <stop offset="1" stop-color="#fff" stop-opacity="0" />
          </linearGradient>
          <clipPath id="{uid}-clip">
            {#each ALL as d (d)}<path {d} fill-rule="evenodd" clip-rule="evenodd" />{/each}
          </clipPath>
          {#if material}
            <pattern id="{uid}-mat" patternUnits="userSpaceOnUse" width="240" height="63">
              <image href={materialUrl(material.id as MaterialId)} width="240" height="63" preserveAspectRatio="xMidYMid slice" />
            </pattern>
          {/if}
        </defs>

        {#if material}
          <g fill="url(#{uid}-mat)">
            {#each ALL as d (d)}<path {d} fill-rule="evenodd" />{/each}
          </g>
          <g fill="none" stroke="#000" stroke-opacity="0.35" stroke-width="0.8">
            {#each ALL as d (d)}<path {d} />{/each}
          </g>
        {:else}
          <g fill="var(--logo-fill, #ffc300)">
            <path d={ALL[0]} />
            <path d={ALL[1]} fill="url(#{uid}-fold)" />
            <path d={ALL[2]} fill="url(#{uid}-rise)" />
            {#each ALL.slice(3) as d (d)}<path {d} fill-rule="evenodd" />{/each}
          </g>
        {/if}

        <g clip-path="url(#{uid}-clip)">
          <rect bind:this={shine} x="0" y="-20" width="70" height="103" fill="url(#{uid}-shine)" transform="translate(-90 0) skewX(-12)" />
        </g>
      </svg>
    </div>
  </div>
  {#if material}<span class="name">{material.name}</span>{/if}
</div>

<style>
  .spin {
    position: relative;
    perspective: 240px;
  }

  .tilt,
  .rig {
    position: relative;
    transform-style: preserve-3d;
  }

  .tilt {
    transition: transform 260ms var(--ease);
  }

  .face,
  .layer {
    display: block;
    width: 100%;
    height: auto;
    overflow: visible;
    backface-visibility: hidden;
  }

  .layer {
    position: absolute;
    inset: 0;
  }

  .face {
    position: relative;
    transform: translateZ(0.01px);
  }

  .name {
    position: absolute;
    left: 0;
    top: calc(100% + 4px);
    font-size: 10.5px;
    line-height: 12px;
    white-space: nowrap;
    color: var(--fg-3);
    pointer-events: none;
    animation: name-in 260ms var(--ease) both;
  }

  @keyframes name-in {
    from {
      opacity: 0;
      transform: translateY(-3px);
    }
  }
</style>
