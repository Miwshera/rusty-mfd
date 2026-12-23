// Panel arrangements: the user may swap the panels of a screen. Each screen designs its slots
// (position and size); the arrangement only says which panel sits in which slot. Saved in
// RustyMFD per display profile, so the app window and every device with that profile agree.

import { api } from './api';
import { telemetry } from './telemetry.svelte';
import type { ScreenId } from './nav.svelte';
import type { Snapshot } from './types';

/**
 * The screens whose panels can be arranged; EVA shares the on-foot arrangement. The pilot screen
 * comes in three variants with arrangements of their own (see `pilotVariant`).
 */
export type ArrangeableScreen = 'pilot' | 'ground' | 'seat' | 'on_foot' | 'turret' | 'crew' | 'offline';

/** The pilot screen variants: flying, driving, or a seat without vehicle data. */
export type PilotVariant = 'pilot' | 'ground' | 'seat';

export function pilotVariant(snap: Snapshot | null | undefined): PilotVariant {
  if (!snap?.data.present.vehicle) return 'seat';
  const kind = snap.context.kind === 'pilot' ? snap.context.vehicle : null;
  return kind === 'ground' || kind === 'gravlev' ? 'ground' : 'pilot';
}

export function arrangeable(screen: ScreenId, variant: PilotVariant = 'pilot'): ArrangeableScreen | null {
  switch (screen) {
    case 'pilot':
      return variant;
    case 'on_foot':
    case 'turret':
    case 'crew':
    case 'offline':
      return screen;
    case 'eva':
      return 'on_foot';
    default:
      return null;
  }
}

/**
 * A saved order, fitted to the panels a screen has now: unknown ids drop out, panels the saved
 * order does not know (a newer version, a panel that only shows sometimes) keep their designed
 * place. So a saved arrangement never breaks the screen.
 */
export function fit(saved: string[] | undefined, designed: string[]): string[] {
  if (!saved) return designed;
  const present = new Set(designed);
  const known = saved.filter((id) => present.has(id));
  const knownSet = new Set(known);
  const out = [...known];
  designed.forEach((id, i) => {
    if (!knownSet.has(id)) out.splice(Math.min(i, out.length), 0, id);
  });
  return out;
}

class Layout {
  /** Saved orders of the active profile: screen → panel ids. */
  saved = $state<Record<string, string[]>>({});
  /** Edit mode: panels can be dragged. */
  editing = $state(false);
  #profile: string | null = null;
  #dirty = new Set<string>();

  /** Loads the arrangements of the profile this page renders (once per profile). */
  async load(profile: string) {
    if (profile === this.#profile) return;
    this.#profile = profile;
    try {
      this.saved = await api.layouts(profile);
    } catch {
      this.saved = {};
    }
  }

  order(screen: ArrangeableScreen, designed: string[]): string[] {
    return fit(this.saved[screen], designed);
  }

  /** Swaps two panels of the screen, given the order shown now. */
  swap(screen: ArrangeableScreen, shown: string[], a: number, b: number) {
    if (a === b) return;
    const next = [...shown];
    [next[a], next[b]] = [next[b], next[a]];
    this.saved = { ...this.saved, [screen]: next };
    this.#dirty.add(screen);
  }

  reset(screen: ArrangeableScreen) {
    const { [screen]: _, ...rest } = this.saved;
    this.saved = rest;
    this.#dirty.add(screen);
  }

  /** Leaves edit mode and saves what changed. */
  async done() {
    this.editing = false;
    const profile = this.#profile ?? telemetry.hello?.profile.id;
    if (!profile) return;
    for (const screen of this.#dirty) {
      const ids = this.saved[screen];
      await (ids ? api.putLayout(profile, screen, ids) : api.deleteLayout(profile, screen));
    }
    this.#dirty.clear();
  }
}

export const layout = new Layout();

/**
 * Dragging in edit mode, for one screen. Pointer events, so mouse and touch work alike; a tap
 * on one panel and then another swaps them too. Slots carry `data-slot` with their index.
 */
export class Arranger {
  /** The slot being dragged or picked, and the slot under the pointer. */
  from = $state<number | null>(null);
  over = $state<number | null>(null);
  #moved = false;
  private screen: ArrangeableScreen;
  private shown: () => string[];

  constructor(screen: ArrangeableScreen, shown: () => string[]) {
    this.screen = screen;
    this.shown = shown;
  }

  down = (e: PointerEvent, index: number) => {
    if (!layout.editing || e.button > 0) return;
    e.preventDefault();
    if (this.from !== null && this.from !== index && !this.#moved) {
      // Second tap: swap with the picked panel.
      layout.swap(this.screen, this.shown(), this.from, index);
      this.from = this.over = null;
      return;
    }
    this.from = index;
    this.over = index;
    this.#moved = false;
    const move = (ev: PointerEvent) => {
      this.#moved = true;
      this.over = slotAt(ev.clientX, ev.clientY);
    };
    const up = (ev: PointerEvent) => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      window.removeEventListener('pointercancel', up);
      const target = slotAt(ev.clientX, ev.clientY);
      if (this.#moved && this.from !== null && target !== null && target !== this.from) {
        layout.swap(this.screen, this.shown(), this.from, target);
        this.from = this.over = null;
      } else if (this.#moved) {
        this.from = this.over = null;
      }
      // Without a move it was a tap: the panel stays picked for a second tap.
      this.#moved = false;
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
  };
}

function slotAt(x: number, y: number): number | null {
  const el = document.elementFromPoint(x, y)?.closest('[data-slot]');
  const n = el ? Number((el as HTMLElement).dataset.slot) : NaN;
  return Number.isNaN(n) ? null : n;
}
