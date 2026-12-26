// Which screen is shown. `auto` follows the game context; anything else is pinned.

import { screenParam } from './params';
import type { Context, SubState } from './types';

export type ScreenId =
  | 'offline'
  | 'menu'
  | 'on_foot'
  | 'eva'
  | 'pilot'
  | 'turret'
  | 'crew'
  | 'explorer'
  | 'settings';

/** The screen for a context. */
export function screenFor(ctx: Context | undefined, _sub?: SubState): ScreenId {
  switch (ctx?.kind) {
    case undefined:
    case 'offline':
    case 'connecting':
    case 'auth_failed':
      return 'offline';
    case 'menu':
    case 'loading':
    case 'no_character':
      return 'menu';
    case 'on_foot':
    case 'seated':
      return 'on_foot';
    case 'eva':
      return 'eva';
    case 'pilot':
      return 'pilot';
    case 'turret':
      return 'turret';
    case 'crew':
      return 'crew';
  }
}

const PIN_KEY = 'rusty-mfd.pin';
const SCREENS: ScreenId[] = ['offline', 'menu', 'on_foot', 'eva', 'pilot', 'turret', 'crew', 'explorer', 'settings'];

function initialPin(): ScreenId | null {
  const wanted = screenParam ?? sessionStorage.getItem(PIN_KEY);
  return SCREENS.includes(wanted as ScreenId) ? (wanted as ScreenId) : null;
}

/** A part of the settings that other screens lead to. */
export type SettingsTarget = 'connection' | 'weather' | 'launcher' | 'devices';

class Nav {
  /** `null` follows the context. */
  pinned = $state<ScreenId | null>(initialPin());

  /** Phones: the second page of the situation is open. */
  more = $state(false);
  /** The part the settings show when they open next. */
  target: SettingsTarget | null = null;

  openSettings(target: SettingsTarget): void {
    this.target = target;
    this.pin('settings');
  }

  pin(screen: ScreenId | null): void {
    this.pinned = screen;
    if (screen) sessionStorage.setItem(PIN_KEY, screen);
    else sessionStorage.removeItem(PIN_KEY);
  }
}

export const nav = new Nav();
