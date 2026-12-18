// C55.1 offline Material-Symbols-Rounded-style icons. Every element carries `m3-only`, so Classic never renders them.
import type {ReactNode} from 'react';

const PATHS = {
  layers: 'M12 4 3 8.5l9 4.5 9-4.5L12 4Z M3 12.5l9 4.5 9-4.5 M3 16.5l9 4.5 9-4.5',
  tune: 'M4 7h9 M19 7h1 M4 17h3 M13 17h7 M16 5a2 2 0 1 0 0 4a2 2 0 1 0 0-4Z M10 15a2 2 0 1 0 0 4a2 2 0 1 0 0-4Z',
  info: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18Z M12 11v5 M12 7.5v.01',
  terminal: 'M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z M8 9.5l3 2.5-3 2.5 M13 15h3',
  overview: 'M4 5h16v14H4z M4 10h16 M10 10v9',
  expand: 'M4 9V6a2 2 0 0 1 2-2h3 M15 4h3a2 2 0 0 1 2 2v3 M20 15v3a2 2 0 0 1-2 2h-3 M9 20H6a2 2 0 0 1-2-2v-3',
  bolt: 'M13 3 5 13.5h6L10 21l8-10.5h-6L13 3Z',
  monitor: 'M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2Z M8 21h8 M12 17v4',
  crop: 'M6 2v14a2 2 0 0 0 2 2h14 M18 22V8a2 2 0 0 0-2-2H2',
  gauge: 'M3.5 17a9 9 0 1 1 17 0 M12 14l4.5-4.5 M12 14v.01',
  leaf: 'M5 19c0-8 5-13 15-14-1 10-6 15-14 15 M5 19l7-7',
  power: 'M12 3v8 M6.3 6.3a8 8 0 1 0 11.4 0',
  play: 'M8 5.5v13a1 1 0 0 0 1.5.86l10.5-6.5a1 1 0 0 0 0-1.72L9.5 4.64A1 1 0 0 0 8 5.5Z',
  stop: 'M7 6h10a1 1 0 0 1 1 1v10a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1Z',
  cancel: 'M7.5 7.5l9 9 M16.5 7.5l-9 9',
  snow: 'M12 3v18 M4.2 7.5l15.6 9 M4.2 16.5l15.6-9 M9 4l3 3 3-3 M9 20l3-3 3 3',
} as const;

const CHECK = 'M5 12.5l4.5 4.5L19 7.5';

export type M3IconName = keyof typeof PATHS;

// One size and one stroke for every icon; color always comes from the text role via currentColor.
const SIZE = 16;
const STROKE = 1.5;

function Svg({className, children}: {className: string; children: ReactNode}) {
  return (
    <svg
      className={`m3-only m3-icon ${className}`.trim()}
      width={SIZE}
      height={SIZE}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={STROKE}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {children}
    </svg>
  );
}

export function M3Icon({name, className = ''}: {name: M3IconName; className?: string}) {
  return (
    <Svg className={className}>
      <path d={PATHS[name]} />
    </Svg>
  );
}

/** Leading chip icon stacked with a check; CSS crossfades them (opacity + blur + scale) on selection. */
export function M3ChipIcons({icon}: {icon: M3IconName}) {
  return (
    <span className="m3-only m3-swap" aria-hidden="true">
      <M3Icon name={icon} className="m3-chip-icon" />
      <Svg className="m3-chip-check">
        <path d={CHECK} />
      </Svg>
    </span>
  );
}

export function M3SwitchGlyph() {
  return (
    <span className="m3-only m3-swap m3-switch-glyph" aria-hidden="true">
      <Svg className="m3-glyph-check">
        <path d={CHECK} />
      </Svg>
      <M3Icon name="cancel" className="m3-glyph-x" />
    </span>
  );
}
