// Small display helpers for values the field catalog does not format.

import type { Reading, Snapshot } from './types';

/**
 * Whether there are weapons to show. Some vehicles send a weapons frame without any weapons
 * (the Argo CSV, the C.O. HoverQuad: "0/0 ready"); a panel for those says nothing.
 */
/** A planet below: the game measures a radar altitude. Without one (open space, Arena Commander)
 * the heading and the climb rate keep a stale value, so they are not shown. */
export function planetBelow(snap: Snapshot | null | undefined): boolean {
  const v = snap?.fields.radar_alt?.value;
  return v !== undefined && Number.isFinite(v);
}

/** The heading in degrees, while there is a planet below. */
export function heading(snap: Snapshot | null | undefined): number | undefined {
  const v = snap?.fields.heading?.value;
  return planetBelow(snap) && v !== undefined && Number.isFinite(v) ? v : undefined;
}

/** Aviation style: three digits, whole degrees ("007°"). */
export function degrees(v: number | undefined): string {
  return v === undefined ? '—' : `${String(((Math.round(v) % 360) + 360) % 360).padStart(3, '0')}°`;
}

/** The game mode as words when the location is unknown, e.g. "EA_PirateSwarm" → "Pirate Swarm"
 * (Arena Commander and Star Marine name their modes with `EA_`). */
export function arenaMode(snap: Snapshot | null | undefined): string | null {
  const m = /^EA_(.+)$/.exec(snap?.data.game?.game_mode ?? '');
  return m ? m[1].replaceAll('_', ' ').replace(/([a-z])([A-Z])/g, '$1 $2') : null;
}

export function hasWeapons(snap: Snapshot | null | undefined): boolean {
  return !!snap?.data.present.weapons && (snap.data.weapons?.groups.length ?? 0) > 0;
}

/** Seconds as m:ss, or h:mm:ss from an hour. */
export function duration(seconds: number | undefined): string {
  if (seconds === undefined || !Number.isFinite(seconds)) return '—';
  const s = Math.max(0, Math.ceil(seconds));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const ss = String(s % 60).padStart(2, '0');
  return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${ss}` : `${m}:${ss}`;
}

/** Large amounts short, with at most two decimals: "8.13M". Rounded down, so it never promises more
 * than there is. Below 100,000 the full number fits: `null`. */
export function shortAmount(n: number | undefined): string | null {
  if (n === undefined || !Number.isFinite(n) || n < 1e5) return null;
  const [size, suffix] = n >= 1e9 ? [1e9, 'B'] : n >= 1e6 ? [1e6, 'M'] : [1e3, 'K'];
  return `${Math.floor(n / (size / 100)) / 100}${suffix}`;
}

/** Speeds of a quantum jump short, with one decimal: "518.0M km/h". They have nine digits, more than
 * the displays have room for. Below 100,000 the catalog's text fits and stays: `null`. */
export function shortSpeed(r: Reading | undefined): string | null {
  const n = r?.value;
  if (n === undefined || !Number.isFinite(n) || n < 1e5) return null;
  // By what is shown: 999,960 would read "1000.0K".
  const [size, suffix] = n >= 999_950 ? [1e6, 'M'] : [1e3, 'K'];
  const unit = r!.text.split(' ')[1];
  return `${(n / size).toFixed(1)}${suffix}${unit ? ` ${unit}` : ''}`;
}

/** The radar altitude in kilometres from 10,000 m on: "80.4 km". Orison's landing pads alone are 80 km
 * up. Below, the catalog's text in metres stays: `null`. */
export function shortAltitude(r: Reading | undefined): string | null {
  const n = r?.value;
  // By what is shown: 9,999.96 would read "10000.0 m".
  if (n === undefined || !Number.isFinite(n) || n < 9_999.95) return null;
  return `${(n / 1e3).toFixed(1)} km`;
}

/** Metres in the units of the in-game HUD. */
export function distance(m: number | undefined): string {
  if (m === undefined || !Number.isFinite(m)) return '—';
  const v = Math.max(0, m);
  if (v < 1e3) return `${Math.round(v)} m`;
  if (v < 1e6) return `${(v / 1e3).toFixed(1)} km`;
  if (v < 1e9) return `${(v / 1e6).toFixed(2)} Mm`;
  return `${(v / 1e9).toFixed(2)} Gm`;
}

/** A seat as "Anvil Ballista · Gunner", from the parsed name if there is one. */
export function seatTitle(
  actor: { seat_name: string; seat?: { vehicle: string; position: string } } | undefined,
  fallback: string,
): string {
  if (actor?.seat) return [actor.seat.vehicle, actor.seat.position].filter(Boolean).join(' · ');
  return actor?.seat_name || fallback;
}

export function percent(ratio: number | undefined): string {
  return ratio === undefined || !Number.isFinite(ratio) ? '—' : `${Math.round(ratio * 100)}%`;
}

export function clamp01(v: number | undefined): number {
  return v === undefined || !Number.isFinite(v) ? 0 : Math.min(1, Math.max(0, v));
}

/** The time of day as this device writes it, with 12 or 24 hours. */
export function clockTime(date: Date): string {
  return new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit' }).format(date);
}
