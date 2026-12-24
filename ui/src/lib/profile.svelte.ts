// Applies the display profile: canvas size, layout, density and touch mode.
//
// A fixed profile draws a width×height canvas; a window of another size scales it to fit.
// A `fill` profile (ordinary monitors) uses the window's own size and picks the layout from its
// shape, so it works at 1920×1080 as well as 3440×1440.

import type { DisplayProfile, Layout } from './types';
import { kindOf, type Kind } from './kind';
import { touchDevice } from './params';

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
export const display = $state<{
  layout: Layout;
  height: number;
  kind: Kind;
  /** A finger can press something here. */
  touch: boolean;
  /** A high bar: it has layouts of its own. */
  tall: boolean;
  /** A phone or 7" display: it has screens of its own (screens/phone). */
  phone: boolean;
  /** That phone lies on its side. */
  wide: boolean;
  /** A tablet: screens of its own, too (screens/tablet). */
  tablet: boolean;
  /** Phone or tablet: they share the look of their controls. */
  hand: boolean;
  /** The canvas is higher than wide. */
  upright: boolean;
}>({ layout: 'wide', height: 1080, kind: 'monitor', touch: false, tall: false, phone: false, wide: false, tablet: false, hand: false, upright: false });

/** Wider than this a phone lies on its side. By width alone: a keyboard on the screen may take half the height. */
const PORTRAIT_PHONE = 560;

/** Any touch screen, also beside a mouse: a window that fills a monitor does not know which it is on. */
const anyTouch = matchMedia('(any-pointer: coarse)').matches;

export function applyProfile(p: DisplayProfile, c: Canvas): void {
  display.height = c.height;
  // A profile that fills the window fits any display, so the device has to say it.
  display.touch = p.touch || (!!p.fill && anyTouch);
  const finger = p.touch || (!!p.fill && touchDevice);
  display.kind = kindOf(c.width, c.height, finger, c.layout);
  display.tall = display.kind === 'bar';
  display.phone = display.kind === 'phone';
  display.wide = display.phone && c.width >= PORTRAIT_PHONE;
  // Without the browser's bars a phone on its side is as flat as a touch bar, but it is none.
  display.tablet = display.kind === 'tablet';
  display.hand = display.phone || display.tablet;
  display.upright = c.height > c.width;
  const layout = display.wide ? 'wide' : display.tablet ? (display.upright ? 'portrait' : 'standard') : c.layout;
  display.layout = layout;
  const root = document.documentElement;
  root.style.setProperty('--w', `${c.width}px`);
  root.style.setProperty('--h', `${c.height}px`);
  root.dataset.layout = layout;
  root.dataset.tall = String(display.tall);
  root.dataset.phone = String(display.phone);
  root.dataset.wide = String(display.wide);
  root.dataset.tablet = String(display.tablet);
  root.dataset.hand = String(display.hand);
  root.dataset.beside = String(display.wide || (display.tablet && !display.upright));
  root.dataset.density = p.density;
  root.dataset.kind = display.kind;
  // Larger tap targets come with the profile; phones and tablets have sizes of their own (app.css).
  root.dataset.touch = String(p.touch);
  root.dataset.fill = String(!!p.fill);
  document.title = `RustyMFD · ${p.name}`;
}
