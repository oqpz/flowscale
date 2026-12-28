export type UiTheme = 'classic' | 'material3';

// index.html reads the same key before first paint, so keep both in sync.
const STORAGE_KEY = 'flowscale_ui_theme';
const EASE_OUT = 'cubic-bezier(0.16, 1, 0.3, 1)';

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
  const root = document.documentElement;
  if (root.classList.contains('fs-theme-morph') || root.classList.contains('m3-theme-switching')) return;

  try {
    window.localStorage.setItem(STORAGE_KEY, next);
  } catch {
    /* storage unavailable: theme stays session-only */
  }
  // Let the new colors paint once without interpolating individual controls.
  const apply = () => {
    root.classList.add('m3-theme-switching');
    commit();
    requestAnimationFrame(() => {
      // Resolve new styles before lifting the guard, including inside a view-transition snapshot.
      getComputedStyle(root).getPropertyValue('--fs-bg-canvas');
      requestAnimationFrame(() => root.classList.remove('m3-theme-switching'));
    });
  };
  if (prefersReducedMotion()) {
    apply();
    return;
  }

  const box = origin.getBoundingClientRect();
  const x = box.left + box.width / 2;
  const y = box.top + box.height / 2;
  const maxR = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y));
  root.style.setProperty('--theme-origin-x', `${x}px`);
  root.style.setProperty('--theme-origin-y', `${y}px`);
  root.style.setProperty('--theme-max-radius', `${maxR}px`);

  root.classList.add('fs-theme-morph');
  const settle = () => root.classList.remove('fs-theme-morph');
  if (typeof document.startViewTransition === 'function') {
    document.startViewTransition(apply).finished.then(settle, settle);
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
      {duration: 420, easing: EASE_OUT, fill: 'forwards'},
    )
    .finished.then(() => {
      apply();
      return veil.animate([{opacity: 1}, {opacity: 0}], {duration: 160, easing: EASE_OUT, fill: 'forwards'})
        .finished;
    })
    .catch(() => {
      if (root.dataset.uiTheme !== next) apply();
    })
    .finally(() => {
      veil.remove();
      settle();
    });
}
