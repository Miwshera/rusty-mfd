// Applies the display profile: canvas size, layout, density and touch mode.
//
// A fixed profile draws a width×height canvas; a window of another size scales it to fit.
// A `fill` profile (ordinary monitors) uses the window's own size and picks the layout from its
// shape, so it works at 1920×1080 as well as 3440×1440.

import type { DisplayProfile, Layout } from './types';

/** The layout for a size, the same rule as the server's `Layout::from_size`. */
export function layoutFor(w: number, h: number): Layout {
  const r = w / Math.max(h, 1);
  return r < 0.95 ? 'portrait' : r >= 2.6 ? 'bar' : r >= 1.7 ? 'wide' : 'standard';
}

class Viewport {
  width = $state(window.innerWidth);
  height = $state(window.innerHeight);

  constructor() {
    // Measure the element, not window.inner*: some webviews report stale values after the
    // window is moved to another monitor or maximized.
    const measure = () => {
      const r = document.documentElement.getBoundingClientRect();
      this.width = Math.round(r.width) || window.innerWidth;
      this.height = Math.round(r.height) || window.innerHeight;
    };
    new ResizeObserver(measure).observe(document.documentElement);
    window.addEventListener('resize', measure);
  }
}

export const viewport = new Viewport();

/** The canvas the screens draw on, after applying `fill`. */
export interface Canvas {
  width: number;
  height: number;
  layout: Layout;
  scale: number;
}

export function canvasFor(p: DisplayProfile): Canvas {
  if (p.fill) {
    const { width, height } = viewport;
    return { width, height, layout: layoutFor(width, height), scale: 1 };
  }
  const scale = Math.min(viewport.width / p.width, viewport.height / p.height);
  return { width: p.width, height: p.height, layout: p.layout, scale };
}

/** The layout in use, for screens that arrange panels differently per layout. */
export const display = $state<{ layout: Layout; height: number; tall: boolean }>({ layout: 'wide', height: 1080, tall: false });

/** A bar high enough for panels above each other (Xeneon Edge, 720 px): it has layouts of its own. */
const TALL_BAR = 600;

export function applyProfile(p: DisplayProfile, c: Canvas): void {
  display.layout = c.layout;
  display.height = c.height;
  display.tall = c.layout === 'bar' && c.height >= TALL_BAR;
  const root = document.documentElement;
  root.style.setProperty('--w', `${c.width}px`);
  root.style.setProperty('--h', `${c.height}px`);
  root.dataset.layout = c.layout;
  root.dataset.tall = String(display.tall);
  root.dataset.density = p.density;
  root.dataset.touch = String(p.touch);
  root.dataset.fill = String(!!p.fill);
  document.title = `RustyMFD · ${p.name}`;
}
