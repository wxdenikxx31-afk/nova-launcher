<script lang="ts">
  import { onMount } from 'svelte';
  import { N_STEM, N_FOLD, N_RISE, O, V, A } from '$lib/brand/glyphs';

  interface Props {
    ready?: boolean;
    reduced?: boolean;
    onreveal?: () => void;
    onfinish: () => void;
  }
  let { ready = true, reduced = false, onreveal, onfinish }: Props = $props();

  const MARK = 'M233 206H596C802 206 903 339 854 533C808 715 650 818 430 818H151L235 480L310 423H137L242 343H53Z M542 427C495 340 362 377 367 475C371 540 419 585 477 671C590 596 692 550 701 459C711 366 595 340 542 427Z';
  const GLYPHS = [[N_STEM, N_FOLD, N_RISE], [O], [V], [A]];
  const HOLD = 2200;
  const OUT = 560;

  const MK = 100 / 656;
  const NV = 52 / 63;
  const NOVA_X = 133.2 + 64;

  const stars = Array.from({ length: 46 }, (_, i) => {
    const r = (n: number) => { const x = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453; return x - Math.floor(x); };
    return { x: r(1) * 100, y: r(2) * 100, s: 0.6 + r(3) * 1.2, d: r(4) * 4, o: 0.18 + r(5) * 0.42 };
  });

  let leaving = $state(false);
  let playing = $state(false);
  let done = false;

  function finish() {
    if (done) return;
    done = true;
    leaving = true;
    onreveal?.();
    setTimeout(onfinish, reduced ? 160 : OUT);
  }

  onMount(() => {
    let started = 0;
    requestAnimationFrame(() => requestAnimationFrame(() => {
      started = performance.now();
      playing = true;
    }));
    const t = setInterval(() => {
      if (started && ready && performance.now() - started >= (reduced ? 700 : HOLD)) { clearInterval(t); finish(); }
    }, 60);
    const cap = setTimeout(finish, 9000);
    return () => { clearInterval(t); clearTimeout(cap); };
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="splash" class:playing class:leaving class:reduced role="presentation" onclick={finish}>
  <div class="glow" aria-hidden="true"></div>
  <div class="sky" aria-hidden="true">
    {#each stars as s, i (i)}
      <i style:left={s.x + '%'} style:top={s.y + '%'} style:width={s.s + 'px'} style:height={s.s + 'px'} style:--o={s.o} style:animation-delay={s.d + 's'}></i>
    {/each}
  </div>

  <svg class="duo" viewBox="-8 -14 437 128" role="img" aria-label="wxdenixx × NOVA">
    <defs>
      <linearGradient id="cs-red" x1="0" y1="0" x2="0.35" y2="1">
        <stop offset="0" stop-color="#ff6a4d" />
        <stop offset="0.5" stop-color="#f5301a" />
        <stop offset="1" stop-color="#b0160b" />
      </linearGradient>
      <linearGradient id="cs-gold" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#ffd84a" />
        <stop offset="1" stop-color="#ffb800" />
      </linearGradient>
      <linearGradient id="cs-glint" x1="0" y1="0" x2="1" y2="0">
        <stop offset="0" stop-color="#fff" stop-opacity="0" />
        <stop offset="0.5" stop-color="#fff" stop-opacity="0.75" />
        <stop offset="1" stop-color="#fff" stop-opacity="0" />
      </linearGradient>
      <clipPath id="cs-rise"><rect x={NOVA_X - 6} y="-20" width="220" height="96.5" /></clipPath>
      <clipPath id="cs-shape">
        <path d={MARK} transform="scale({MK}) translate(-22 -184)" />
        {#each GLYPHS.flat() as d, i (i)}<path {d} transform="translate({NOVA_X} 24) scale({NV})" />{/each}
      </clipPath>
    </defs>

    <g class="mark" transform="scale({MK}) translate(-22 -184)">
      <path class="m-shadow" d={MARK} fill="#3d0703" fill-rule="evenodd" transform="translate(18 26)" />
      <path class="m-fill" d={MARK} fill="url(#cs-red)" fill-rule="evenodd" />
      <path class="m-line" d={MARK} fill="none" stroke="#ff7a5c" stroke-width="1.6" vector-effect="non-scaling-stroke" pathLength="1" />
    </g>

    <g class="x" transform="translate({133.2 + 32} 50)" aria-hidden="true">
      <line x1="-7" y1="-7" x2="7" y2="7" pathLength="1" />
      <line x1="7" y1="-7" x2="-7" y2="7" pathLength="1" />
    </g>

    <g clip-path="url(#cs-rise)">
      {#each GLYPHS as parts, i (i)}
        <g class="glyph" style:--i={i}>
          <g transform="translate({NOVA_X} 24) scale({NV})">
            {#each parts as d, k (k)}<path {d} fill={parts.length === 3 && k === 1 ? '#d99a00' : 'url(#cs-gold)'} fill-rule="evenodd" />{/each}
          </g>
        </g>
      {/each}
    </g>

    <g clip-path="url(#cs-shape)" aria-hidden="true">
      <rect class="glint" x="-120" y="-20" width="90" height="140" fill="url(#cs-glint)" transform="skewX(-18)" />
    </g>
  </svg>

  <p class="fine">Неофициальный проект — его делает автор канала <b>@wxdenixx</b> для игроков. Не связан с администрацией NOVA RP.</p>
</div>

<style>
  .splash {
    position: fixed;
    inset: 0;
    z-index: 10000;
    display: grid;
    place-items: center;
    overflow: hidden;
    background: #050506;
    cursor: pointer;
    user-select: none;
    transition: opacity 380ms cubic-bezier(0.4, 0, 0.2, 1) 140ms;
  }

  .splash:not(.playing) :global(*) {
    animation-play-state: paused !important;
  }

  .splash.leaving {
    opacity: 0;
    pointer-events: none;
  }

  .glow {
    position: absolute;
    inset: -20%;
    background:
      radial-gradient(28% 34% at 41% 50%, rgb(245 48 26 / 0.16), transparent 70%),
      radial-gradient(34% 30% at 60% 52%, rgb(255 190 0 / 0.1), transparent 70%);
    opacity: 0;
    animation: fade 1.4s 0.2s ease-out forwards;
  }

  .sky {
    position: absolute;
    inset: 0;
  }

  .sky i {
    position: absolute;
    border-radius: 50%;
    background: #fff;
    opacity: 0;
    animation: twinkle 4.6s ease-in-out infinite;
  }

  .duo {
    position: relative;
    width: clamp(300px, 36vw, 540px);
    height: auto;
    overflow: visible;
    margin-bottom: 4vh;
    transition:
      transform 420ms cubic-bezier(0.55, 0, 0.45, 1),
      opacity 340ms ease,
      filter 420ms ease;
  }

  .leaving .duo {
    transform: scale(1.07);
    opacity: 0;
    filter: blur(6px);
  }

  .m-line {
    stroke-dasharray: 1;
    stroke-dashoffset: 1;
    animation:
      draw 720ms 100ms cubic-bezier(0.65, 0, 0.35, 1) forwards,
      fade-out 300ms 900ms ease forwards;
  }

  .m-fill,
  .m-shadow {
    opacity: 0;
    transform-box: fill-box;
    transform-origin: 50% 55%;
    animation: fill-in 520ms 480ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }

  .m-shadow {
    animation-name: fade;
  }

  .x line {
    stroke: #c8c8cf;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-dasharray: 1;
    stroke-dashoffset: 1;
    animation: draw 360ms cubic-bezier(0.65, 0, 0.35, 1) forwards;
  }

  .x line:first-child {
    animation-delay: 760ms;
  }

  .x line:last-child {
    animation-delay: 860ms;
  }

  .glyph {
    opacity: 0;
    transform: translateY(34px);
    filter: blur(5px);
    animation: rise 640ms calc(360ms + var(--i) * 70ms) cubic-bezier(0.22, 1, 0.36, 1) forwards;
  }

  .glint {
    animation: glint 900ms 1.2s cubic-bezier(0.45, 0, 0.55, 1) forwards;
  }

  .fine {
    position: absolute;
    left: 0;
    right: 0;
    bottom: clamp(16px, 3.4vh, 30px);
    margin: 0;
    padding: 0 24px;
    text-align: center;
    font: 500 12px/1.4 var(--font, system-ui);
    color: #7c7c86;
    opacity: 0;
    animation: fade 600ms 1.25s ease forwards;
    transition: opacity 200ms ease;
  }

  .leaving .fine {
    opacity: 0 !important;
  }

  .fine b {
    color: #c4c4cc;
    font-weight: 600;
  }

  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }

  @keyframes fill-in {
    from {
      opacity: 0;
      transform: scale(0.94);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }

  @keyframes rise {
    to {
      opacity: 1;
      transform: none;
      filter: blur(0);
    }
  }

  @keyframes glint {
    from {
      transform: skewX(-18deg) translateX(0);
    }
    to {
      transform: skewX(-18deg) translateX(560px);
    }
  }

  @keyframes twinkle {
    0%,
    100% {
      opacity: calc(var(--o) * 0.3);
    }
    50% {
      opacity: var(--o);
    }
  }

  @keyframes fade {
    to {
      opacity: 1;
    }
  }

  @keyframes fade-out {
    to {
      opacity: 0;
    }
  }

  .reduced .m-line,
  .reduced .glint {
    display: none;
  }

  .reduced .m-fill,
  .reduced .m-shadow,
  .reduced .glyph,
  .reduced .glow,
  .reduced .fine {
    animation: fade 300ms ease forwards;
    transform: none;
    filter: none;
  }

  .reduced .x line {
    animation-duration: 1ms;
    animation-delay: 0s;
  }

  .reduced.leaving .duo {
    transform: none;
    filter: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .m-line,
    .glint {
      display: none;
    }

    .m-fill,
    .m-shadow,
    .glyph,
    .glow,
    .fine {
      animation: fade 300ms ease forwards !important;
      transform: none;
      filter: none;
    }

    .sky i {
      animation: none;
      opacity: calc(var(--o) * 0.6);
    }
  }
</style>
