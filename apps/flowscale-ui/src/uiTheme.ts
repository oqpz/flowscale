export type UiTheme = 'classic' | 'material3';

// index.html reads the same key before first paint, so keep both in sync.
const STORAGE_KEY = 'flowscale_ui_theme';
const EMPHASIZED = 'cubic-bezier(0.2, 0, 0, 1)';
const RIPPLE_TARGETS = '.fs-btn, .fs-nav-pill, .fs-subtab, .fs-preset-pill, .fs-profile-item, .fs-segmented-item';

const prefersReducedMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

export function readUiTheme(): UiTheme {
  try {
    return window.localStorage.getItem(STORAGE_KEY) === 'material3' ? 'material3' : 'classic';
  } catch {
    return 'classic';
  }
}

/**
 * Persists `next` and reveals it with a circle growing from `origin`'s center.
 * `commit` must apply the theme to the DOM synchronously (it runs inside the view-transition callback).
 */
export function switchUiTheme(origin: HTMLElement, next: UiTheme, commit: () => void) {
  try {
    window.localStorage.setItem(STORAGE_KEY, next);
  } catch {
    /* storage unavailable: theme stays session-only */
  }
  const root = document.documentElement;
  const box = origin.getBoundingClientRect();
  const x = box.left + box.width / 2;
  const y = box.top + box.height / 2;
  const maxR = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
  root.style.setProperty('--theme-origin-x', `${x}px`);
  root.style.setProperty('--theme-origin-y', `${y}px`);
  root.style.setProperty('--theme-max-radius', `${maxR}px`);

  // Colors snap instead of transitioning, so the revealed theme is already settled inside the circle.
  const apply = () => {
    root.classList.add('flowscale-theme-switching');
    commit();
  };
  const settle = () => root.classList.remove('flowscale-theme-switching', 'fs-theme-morph');

  if (prefersReducedMotion()) {
    apply();
    requestAnimationFrame(() => requestAnimationFrame(settle));
    return;
  }

  origin.animate(
    [
      {transform: 'scale(1)'},
      {transform: 'scale(0.78)', offset: 0.22},
      {transform: 'scale(1.12)', offset: 0.55},
      {transform: 'scale(0.97)', offset: 0.8},
      {transform: 'scale(1)'},
    ],
    {duration: 520, easing: EMPHASIZED},
  );

  if (typeof document.startViewTransition === 'function') {
    root.classList.add('fs-theme-morph');
    document.startViewTransition(apply).finished.finally(settle);
    return;
  }

  // Fallback: a veil in the next theme's canvas color grows from the logo, then the theme swaps under it.
  const previous = root.dataset.uiTheme ?? 'classic';
  root.dataset.uiTheme = next;
  const fill = getComputedStyle(root).getPropertyValue('--fs-bg-canvas');
  root.dataset.uiTheme = previous;
  const veil = document.createElement('div');
  veil.className = 'fs-theme-veil';
  veil.style.backgroundColor = fill;
  document.body.append(veil);
  veil
    .animate(
      [{clipPath: `circle(0px at ${x}px ${y}px)`}, {clipPath: `circle(${maxR}px at ${x}px ${y}px)`}],
      {duration: 550, easing: EMPHASIZED},
    )
    .finished.then(() => {
      apply();
      return veil.animate([{opacity: 1}, {opacity: 0}], {duration: 180, easing: 'ease-out', fill: 'forwards'})
        .finished;
    })
    .finally(() => {
      veil.remove();
      settle();
    });
}

/** Delegated Material 3 ink ripple from the exact pointer position plus card spotlight; no-op outside material3. */
export function installM3Ripple(): () => void {
  const onPointerDown = (event: PointerEvent) => {
    if (document.documentElement.dataset.uiTheme !== 'material3' || event.button !== 0) return;
    if (prefersReducedMotion() || !(event.target instanceof Element)) return;
    const host = event.target.closest<HTMLElement>(RIPPLE_TARGETS);
    if (!host || host.matches(':disabled')) return;
    const box = host.getBoundingClientRect();
    const px = event.clientX - box.left;
    const py = event.clientY - box.top;
    const size = 2 * Math.hypot(Math.max(px, box.width - px), Math.max(py, box.height - py));
    // Clip in a child layer so the host keeps overflow visible (its ::after hit-area extends past it).
    const layer = document.createElement('span');
    layer.className = 'm3-ripple-layer';
    const ink = document.createElement('span');
    ink.className = 'm3-ripple';
    ink.style.cssText = `width:${size}px;height:${size}px;left:${px - size / 2}px;top:${py - size / 2}px`;
    ink.addEventListener('animationend', () => layer.remove(), {once: true});
    layer.append(ink);
    host.append(layer);
  };
  // Card spotlight: one rAF-coalesced write of --spot-x/--spot-y on the hovered card.
  let frame = 0;
  let last: PointerEvent | null = null;
  const paintSpot = () => {
    frame = 0;
    const card = last?.target instanceof Element ? last.target.closest<HTMLElement>('.fs-card') : null;
    if (!card || !last) return;
    const box = card.getBoundingClientRect();
    card.style.setProperty('--spot-x', `${last.clientX - box.left}px`);
    card.style.setProperty('--spot-y', `${last.clientY - box.top}px`);
  };
  const onPointerMove = (event: PointerEvent) => {
    if (document.documentElement.dataset.uiTheme !== 'material3' || event.pointerType !== 'mouse') return;
    last = event;
    if (!frame) frame = requestAnimationFrame(paintSpot);
  };
  document.addEventListener('pointerdown', onPointerDown, {passive: true});
  document.addEventListener('pointermove', onPointerMove, {passive: true});
  return () => {
    document.removeEventListener('pointerdown', onPointerDown);
    document.removeEventListener('pointermove', onPointerMove);
    cancelAnimationFrame(frame);
  };
}
