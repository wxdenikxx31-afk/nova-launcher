<script lang="ts">
  import { onMount } from 'svelte';
  import { N_STEM, N_FOLD, N_RISE, O, V, A, VIEWBOX } from '$lib/brand/glyphs';

  interface Props {
    ready?: boolean;
    reduced?: boolean;
    onreveal?: () => void;
    onfinish: () => void;
  }
  let { ready = true, reduced = false, onreveal, onfinish }: Props = $props();

  const MARK = 'M233 206H596C802 206 903 339 854 533C808 715 650 818 430 818H151L235 480L310 423H137L242 343H53Z M542 427C495 340 362 377 367 475C371 540 419 585 477 671C590 596 692 550 701 459C711 366 595 340 542 427Z';
  const HOLD = 2300;
  const OUT = 520;

  const stars = Array.from({ length: 70 }, (_, i) => {
    const r = (n: number) => { const x = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453; return x - Math.floor(x); };
    return { x: r(1) * 100, y: r(2) * 78, s: 0.6 + r(3) * 1.8, d: r(4) * 3, o: 0.25 + r(5) * 0.6 };
  });

  let leaving = $state(false);
  let started = Date.now();
  let done = false;

  function finish() {
    if (done) return;
    done = true;
    leaving = true;
    onreveal?.();
    setTimeout(onfinish, reduced ? 150 : OUT);
  }

  onMount(() => {
    started = Date.now();
    const t = setInterval(() => {
      if (ready && Date.now() - started >= (reduced ? 900 : HOLD)) { clearInterval(t); finish(); }
    }, 80);
    const cap = setTimeout(finish, 9000);
    return () => { clearInterval(t); clearTimeout(cap); };
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="splash" class:leaving class:reduced role="presentation" onclick={finish}>
  <div class="sky" aria-hidden="true">
    {#each stars as s, i (i)}
      <i style:left={s.x + '%'} style:top={s.y + '%'} style:width={s.s + 'px'} style:height={s.s + 'px'} style:--o={s.o} style:animation-delay={s.d + 's'}></i>
    {/each}
  </div>
  <svg class="hill" viewBox="0 0 1200 200" preserveAspectRatio="none" aria-hidden="true">
    <defs>
      <linearGradient id="cs-hill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a2a30" /><stop offset="1" stop-color="#121215" /></linearGradient>
    </defs>
    <path d="M0 200V150C180 150 260 92 470 70C640 52 760 40 900 62C1030 82 1110 118 1200 128V200Z" fill="url(#cs-hill)" />
  </svg>

  <div class="duo" role="img" aria-label="wxdenixx × NOVA">
    <svg class="mark" viewBox="22 184 874 656" aria-hidden="true">
      <defs>
        <linearGradient id="cs-red" x1="0" y1="0" x2="0.3" y2="1"><stop offset="0" stop-color="#ff5a40" /><stop offset="0.55" stop-color="#f52b16" /><stop offset="1" stop-color="#b3150a" /></linearGradient>
      </defs>
      <path d={MARK} fill="#5c0a04" fill-rule="evenodd" transform="translate(16 22)" />
      <path d={MARK} fill="url(#cs-red)" fill-rule="evenodd" />
      <path class="shine" d={MARK} fill="url(#cs-shine)" fill-rule="evenodd" />
      <linearGradient id="cs-shine" x1="0" y1="0" x2="1" y2="0.3"><stop offset="0.35" stop-color="#fff" stop-opacity="0" /><stop offset="0.5" stop-color="#fff" stop-opacity=".55" /><stop offset="0.65" stop-color="#fff" stop-opacity="0" /></linearGradient>
    </svg>
    <span class="x" aria-hidden="true"></span>
    <svg class="nova" viewBox={VIEWBOX} aria-hidden="true">
      <path d={N_STEM} fill="#ffc414" />
      <path d={N_FOLD} fill="#d99a00" />
      <path d={N_RISE} fill="#ffc414" />
      <path d={O} fill="#ffc414" fill-rule="evenodd" />
      <path d={V} fill="#ffc414" />
      <path d={A} fill="#ffc414" fill-rule="evenodd" />
    </svg>
  </div>

  <p class="fine">Неофициальный проект — его делает автор канала <b>@wxdenixx</b> для игроков. Не связан с администрацией NOVA RP.</p>
</div>

<style>
  .splash{position:fixed;inset:0;z-index:10000;overflow:hidden;background:radial-gradient(90% 70% at 30% 15%,#1b1010 0%,#0b0b0e 45%,#060608 100%);display:grid;place-items:center;cursor:pointer;user-select:none;
    transition:opacity .52s cubic-bezier(.4,0,.2,1),transform .52s cubic-bezier(.4,0,.2,1)}
  .splash.leaving{opacity:0;transform:scale(1.035);pointer-events:none}
  .sky{position:absolute;inset:0}
  .sky i{position:absolute;border-radius:50%;background:#fff;opacity:0;box-shadow:0 0 6px #fff8;animation:twinkle 3.2s ease-in-out infinite}
  .hill{position:absolute;left:0;right:0;bottom:0;width:100%;height:24%;opacity:0;animation:rise .9s .1s cubic-bezier(.2,.8,.2,1) forwards}
  .duo{position:relative;display:flex;align-items:center;gap:clamp(22px,4vw,48px);margin-bottom:6vh}
  .mark{height:clamp(84px,17vh,150px);width:auto;filter:drop-shadow(0 18px 28px #000a);opacity:0;animation:from-left .75s .15s cubic-bezier(.2,.8,.2,1) forwards}
  .nova{height:clamp(44px,9vh,78px);width:auto;filter:drop-shadow(0 10px 24px #ffb30033);opacity:0;animation:from-right .75s .15s cubic-bezier(.2,.8,.2,1) forwards}
  .x{position:relative;width:clamp(18px,2.4vh,26px);height:clamp(18px,2.4vh,26px);opacity:0;animation:pop .45s .62s cubic-bezier(.3,1.6,.5,1) forwards}
  .x::before,.x::after{content:'';position:absolute;left:50%;top:0;width:2px;height:100%;background:#d8d8de;border-radius:2px}
  .x::before{transform:translateX(-50%) rotate(45deg)}
  .x::after{transform:translateX(-50%) rotate(-45deg)}
  .shine{opacity:0;animation:glint 1s 1.15s ease-out forwards}
  .fine{position:absolute;bottom:clamp(14px,3vh,26px);left:0;right:0;margin:0;text-align:center;font:500 12px/1.4 var(--font,system-ui);color:#8d8d97;padding:0 24px;opacity:0;animation:fade .6s .9s ease forwards}
  .fine b{color:#c9c9d2;font-weight:600}
  @keyframes twinkle{0%,100%{opacity:calc(var(--o)*.35)}50%{opacity:var(--o)}}
  @keyframes rise{from{opacity:0;transform:translateY(30%)}to{opacity:1;transform:none}}
  @keyframes from-left{from{opacity:0;transform:translateX(-46px) scale(.96);filter:blur(6px)}to{opacity:1;transform:none;filter:drop-shadow(0 18px 28px #000a)}}
  @keyframes from-right{from{opacity:0;transform:translateX(46px) scale(.96);filter:blur(6px)}to{opacity:1;transform:none;filter:drop-shadow(0 10px 24px #ffb30033)}}
  @keyframes pop{from{opacity:0;transform:scale(.3) rotate(-45deg)}to{opacity:1;transform:none}}
  @keyframes glint{0%{opacity:0;transform:translateX(-30%)}40%{opacity:1}100%{opacity:0;transform:translateX(30%)}}
  @keyframes fade{to{opacity:1}}
  .reduced *,.reduced .sky i{animation-duration:.01s !important;animation-delay:0s !important}
  .reduced .shine{display:none}
  @media(prefers-reduced-motion:reduce){.splash *{animation-duration:.01s !important;animation-delay:0s !important}.shine{display:none}}
</style>
