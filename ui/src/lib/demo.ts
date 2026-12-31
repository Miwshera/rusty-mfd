// The demo on the website: this UI without RustyMFD behind it. Only `npm run build:demo` contains
// this file; telemetry.svelte.ts and api.ts load it instead of asking a server.
//
// It plays one round of generated telemetry (demo.json, see mfd-core/examples/demo_data.rs), then a
// few seconds of standby, and starts again. Nothing leaves the page.
//
// `?device=phone` draws the canvas of that device, so that a computer shows what a phone shows;
// without it the demo fits itself to the device it runs on.

import { EMOTES, MODES, SWITCHES } from './actionlists';
import { i18n } from './i18n/index.svelte';
import { layoutFor } from './profile.svelte';
import type { ActionsInfo, DisplayProfile, Hello, Info, ProfileEntry, Reading, RsiStatus, Snapshot, Units, UpdateStatus, Weather } from './types';

interface DemoData {
  version: string;
  step_ms: number;
  catalog: Hello['catalog'];
  profiles: ProfileEntry[];
  actions: ActionsInfo['available'];
  /** The first step is a whole snapshot, the others what changed since; `null`: gone. */
  steps: Record<string, unknown>[];
}

/** What the demo needs of `telemetry`. */
interface Player {
  link: string;
  hello: Hello | null;
  snap: Snapshot | null;
}

const STANDBY_MS = 10_000;

/** The canvas of a device: width, height, touch. */
const DEVICES: Record<string, [number, number, boolean]> = {
  phone: [390, 844, true],
  'phone-side': [844, 390, true],
  tablet: [1180, 820, true],
  'tablet-upright': [820, 1180, true],
  monitor: [1920, 1080, false],
  bar: [2560, 720, true],
  strip: [1920, 480, false],
};

/** The situations of the website's buttons. A press jumps to the first step of one. */
const SITUATIONS: Record<string, (s: Snapshot) => boolean> = {
  on_foot: (s) => s.context.kind === 'on_foot',
  driving: (s) => s.context.kind === 'pilot' && s.context.vehicle === 'ground',
  flight: (s) => s.context.kind === 'pilot' && s.context.vehicle !== 'ground' && !s.sub.quantum,
  quantum: (s) => s.sub.quantum === 'traveling',
  turret: (s) => s.context.kind === 'turret',
  mining: (s) => s.context.kind === 'crew',
};

/** The button that stands for a step: a spacewalk is on foot, spool and cooldown are quantum. */
function situationOf(s: Snapshot): string {
  if (s.context.kind === 'offline') return 'standby';
  if (s.sub.quantum) return 'quantum';
  return Object.keys(SITUATIONS).find((name) => SITUATIONS[name](s)) ?? 'on_foot';
}

const NOT_HERE: Record<string, string> = {
  en: 'Not part of the demo',
  de: 'In der Demo nicht enthalten',
  es: 'No está incluido en la demo',
  fr: 'Non inclus dans la démo',
  pl: 'Niedostępne w wersji demo',
};

const query = new URLSearchParams(location.search);
const data: Promise<DemoData> = fetch('demo.json').then((r) => {
  if (!r.ok) throw new Error(`demo.json: ${r.status}`);
  return r.json();
});

let units: Units = { speed: 'kmh', temperature: 'celsius' };
let actionsOn = true;
let favourites: string[] | null = null;
let rsiShown = true;
let place = 'Berlin';
const layouts: Record<string, Record<string, string[]>> = {};
/** Lamps and seat modes the visitor switched, on top of the generated values. */
let switched: Record<string, boolean> = {};
/** The same for what the game reports in words. */
let worded: Record<string, string> = {};
/** Their words, in the order a press goes through them. */
const WORDS: Record<string, string[]> = { gear: ['RETRACTED', 'DEPLOYED'], master_mode: ['NAVIGATION', 'SCM'] };
/** The seat modes that a pilot's button goes through. */
const PILOT_MODES = ['FLIGHT', 'COMBAT', 'SCANNING', 'QUANTUM_NAVIGATION'];
let seatMode: { mode: string; during: string } | null = null;

function profile(d: DemoData): DisplayProfile {
  const named = d.profiles.find((p) => p.id === query.get('profile'));
  if (named) return named;
  const device = DEVICES[query.get('device') ?? ''];
  if (device) {
    const [width, height, touch] = device;
    return { id: 'demo', name: 'Demo', width, height, touch, layout: layoutFor(width, height), density: touch ? 'comfortable' : height < 600 ? 'compact' : 'normal' };
  }
  return d.profiles.find((p) => p.id === 'fit-window')!;
}

type Tree = Record<string, unknown>;
const isTree = (v: unknown): v is Tree => typeof v === 'object' && v !== null && !Array.isArray(v);

/** `old` with the changes of a step. Untouched parts are shared, as the UI never writes to them. */
function merge(old: unknown, change: unknown): unknown {
  if (!isTree(change)) return change;
  const next: Tree = isTree(old) ? { ...old } : {};
  for (const [key, value] of Object.entries(change)) {
    if (value === null) delete next[key];
    else next[key] = merge(next[key], value);
  }
  return next;
}

/** The same conversions as the server's (mfd-core units.rs). */
function inUnits(fields: Snapshot['fields']): void {
  const convert = (id: string, f: (v: number) => number, unit: string) => {
    const r = fields[id];
    if (r?.value === undefined) return;
    const value = f(r.value);
    fields[id] = { ...r, value, max: r.max === undefined ? undefined : f(r.max), text: `${value.toFixed(1)}${unit}` };
  };
  if (units.speed === 'mph') convert('speed', (v) => v / 1.609344, ' mph');
  if (units.speed === 'ms') convert('speed', (v) => v / 3.6, ' m/s');
  if (units.temperature === 'fahrenheit') for (const id of ['ext_temp', 'body_temp']) convert(id, (c) => (c * 9) / 5 + 32, '°F');
}

/** What the visitor sees: the generated snapshot with their units and switches. */
function shown(snap: Snapshot): Snapshot {
  const fields: Record<string, Reading> = { ...snap.fields };
  for (const [id, on] of Object.entries(switched)) {
    const r = fields[id];
    if (r?.on === undefined) continue;
    fields[id] = { ...r, on, text: on ? 'ON' : 'OFF' };
  }
  for (const [id, text] of Object.entries(worded)) if (fields[id]) fields[id] = { ...fields[id], text, state: text };
  inUnits(fields);
  const situation = snap.context.kind;
  if (seatMode && seatMode.during !== situation) seatMode = null;
  const sub = { ...snap.sub };
  if (seatMode) sub.operator_mode = seatMode.mode;
  // As in mfd-core: in SCM only a running jump shows the quantum view.
  if (fields.master_mode?.text === 'SCM' && sub.quantum !== 'traveling') sub.quantum = null;
  return { ...snap, fields, sub };
}

const standby = (): Snapshot =>
  ({ seq: 0, status: { state: 'offline' }, context: { kind: 'offline' }, sub: { menu_open: false }, fields: {}, data: { events: [], present: {} }, alerts: [] }) as unknown as Snapshot;

let current: Snapshot | null = null;
let show: () => void = () => {};

export async function play(to: Player): Promise<void> {
  const d = await data;
  const round: Snapshot[] = [];
  let state: unknown = {};
  for (const step of d.steps) round.push((state = merge(state, step)) as Snapshot);
  const pause = Math.ceil(STANDBY_MS / d.step_ms);
  const find = (name: string) => (name === 'standby' ? round.length : round.findIndex(SITUATIONS[name] ?? (() => false)));

  to.hello = { type: 'hello', version: d.version, mode: { kind: 'mock', name: 'demo' }, profile: profile(d), catalog: d.catalog };
  to.link = 'open';
  let at = Math.max(0, find(query.get('at') ?? 'on_foot'));
  let told = '';
  show = () => {
    current = round[at] ?? standby();
    to.snap = shown(current);
    // The website marks the button of the situation.
    const situation = situationOf(current);
    if (situation !== told && window.parent !== window) window.parent.postMessage({ situation }, location.origin);
    told = situation;
  };
  show();
  setInterval(() => {
    at = (at + 1) % (round.length + pause);
    if (at === 0) {
      // Without the game's menu and loading screen, which no button stands for.
      at = Math.max(0, find('on_foot'));
      switched = {};
      worded = {};
      seatMode = null;
    }
    show();
  }, d.step_ms);
  // The website around the demo.
  window.addEventListener('message', (e) => {
    if (e.origin !== location.origin || typeof e.data?.at !== 'string') return;
    const next = find(e.data.at);
    if (next < 0) return;
    at = next;
    show();
  });
}

/** Switches what the game would switch, so that the controls answer. */
function trigger(name: string): void {
  const next = (list: string[], now: string | undefined) => list[(list.indexOf(now ?? '') + 1) % list.length];
  const lamp = Object.entries(SWITCHES).find(([, action]) => [action].flat().includes(name))?.[0];
  const reading = lamp ? current?.fields[lamp] : undefined;
  if (lamp && reading?.on !== undefined) switched[lamp] = !(switched[lamp] ?? reading.on);
  const word = name === 'v_master_mode_cycle' ? 'master_mode' : lamp;
  if (word && WORDS[word]) worded[word] = next(WORDS[word], worded[word] ?? current?.fields[word]?.text);
  const mode = name === 'v_operator_mode_cycle_forward'
    ? next(PILOT_MODES, seatMode?.mode ?? current?.sub.operator_mode ?? undefined)
    : MODES.find((m) => m.name === name)?.mode;
  if (mode && current) seatMode = { mode, during: current.context.kind };
  show();
}

const rsi = (): RsiStatus => ({
  show: rsiShown,
  loading: false,
  failed: false,
  report: { services: ['Platform', 'Persistent Universe', 'Arena Commander'].map((name) => ({ name, level: 'operational' as const })), issues: [] },
});

function weather(): Weather {
  const f = units.temperature === 'fahrenheit';
  const deg = (c: number) => Math.round(f ? (c * 9) / 5 + 32 : c);
  const wind = units.speed === 'mph' ? [9, 'mph'] as const : units.speed === 'ms' ? [4, 'm/s'] as const : [14, 'km/h'] as const;
  return {
    location: place, loading: false, temp_unit: f ? '°F' : '°C', updated: Math.floor(Date.now() / 1000), error: null,
    report: place
      ? {
          place: 'Berlin', condition: 'partly_cloudy', temp: deg(18), feels: deg(17), wind: wind[0], wind_unit: wind[1], wind_dir: 'NW',
          humidity: 61, pressure: 1016, precip: 0, sunrise: '06:12', sunset: '20:04',
          today: { condition: 'partly_cloudy', max: deg(21), min: deg(11) },
          tonight: { condition: 'clear', temp: deg(12) },
          tomorrow: { condition: 'light_rain', max: deg(17), min: deg(10) },
        }
      : null,
  };
}

/** The address behind the QR code: this demo, fitted to the phone that scans it. */
const phoneUrl = (): string => new URL(`../${i18n.locale.id === 'en' ? '' : `${i18n.locale.id}/`}try.html?at=standby`, location.href).href;

const info = (d: DemoData): Info => ({
  version: d.version,
  mode: { kind: 'live' },
  game_addr: '127.0.0.1:2942',
  active_addr: '127.0.0.1:2942',
  has_passphrase: true,
  profile: 'fit-window',
  units,
  server: { bind: '127.0.0.1', port: 2943, token: 'demo', lan_urls: [phoneUrl()], remote: true, can_change: false },
  launcher: { found: true, can_change: false, default: true },
});

/** Answers what the UI would ask RustyMFD. What needs a computer behind it is refused in words. */
export async function answer(method: string, path: string, body?: unknown): Promise<unknown> {
  const d = await data;
  const [, , what, a, b] = path.split('/').map(decodeURIComponent);
  const asked = `${method} ${what}`;
  switch (asked) {
    case 'GET info': return info(d);
    case 'GET profiles': return d.profiles;
    case 'GET rsi-status': return rsi();
    case 'GET weather': return weather();
    case 'GET update':
      return { current: d.version, release_url: 'https://github.com/Miwshera/rusty-mfd/releases', install: 'unmanaged', can_install: false, checks_enabled: false, state: { kind: 'idle' } } satisfies UpdateStatus;
    case 'GET actions':
      return { enabled: actionsOn, can_enable: true, game: true, available: d.actions, emote_favourites: favourites } satisfies ActionsInfo;
    case 'PUT actions':
      actionsOn = (body as { enabled: boolean }).enabled;
      return;
    case 'POST actions':
      trigger(a);
      return { status: 'ok' };
    case 'GET layouts': return layouts[a] ?? {};
    case 'PUT layouts':
      (layouts[a] ??= {})[b] = body as string[];
      return;
    case 'DELETE layouts':
      delete layouts[a]?.[b];
      return;
    case 'PUT config': {
      const c = body as { units?: Units; emotes?: { favourites: string[] | null }; rsi_status?: { show: boolean }; weather?: { location: string } };
      if (c.units) units = c.units;
      else if (c.emotes) favourites = c.emotes.favourites?.filter((e) => EMOTES.includes(e)) ?? null;
      else if (c.rsi_status) rsiShown = c.rsi_status.show;
      else if (c.weather && !c.weather.location) place = '';
      else break;
      show();
      return;
    }
  }
  throw new Error(NOT_HERE[i18n.locale.id] ?? NOT_HERE.en);
}
