<script lang="ts">
  import { app } from '$lib/state/app.svelte';

  let { reduced = false }: { reduced?: boolean } = $props();

  type Kind = 'dot' | 'soft' | 'crystal';

  interface Flake {
    x: number;
    y: number;
    vx: number;
    kind: Kind;
    size: number;
    depth: number;
    speed: number;
    sway: number;
    freq: number;
    phase: number;
    spin: number;
    angle: number;
  }

  const FRAME_MS = 1000 / 40;
  const REPEL = 120;

  let canvas = $state<HTMLCanvasElement>();

  function makeSprite(kind: Kind, size: number, dpr: number) {
    const px = Math.ceil((size * 2 + 4) * dpr);
    const c = document.createElement('canvas');
    c.width = c.height = px;
    const g = c.getContext('2d')!;
    const mid = px / 2;
    if (kind === 'crystal') {
      g.translate(mid, mid);
      g.strokeStyle = 'rgba(232, 243, 255, 0.8)';
      g.lineCap = 'round';
      g.lineWidth = Math.max(0.9, size * 0.1) * dpr;
      const arm = size * dpr;
      for (let i = 0; i < 6; i++) {
        g.save();
        g.rotate((Math.PI / 3) * i);
        g.beginPath();
        g.moveTo(0, 0);
        g.lineTo(0, -arm);
        for (const at of [0.45, 0.72]) {
          const len = arm * (at === 0.45 ? 0.38 : 0.26);
          g.moveTo(0, -arm * at);
          g.lineTo(len * 0.8, -arm * at - len * 0.6);
          g.moveTo(0, -arm * at);
          g.lineTo(-len * 0.8, -arm * at - len * 0.6);
        }
        g.stroke();
        g.restore();
      }
      g.setTransform(1, 0, 0, 1, 0, 0);
      const glow = g.createRadialGradient(mid, mid, 0, mid, mid, arm);
      glow.addColorStop(0, 'rgba(200, 225, 255, 0.35)');
      glow.addColorStop(1, 'rgba(200, 225, 255, 0)');
      g.globalCompositeOperation = 'destination-over';
      g.fillStyle = glow;
      g.fillRect(0, 0, px, px);
      return c;
    }
    const r = size * dpr;
    const grad = g.createRadialGradient(mid, mid, 0, mid, mid, r);
    const edge = kind === 'soft' ? 0 : 0.85;
    grad.addColorStop(0, `rgba(244, 249, 255, ${kind === 'soft' ? 0.5 : 1})`);
    grad.addColorStop(kind === 'soft' ? 0.35 : 0.55, `rgba(244, 249, 255, ${kind === 'soft' ? 0.28 : 0.95})`);
    grad.addColorStop(1, `rgba(244, 249, 255, ${edge * 0})`);
    g.fillStyle = grad;
    g.fillRect(0, 0, px, px);
    return c;
  }

  $effect(() => {
    if (!canvas || !app.winterOn) return;
    const cv = canvas;
    const ctx = cv.getContext('2d')!;
    const live = app.snowLive && !reduced;
    let w = 0;
    let h = 0;
    let dpr = 1;
    let flakes: Flake[] = [];
    let raf = 0;
    let last = 0;
    const sprites = new Map<string, HTMLCanvasElement>();
    const pointer = { x: -999, y: -999 };

    const rand = (a: number, b: number) => a + Math.random() * (b - a);

    function sprite(f: Flake) {
      const key = `${f.kind}:${f.size.toFixed(1)}`;
      let s = sprites.get(key);
      if (!s) sprites.set(key, (s = makeSprite(f.kind, f.size, dpr)));
      return s;
    }

    function spawn(kind: Kind, size: number, depth: number, speed: [number, number]): Flake {
      return {
        x: rand(0, w),
        y: rand(0, h),
        vx: 0,
        kind,
        size,
        depth,
        speed: rand(speed[0], speed[1]),
        sway: rand(8, 20) * depth,
        freq: rand(0.35, 0.9),
        phase: rand(0, Math.PI * 2),
        spin: kind === 'crystal' ? rand(-0.7, 0.7) : 0,
        angle: rand(0, Math.PI * 2),
      };
    }

    function build() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = window.innerWidth;
      h = window.innerHeight;
      cv.width = Math.round(w * dpr);
      cv.height = Math.round(h * dpr);
      sprites.clear();
      const total = Math.max(60, Math.round((w * h) / 7500));
      flakes = [
        ...Array.from({ length: Math.round(total * 0.5) }, () => spawn('dot', rand(1.2, 1.8), 0.45, [14, 24])),
        ...Array.from({ length: Math.round(total * 0.3) }, () => spawn('dot', rand(2, 2.8), 0.75, [30, 44])),
        ...Array.from({ length: Math.round(total * 0.12) }, () => spawn('soft', rand(5, 8), 1, [48, 70])),
        ...Array.from({ length: Math.max(6, Math.round((w * h) / 80000)) }, () => spawn('crystal', rand(5, 8), 0.9, [26, 40])),
      ];
    }

    function draw() {
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, cv.width, cv.height);
      for (const f of flakes) {
        const s = sprite(f);
        const cx = f.x * dpr;
        const cy = f.y * dpr;
        if (f.kind === 'crystal') {
          ctx.setTransform(1, 0, 0, 1, cx, cy);
          ctx.rotate(f.angle);
          ctx.globalAlpha = 0.7;
          ctx.drawImage(s, -s.width / 2, -s.height / 2);
        } else {
          ctx.setTransform(1, 0, 0, 1, 0, 0);
          ctx.globalAlpha = 1;
          ctx.drawImage(s, cx - s.width / 2, cy - s.height / 2);
        }
      }
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.globalAlpha = 1;
    }

    function step(dt: number, t: number) {
      const wind = Math.sin(t * 0.21) * 22 + Math.sin(t * 0.57 + 1.3) * 12 + 6;
      for (const f of flakes) {
        const dx = f.x - pointer.x;
        const dy = f.y - pointer.y;
        const dist = Math.hypot(dx, dy);
        if (dist < REPEL && dist > 0.1) {
          const push = (1 - dist / REPEL) * 260 * f.depth;
          f.vx += (dx / dist) * push * dt * 6;
          f.y += (dy / dist) * push * dt * 0.6;
        }
        f.vx *= 1 - Math.min(1, 2.2 * dt);
        f.x += (wind * f.depth + Math.cos(t * f.freq + f.phase) * f.sway * f.freq + f.vx) * dt;
        f.y += f.speed * dt;
        f.angle += f.spin * dt;
        if (f.y > h + 14) {
          f.y = -14;
          f.x = rand(0, w);
        }
        if (f.x > w + 20) f.x = -20;
        else if (f.x < -20) f.x = w + 20;
      }
    }

    function frame(now: number) {
      raf = requestAnimationFrame(frame);
      if (now - last < FRAME_MS) return;
      const dt = Math.min((now - last) / 1000, 0.08);
      last = now;
      step(dt, now / 1000);
      draw();
    }

    const onMove = (e: PointerEvent) => {
      pointer.x = e.clientX;
      pointer.y = e.clientY;
    };
    const onLeave = () => {
      pointer.x = pointer.y = -999;
    };
    const onResize = () => {
      build();
      draw();
    };

    build();
    draw();
    if (live) {
      raf = requestAnimationFrame((n) => {
        last = n;
        frame(n);
      });
      window.addEventListener('pointermove', onMove, { passive: true });
      document.addEventListener('pointerleave', onLeave);
    }
    window.addEventListener('resize', onResize);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener('pointermove', onMove);
      document.removeEventListener('pointerleave', onLeave);
      window.removeEventListener('resize', onResize);
    };
  });
</script>

{#if app.winterOn}
  <canvas bind:this={canvas} class="snow" aria-hidden="true" style:width="100vw" style:height="100vh"></canvas>
{/if}

<style>
  .snow {
    position: fixed;
    inset: 0;
    z-index: 35;
    pointer-events: none;
  }
</style>
