// Small display helpers for values the field catalog does not format.

import type { Snapshot } from './types';

/**
 * Whether there are weapons to show. Some vehicles send a weapons frame without any weapons
 * (the Argo CSV, the C.O. HoverQuad: "0/0 ready"); a panel for those says nothing.
 */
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
