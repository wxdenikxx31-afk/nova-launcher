<script lang="ts">
  import { onMount } from 'svelte';
  import { A, N, N_FOLD, N_RISE, N_STEM, O, V, VIEWBOX } from '$lib/brand/glyphs';

  interface Props {
    ready: boolean;
    reduced: boolean;
    target: () => Element | null;
    onreveal?: () => void;
    onfinish: () => void;
  }

  let { ready, reduced, target, onreveal, onfinish }: Props = $props();

  const T = {
    grid: 0,
    stem: 260,
    rise: 380,
    fold: 500,
    hit: 760,
    pull: 700,
    letters: 1180,
    letterStep: 95,
    shine: 1720,
    settle: 2250,
  };

  const SLANT = 12;
  const DEPTH = 14;
  const ZOOM = 3;

  const L = 140;
  const trails = {
    stem: `M13.6 1.7H28.9L${28.9 + 0.224 * L} ${1.7 - 0.975 * L}H${13.6 + 0.224 * L}Z`,
    rise: `M47.5 30H61.5L${61.5 - 0.218 * L} ${30 + 0.976 * L}H${47.5 - 0.218 * L}Z`,
    fold: `M29 12H36L${36 - 0.36 * L} ${12 - 0.93 * L}H${29 - 0.36 * L}Z`,
  };
  const letters = [
    { d: O, clip: [66, 72], cls: 'lo' },
    { d: V, clip: [134, 70], cls: 'lv' },
    { d: A, clip: [172, 72], cls: 'la' },
  ];
  const nOutline = `M${13.4} 1.7H66.6L56 60.9H0Z`;

  let root: HTMLDivElement;
  let stage: HTMLDivElement;
  let rig: HTMLDivElement;
  const hold = new URLSearchParams(location.search).has('intro');
  let introDone = $state(false);
  let leaving = false;
  let slow = $state(false);
  const running: Animation[] = [];

  function run(el: Element | null, frames: Keyframe[], o: KeyframeAnimationOptions) {
    if (!el) return;
    const a = el.animate(frames, { fill: 'both', ...o });
    running.push(a);
    return a;
  }

  onMount(() => {
    if (reduced) {
      run(stage, [{ opacity: 0 }, { opacity: 1 }], { duration: 200 });
      const t = setTimeout(() => (introDone = true), 500);
      return () => clearTimeout(t);
    }

    const q = (s: string) => root.querySelector(s);
    const qa = (s: string) => [...root.querySelectorAll(s)];
    const W = stage.offsetWidth;
    const tx = (0.5 - 33.3 / 240) * W * ZOOM;
    const expo = 'cubic-bezier(0.16, 1, 0.3, 1)';
    const strike = 'cubic-bezier(0.7, 0, 0.9, 0.55)';

    run(q('.hline'), [{ transform: 'scaleX(0)' }, { transform: 'scaleX(1)' }], { delay: T.grid, duration: 620, easing: expo });
    run(q('.vline'), [{ transform: `rotate(${SLANT}deg) scaleY(0)` }, { transform: `rotate(${SLANT}deg) scaleY(1)` }], {
      delay: T.grid + 90,
      duration: 620,
      easing: expo,
    });
    qa('.mark').forEach((m, i) =>
      run(m, [{ opacity: 0, transform: 'scale(1.6)' }, { opacity: 1, transform: 'scale(1)' }], {
        delay: 140 + i * 40,
        duration: 420,
        easing: expo,
      }),
    );

    const near = `translateX(${tx}px) scale(${ZOOM}) rotateY(-34deg) rotateX(9deg)`;
    run(rig, [{ transform: near }, { transform: near }], { duration: T.pull });

    const fly = (sel: string, at: number, dx: number, dy: number) => {
      run(q(sel), [{ transform: `translate(${dx}px, ${dy}px)`, opacity: 1 }, { transform: 'translate(0, 0)', opacity: 1 }], {
        delay: at,
        duration: 240,
        easing: strike,
        fill: 'forwards',
      });
      run(q(`${sel} .trail`), [{ transform: 'scale(1)', opacity: 0.9 }, { transform: 'scale(1, 0)', opacity: 0 }], {
        delay: at + 240,
        duration: 220,
        easing: expo,
      });
    };
    fly('.g-stem', T.stem, 0.224 * 160, -0.975 * 160);
    fly('.g-rise', T.rise, -0.218 * 160, 0.976 * 160);
    fly('.g-fold', T.fold, -0.36 * 150, -0.93 * 150);

    run(q('.flash'), [{ opacity: 0.95 }, { opacity: 0 }], { delay: T.hit - 20, duration: 320, easing: 'ease-out', fill: 'forwards' });
    qa('.wave').forEach((w, i) =>
      run(w, [{ opacity: 0.8, transform: 'scale(1)' }, { opacity: 0, transform: `scale(${1.35 + i * 0.35})` }], {
        delay: T.hit,
        duration: 560 + i * 160,
        easing: expo,
        fill: 'forwards',
      }),
    );
    run(
      q('.shake'),
      [
        { transform: 'translate(0, 0)' },
        { transform: 'translate(-7px, 4px)' },
        { transform: 'translate(5px, -3px)' },
        { transform: 'translate(-3px, 2px)' },
        { transform: 'translate(2px, -1px)' },
        { transform: 'translate(0, 0)' },
      ],
      { delay: T.hit, duration: 300, easing: 'linear' },
    );
    qa('.layer').forEach((l) => run(l, [{ opacity: 0 }, { opacity: 1 }], { delay: T.hit - 30, duration: 90 }));
    for (const line of ['.hline', '.vline'])
      run(q(line), [{ opacity: 0.35 }, { opacity: 1 }, { opacity: 0.35 }], { delay: T.hit, duration: 420, fill: 'forwards' });

    run(rig, [{ transform: near }, { transform: 'translateX(0) scale(1) rotateY(0deg) rotateX(0deg)' }], {
      delay: T.hit + 40,
      duration: 1000,
      easing: 'cubic-bezier(0.25, 0, 0, 1)',
    });
    run(q('.shine-n'), [{ transform: 'translateX(-60px) skewX(-12deg)' }, { transform: 'translateX(120px) skewX(-12deg)' }], {
      delay: T.hit + 260,
      duration: 700,
      easing: 'cubic-bezier(0.3, 0, 0.2, 1)',
    });

    letters.forEach((l, i) => {
      const at = T.letters + i * T.letterStep;
      run(q(`.clip-${l.cls}`), [{ transform: 'skewX(-12deg) scaleX(0)' }, { transform: 'skewX(-12deg) scaleX(1)' }], {
        delay: at,
        duration: 520,
        easing: expo,
      });
      run(q(`.${l.cls}`), [{ transform: 'translateX(-14px)' }, { transform: 'translateX(0)' }], { delay: at, duration: 620, easing: expo });
      run(
        q(`.edge-${l.cls}`),
        [
          { transform: 'translateX(0) skewX(-12deg)', opacity: 1 },
          { transform: `translateX(${l.clip[1]}px) skewX(-12deg)`, opacity: 1, offset: 0.7 },
          { transform: `translateX(${l.clip[1]}px) skewX(-12deg)`, opacity: 0 },
        ],
        { delay: at, duration: 560, easing: expo, fill: 'forwards' },
      );
    });

    run(q('.shine-all'), [{ transform: 'translateX(-80px) skewX(-12deg)' }, { transform: 'translateX(320px) skewX(-12deg)' }], {
      delay: T.shine,
      duration: 820,
      easing: 'cubic-bezier(0.45, 0, 0.2, 1)',
    });
    run(q('.coords'), [{ opacity: 0, transform: 'translateY(4px)' }, { opacity: 1, transform: 'translateY(0)' }], {
      delay: T.letters + 260,
      duration: 500,
      easing: expo,
    });

    const t1 = setTimeout(() => (introDone = true), T.settle);
    const t2 = setTimeout(() => (slow = true), T.settle + 700);
    return () => {
      clearTimeout(t1);
      clearTimeout(t2);
    };
  });

  $effect(() => {
    if (ready && introDone && !leaving && !hold) leave();
  });

  function skip() {
    if (hold && introDone && ready && !leaving) return leave();
    if (leaving || introDone) return;
    for (const a of running) a.finish();
    introDone = true;
  }

  async function leave() {
    leaving = true;
    onreveal?.();
    const to = target()?.getBoundingClientRect();
    const from = stage.getBoundingClientRect();

    if (reduced || !to?.width) {
      await root.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 220, fill: 'forwards' }).finished;
      onfinish();
      return;
    }

    const ease = 'cubic-bezier(0.83, 0, 0.17, 1)';
    const fly = stage.animate(
      [
        { transform: 'none' },
        { transform: `translate(${to.left - from.left}px, ${to.top - from.top}px) scale(${to.width / from.width})` },
      ],
      { duration: 700, easing: ease, fill: 'forwards' },
    );
    root.querySelector('.grid')!.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 220, fill: 'forwards' });
    root.querySelector('.bg')!.animate(
      [
        { clipPath: 'polygon(-20% 0%, 130% 0%, 130% 100%, -30% 100%)' },
        { clipPath: 'polygon(130% 0%, 130% 0%, 130% 100%, 118% 100%)' },
      ],
      { duration: 620, delay: 120, easing: ease, fill: 'forwards' },
    );
    await fly.finished;
    onfinish();
  }
</script>

<svelte:window onkeydown={(e) => (e.key === 'Escape' || e.key === ' ') && skip()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="splash" class:still={reduced} bind:this={root} onclick={skip} data-tauri-drag-region>
  <div class="bg"></div>

  <div class="shake">
    <div class="frame">
      <div class="grid" aria-hidden="true">
        <span class="hline"></span>
        <span class="vline"></span>
        <span class="mark tl"></span><span class="mark tr"></span><span class="mark bl"></span><span class="mark br"></span>
        <span class="coords">34.0522° N · 118.2437° W</span>
      </div>

      <div class="stage" bind:this={stage}>
        <div class="rig" bind:this={rig}>
          {#each Array(DEPTH) as _, i (i)}
            <svg
              class="layer"
              viewBox={VIEWBOX}
              aria-hidden="true"
              style:transform="translateZ({-(i + 1) * 1.1}px)"
              style:fill="color-mix(in srgb, #8a6100 {100 - i * 6}%, #140e00)"
            >
              {#each N as d (d)}<path {d} />{/each}
            </svg>
          {/each}

          <svg class="face" viewBox={VIEWBOX} role="img" aria-label="NOVA">
            <defs>
              <linearGradient id="sp-fold" x1="28" y1="8" x2="50" y2="60" gradientUnits="userSpaceOnUse">
                <stop offset="0" stop-color="var(--logo-fold-a, #a77a00)" />
                <stop offset="0.55" stop-color="var(--logo-fold-b, #e0aa00)" />
                <stop offset="1" stop-color="var(--logo-fill, #ffc300)" />
              </linearGradient>
              <linearGradient id="sp-rise" x1="62" y1="2" x2="48" y2="52" gradientUnits="userSpaceOnUse">
                <stop offset="0.25" stop-color="var(--logo-fill, #ffc300)" />
                <stop offset="1" stop-color="var(--logo-rise, #c99300)" />
              </linearGradient>
              <linearGradient id="sp-tail-up" x1="0" y1="1" x2="0" y2="0">
                <stop offset="0" stop-color="var(--logo-fill, #ffc300)" stop-opacity="0.9" />
                <stop offset="1" stop-color="var(--logo-fill, #ffc300)" stop-opacity="0" />
              </linearGradient>
              <linearGradient id="sp-tail-down" x1="0" y1="0" x2="0" y2="1">
                <stop offset="0" stop-color="var(--logo-fill, #ffc300)" stop-opacity="0.9" />
                <stop offset="1" stop-color="var(--logo-fill, #ffc300)" stop-opacity="0" />
              </linearGradient>
              <linearGradient id="sp-shine" x1="0" x2="1" y1="0" y2="0">
                <stop offset="0" stop-color="#fff" stop-opacity="0" />
                <stop offset="0.5" stop-color="#fff" stop-opacity="0.7" />
                <stop offset="1" stop-color="#fff" stop-opacity="0" />
              </linearGradient>
              <clipPath id="sp-clip-n">{#each N as d (d)}<path {d} />{/each}</clipPath>
              <clipPath id="sp-clip-all">
                {#each N as d (d)}<path {d} />{/each}
                {#each letters as l (l.cls)}<path d={l.d} clip-rule="evenodd" />{/each}
              </clipPath>
              {#each letters as l (l.cls)}
                <clipPath id="sp-cut-{l.cls}">
                  <rect class="clip-{l.cls}" x={l.clip[0]} y="-6" width={l.clip[1]} height="75" />
                </clipPath>
              {/each}
            </defs>

            <g class="g-fold">
              <path class="trail" d={trails.fold} fill="url(#sp-tail-up)" />
              <path d={N_FOLD} fill="url(#sp-fold)" />
            </g>
            <g class="g-stem">
              <path class="trail" d={trails.stem} fill="url(#sp-tail-up)" />
              <path d={N_STEM} fill="var(--logo-fill, #ffc300)" />
            </g>
            <g class="g-rise">
              <path class="trail" d={trails.rise} fill="url(#sp-tail-down)" />
              <path d={N_RISE} fill="url(#sp-rise)" />
            </g>

            {#each letters as l (l.cls)}
              <g clip-path="url(#sp-cut-{l.cls})">
                <path class={l.cls} d={l.d} fill="var(--logo-fill, #ffc300)" fill-rule="evenodd" />
              </g>
              <rect class="edge edge-{l.cls}" x={l.clip[0]} y="-4" width="2.4" height="71" fill="#fff3c4" />
            {/each}

            <g clip-path="url(#sp-clip-n)">
              <rect class="flash" x="0" y="0" width="70" height="63" fill="#fff" />
              <rect class="shine-n" x="0" y="-10" width="34" height="83" fill="url(#sp-shine)" />
            </g>
            <g clip-path="url(#sp-clip-all)">
              <rect class="shine-all" x="0" y="-10" width="60" height="83" fill="url(#sp-shine)" />
            </g>

            <path class="wave" d={nOutline} fill="none" stroke="var(--logo-fill, #ffc300)" stroke-width="1" vector-effect="non-scaling-stroke" />
            <path class="wave" d={nOutline} fill="none" stroke="var(--logo-fill, #ffc300)" stroke-width="1" vector-effect="non-scaling-stroke" />
          </svg>
        </div>
      </div>
    </div>
  </div>

  <div class="loading" class:on={slow && !ready}></div>
</div>

<style>
  .splash {
    position: fixed;
    inset: 0;
    z-index: 100;
    display: grid;
    place-items: center;
    overflow: hidden;
    cursor: default;
  }

  .bg {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(60% 50% at 50% 50%, rgb(var(--nova-rgb) / 0.045), transparent 70%),
      #08080a;
  }

  .shake,
  .frame {
    position: relative;
  }

  .frame {
    width: min(44vw, 500px);
  }

  .stage {
    position: relative;
    aspect-ratio: 240 / 63;
    perspective: 900px;
    transform-origin: top left;
  }

  .rig {
    position: absolute;
    inset: 0;
    transform-style: preserve-3d;
  }

  .face,
  .layer {
    position: absolute;
    inset: 0;
    display: block;
    width: 100%;
    height: 100%;
    overflow: visible;
  }

  .layer {
    opacity: 0;
  }

  .face {
    transform: translateZ(0.01px);
  }

  .face :global(g),
  .face :global(path),
  .face :global(rect) {
    transform-box: fill-box;
  }

  .g-stem,
  .g-rise,
  .g-fold {
    opacity: 0;
  }

  .g-stem .trail,
  .g-fold .trail {
    transform-origin: 50% 100%;
  }

  .g-rise .trail {
    transform-origin: 50% 0%;
  }

  [class^='clip-'] {
    transform-origin: 0% 50%;
    transform: skewX(-12deg) scaleX(0);
  }

  .edge {
    opacity: 0;
    transform-origin: 50% 50%;
  }

  .flash,
  .wave {
    opacity: 0;
  }

  .wave {
    transform-origin: 50% 50%;
  }

  .still .g-stem,
  .still .g-rise,
  .still .g-fold {
    opacity: 1;
  }

  .still .trail,
  .still .grid {
    display: none;
  }

  .still [class^='clip-'] {
    transform: none;
  }

  .grid {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .hline,
  .vline {
    position: absolute;
    background: var(--logo-fill, #ffc300);
    opacity: 0.35;
  }

  .hline {
    left: -100vw;
    width: 300vw;
    top: 100%;
    height: 1px;
    transform: scaleX(0);
  }

  .vline {
    left: 6.2%;
    top: -100vh;
    height: 300vh;
    width: 1px;
    transform-origin: 50% 50%;
    transform: rotate(12deg) scaleY(0);
  }

  .mark {
    position: absolute;
    width: 14px;
    height: 14px;
    border: 0 solid rgb(var(--hl-rgb) / 0.5);
    opacity: 0;
  }

  .tl {
    left: -26px;
    top: -26px;
    border-width: 1px 0 0 1px;
  }

  .tr {
    right: -26px;
    top: -26px;
    border-width: 1px 1px 0 0;
  }

  .bl {
    left: -26px;
    bottom: -26px;
    border-width: 0 0 1px 1px;
  }

  .br {
    right: -26px;
    bottom: -26px;
    border-width: 0 1px 1px 0;
  }

  .coords {
    position: absolute;
    right: 0;
    top: calc(100% + 14px);
    font: 500 11px/1 var(--mono);
    letter-spacing: 0.04em;
    color: rgb(var(--hl-rgb) / 0.4);
    white-space: nowrap;
    opacity: 0;
  }

  .loading {
    position: absolute;
    left: 50%;
    bottom: 22%;
    width: 120px;
    height: 1px;
    margin-left: -60px;
    overflow: hidden;
    opacity: 0;
    transition: opacity 300ms ease;
  }

  .loading.on {
    opacity: 1;
  }

  .loading::after {
    content: '';
    position: absolute;
    inset: 0;
    width: 40%;
    background: var(--logo-fill, #ffc300);
    animation: scan 1.1s cubic-bezier(0.65, 0, 0.35, 1) infinite;
  }

  @keyframes scan {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(250%);
    }
  }
</style>
