// Following the server to another port. Browsers keep localStorage per port, so this device's own
// settings travel along in the URL fragment (it is never sent to a server).
// main.ts imports this module first: the settings must be back before other modules read them.

const LOCAL = ['token', 'lang', 'sound', 'rail', 'debug', 'fullscreen', 'awake', 'controls', 'update.dismissed'].map((k) => `rusty-mfd.${k}`);
const SESSION = ['rusty-mfd.pin'];
const PREFIX = '#moved=';

function take(from: Storage, keys: string[]): Record<string, string> {
  return Object.fromEntries(keys.flatMap((k) => {
    const v = from.getItem(k);
    return v === null ? [] : [[k, v]];
  }));
}

function put(to: Storage, keys: string[], values: unknown): void {
  if (typeof values !== 'object' || values === null) return;
  for (const k of keys) {
    const v = (values as Record<string, unknown>)[k];
    if (typeof v === 'string') to.setItem(k, v);
  }
}

/** Opens this page on the server's new port. Does nothing behind a proxy (`npm run dev`). */
export function followServer(from: number, port: number): void {
  if (from === port || Number(location.port || 80) !== from) return;
  const next = new URL(location.href);
  next.port = String(port);
  const kept = { local: take(localStorage, LOCAL), session: take(sessionStorage, SESSION) };
  next.hash = PREFIX + encodeURIComponent(JSON.stringify(kept));
  location.replace(next);
}

if (location.hash.startsWith(PREFIX)) {
  try {
    const kept = JSON.parse(decodeURIComponent(location.hash.slice(PREFIX.length)));
    put(localStorage, LOCAL, kept?.local);
    put(sessionStorage, SESSION, kept?.session);
  } catch {
    /* damaged: start with this port's own settings */
  }
  history.replaceState(null, '', location.pathname + location.search);
}
