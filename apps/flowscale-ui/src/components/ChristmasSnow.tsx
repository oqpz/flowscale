import {useEffect, useRef} from 'react';

const FLAKES = 55;

interface Flake {
  x: number;
  y: number;
  r: number;
  vy: number;
  phase: number;
  sway: number;
  tint: string;
}

// Low snow mound: ~7-11px tall mid-span, micro-undulations, tapering to 0 at both corners.
const RIDGE_LINE = Array.from({length: 121}, (_, i) => {
  const x = i * 10;
  const env = Math.sqrt(Math.sin((x / 1200) * Math.PI));
  const bump = 9 + Math.sin(x / 70) * 1.2 + Math.sin(x / 23 + 1) * 0.7 + Math.sin(x / 9) * 0.25;
  return `${x} ${(18 - bump * env).toFixed(2)}`;
}).join(' L');
const STRIP_RIDGE = `M${RIDGE_LINE}`;
const STRIP_PATH = `M0 18 L${RIDGE_LINE} L1200 18 Z`;

export function ChristmasSnow({animated, scaling}: {animated: boolean; scaling: boolean}) {
  const ref = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = ref.current;
    const ctx = canvas?.getContext('2d');
    if (!canvas || !ctx) return;

    let w = 0;
    let h = 0;
    const resize = () => {
      const dpr = window.devicePixelRatio || 1;
      w = canvas.clientWidth;
      h = canvas.clientHeight;
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    resize();

    const flakes: Flake[] = Array.from({length: FLAKES}, () => ({
      x: Math.random() * w,
      y: Math.random() * h,
      r: 1 + Math.random() * 2.2,
      vy: 14 + Math.random() * 22,
      phase: Math.random() * Math.PI * 2,
      sway: 6 + Math.random() * 12,
      tint: Math.random() < 0.3 ? 'rgba(200, 225, 255, 0.85)' : 'rgba(255, 255, 255, 0.85)',
    }));

    const draw = () => {
      ctx.clearRect(0, 0, w, h);
      for (const f of flakes) {
        ctx.fillStyle = f.tint;
        ctx.beginPath();
        ctx.arc(f.x + Math.sin(f.phase) * f.sway, f.y, f.r, 0, Math.PI * 2);
        ctx.fill();
      }
    };

    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
    let raf = 0;
    let last = 0;
    const tick = (now: number) => {
      const dt = Math.min((now - last) / 1000, 0.1);
      last = now;
      for (const f of flakes) {
        f.y += f.vy * dt;
        f.phase += dt * 0.8;
        if (f.y - f.r > h) {
          f.y = -f.r;
          f.x = Math.random() * w;
        }
      }
      draw();
      raf = requestAnimationFrame(tick);
    };
    const stop = () => {
      cancelAnimationFrame(raf);
      raf = 0;
    };
    const sync = () => {
      stop();
      // While a game is being scaled, every bit of GPU time belongs to it.
      if (reduced.matches || document.hidden || scaling) {
        if (reduced.matches) draw();
        return;
      }
      last = performance.now();
      raf = requestAnimationFrame(tick);
    };

    sync();
    const onResize = () => {
      resize();
      if (!raf) draw();
    };
    window.addEventListener('resize', onResize);
    document.addEventListener('visibilitychange', sync);
    reduced.addEventListener('change', sync);
    return () => {
      stop();
      window.removeEventListener('resize', onResize);
      document.removeEventListener('visibilitychange', sync);
      reduced.removeEventListener('change', sync);
    };
  }, [animated, scaling]);

  return (
    <>
      {animated && <canvas ref={ref} className="fs-snow" aria-hidden="true" />}
      <svg
        className="fs-snow-strip"
        viewBox="0 0 1200 18"
        preserveAspectRatio="none"
        aria-hidden="true"
      >
        <defs>
          <linearGradient id="fs-snow-grad" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor="#f4f8ff" />
            <stop offset="1" stopColor="#c8d9ec" />
          </linearGradient>
        </defs>
        <path d={STRIP_PATH} fill="url(#fs-snow-grad)" opacity="0.92" />
        <path d={STRIP_RIDGE} className="fs-snow-ridge" />
      </svg>
    </>
  );
}
