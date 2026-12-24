// URL parameters. The token from `?token=` is kept for this browser, so a bookmark without it
// keeps working after the first visit.

const query = new URLSearchParams(location.search);
const TOKEN_KEY = 'rusty-mfd.token';

const fromUrl = query.get('token');
if (fromUrl) {
  localStorage.setItem(TOKEN_KEY, fromUrl);
}

export const token: string | null = fromUrl ?? localStorage.getItem(TOKEN_KEY);

/** The profile this client renders; `null` uses the server's default. */
export const profileParam: string | null = query.get('profile');

/** The page runs in RustyMFD's own window (the app adds `app=1`): profiles chosen here resize it. */
export const inAppWindow: boolean = query.get('app') === '1';

/** A phone or tablet: the finger is its main pointer (a laptop with a touch screen is none). */
export const touchDevice: boolean = matchMedia('(pointer: coarse)').matches;

/** Snapshots per second, for weak devices: `?rate=5`. */
export const rateParam: string | null = query.get('rate');

/** Navigates to the same page with another profile. */
export function openProfile(id: string): void {
  const next = new URLSearchParams(location.search);
  next.set('profile', id);
  location.search = next.toString();
}

/** A screen to pin on load, e.g. `?screen=explorer` for a display that only shows data. */
export const screenParam: string | null = query.get('screen');
