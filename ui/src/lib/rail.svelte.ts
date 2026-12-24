// Where the navigation bar sits, per device: like the language, a choice of the person in front
// of the screen. `?rail=top` overrides it, like `?profile=`.

import type { Layout } from './types';

export type RailSetting = 'auto' | 'top' | 'bottom' | 'left' | 'right';
export type RailPosition = Exclude<RailSetting, 'auto'>;

export const RAIL_SETTINGS: RailSetting[] = ['auto', 'top', 'bottom', 'left', 'right'];

const KEY = 'rusty-mfd.rail';
const valid = (v: string | null): v is RailSetting => RAIL_SETTINGS.includes(v as RailSetting);

class Rail {
  setting = $state<RailSetting>(
    (() => {
      const fromUrl = new URLSearchParams(location.search).get('rail');
      const stored = localStorage.getItem(KEY);
      return valid(fromUrl) ? fromUrl : valid(stored) ? stored : 'auto';
    })(),
  );

  set(value: RailSetting): void {
    this.setting = value;
    localStorage.setItem(KEY, value);
  }
}

export const rail = new Rail();

/**
 * The position for a layout. Auto: at the side on bars and tablets (height is scarce there), at the
 * bottom in portrait (in reach of the thumb), else on top.
 */
export function railPosition(setting: RailSetting, layout: Layout, tablet = false): RailPosition {
  if (setting !== 'auto') return setting;
  if (layout === 'bar' || (tablet && layout !== 'portrait')) return 'left';
  if (layout === 'portrait') return 'bottom';
  return 'top';
}
