import { token } from './params';
import type { ActionsInfo, DisplayProfile, Info, OnClose, ProfileEntry, RsiStatus, TriggerStatus, Units, UpdateStatus, Weather } from './types';

async function call<T>(method: string, path: string, body?: unknown): Promise<T> {
  if (import.meta.env.MODE === 'demo') return (await (await import('./demo')).answer(method, path, body)) as T;
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  const res = await fetch(path, {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!res.ok) {
    let message = `${res.status} ${res.statusText}`;
    try {
      const err = await res.json();
      if (err?.error) message = err.error;
    } catch {
      /* not JSON */
    }
    throw new Error(message);
  }
  return (res.status === 204 ? undefined : await res.json()) as T;
}

export const api = {
  info: () => call<Info>('GET', '/api/info'),
  profiles: () => call<ProfileEntry[]>('GET', '/api/profiles'),
  putCustomProfile: (p: DisplayProfile) => call<DisplayProfile>('PUT', '/api/profiles/custom', p),
  putConfig: (patch: { game_addr?: string; profile?: string; units?: Units; updates?: { check: boolean }; weather?: { location: string }; rsi_status?: { show: boolean }; emotes?: { favourites: string[] | null } }) => call<void>('PUT', '/api/config', patch),
  /** Opens the web server to other devices or closes it, and sets its port; takes effect at once. */
  putServer: (server: { remote: boolean; port: number }) => call<{ port: number }>('PUT', '/api/server', server),
  /** A new token: every other device is disconnected and needs it. */
  replaceToken: () => call<void>('POST', '/api/token'),
  setPassphrase: (passphrase: string, remember: boolean) =>
    call<{ ok: boolean; warning: string | null }>('POST', '/api/passphrase', { passphrase, remember }),
  forgetPassphrase: () => call<void>('DELETE', '/api/passphrase'),
  reconnect: () => call<void>('POST', '/api/reconnect'),
  rsiStatus: () => call<RsiStatus>('GET', '/api/rsi-status'),
  weather: () => call<Weather>('GET', '/api/weather'),
  /** Which program the launcher button starts; empty: the usual one. Only on the host. */
  putLauncher: (path: string) => call<void>('PUT', '/api/launcher', { path }),
  startLauncher: () => call<void>('POST', '/api/launcher/start'),
  update: () => call<UpdateStatus>('GET', '/api/update'),
  checkUpdate: () => call<void>('POST', '/api/update/check'),
  installUpdate: () => call<void>('POST', '/api/update/install'),
  /** The app window takes the profile (size, monitor) and keeps it as the default. */
  layouts: (profile: string) => call<Record<string, string[]>>('GET', `/api/layouts/${encodeURIComponent(profile)}`),
  putLayout: (profile: string, screen: string, ids: string[]) =>
    call<void>('PUT', `/api/layouts/${encodeURIComponent(profile)}/${screen}`, ids),
  deleteLayout: (profile: string, screen: string) =>
    call<void>('DELETE', `/api/layouts/${encodeURIComponent(profile)}/${screen}`),
  windowProfile: (profile: string) => call<void>('POST', '/api/window/profile', { profile }),
  /** Borderless fullscreen for the app window, now and at the next start. */
  windowFullscreen: (fullscreen: boolean) => call<void>('PUT', '/api/window/fullscreen', { fullscreen }),
  /** What closing the app window does, and whether it starts in the tray. */
  windowTray: (change: { on_close?: OnClose; start_minimized?: boolean }) => call<void>('PUT', '/api/window/tray', change),
  /** Keeps the app window in front of all others, or not. */
  windowOnTop: (always_on_top: boolean) => call<void>('PUT', '/api/window/on-top', { always_on_top }),
  /** Whether taps in the fullscreen window take the focus from the game. */
  windowTapFocus: (tap_takes_focus: boolean) => call<void>('PUT', '/api/window/tap-focus', { tap_takes_focus }),
  /** Starts RustyMFD when the user logs in, or not. */
  windowAutostart: (enabled: boolean) => call<void>('PUT', '/api/window/autostart', { enabled }),
  windowAction: (
    action: { action: 'show' | 'hide' | 'quit' | 'asked' } | { action: 'keyboard'; wanted: boolean; on_tap: boolean } | { action: 'awake'; wanted: boolean } | { action: 'labels'; show: string; quit: string },
  ) => call<void>('POST', '/api/window/action', action),
  actions: () => call<ActionsInfo>('GET', '/api/actions'),
  setActions: (enabled: boolean) => call<void>('PUT', '/api/actions', { enabled }),
  trigger: (name: string, holdMs?: number) =>
    call<{ status: TriggerStatus }>('POST', `/api/actions/${encodeURIComponent(name)}`, holdMs ? { hold_ms: holdMs } : {}),
};
