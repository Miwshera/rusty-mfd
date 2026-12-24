// What kind of display this is. RustyMFD supports kinds, not models: browsers report sizes in CSS
// pixels, so devices of one kind are close to each other whatever their resolution.
// One rule for all of them, without Svelte, so `npm test` can check it.

import type { Layout } from './types';

/**
 * `bar`: a touch bar with room for panels above each other (Corsair Xeneon Edge).
 * `strip`: a low bar, only to read (Lian Li 8.8").
 * `phone`: also 7" touch displays. `tablet`. `monitor`: everything else, only to read.
 */
export type Kind = 'bar' | 'strip' | 'phone' | 'tablet' | 'monitor';

/** A bar at least this high has room for panels above each other. */
const HIGH_BAR = 600;
/** Touch screens with a shorter side below this are phones (the limit Android uses, too). */
const PHONE_SIDE = 600;
/** Longer than this it is a touch strip, not a phone. */
const PHONE_LENGTH = 1100;

export function kindOf(width: number, height: number, touch: boolean, layout: Layout): Kind {
  const short = Math.min(width, height);
  // Before the bars: a phone on its side is as flat as one once the browser's own bars are gone.
  if (touch && short < PHONE_SIDE && Math.max(width, height) <= PHONE_LENGTH) return 'phone';
  if (layout === 'bar') return height >= HIGH_BAR ? 'bar' : 'strip';
  return touch ? 'tablet' : 'monitor';
}
