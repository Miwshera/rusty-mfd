// Game actions from touch controls. The server decides what may be triggered (an allowlist, and
// only while actions are switched on); this keeps what the controls show: which actions exist
// now, and the state of each control after a press.
//
// Licence: an action is only ever sent because the player pressed a control (lib/press.ts).
import { api } from './api';
import { controls } from './controls.svelte';
import type { ActionsInfo, TriggerStatus } from './types';

/** How long a switch waits for the game to report its new state. */
const WAIT_MS = 2000;
/** How long a refusal stays visible. */
const REFUSED_MS = 1200;
const HINT_MS = 3500;
const POLL_MS = 5000;

export type ControlState = 'waiting' | 'refused';

class Actions {
  info = $state.raw<ActionsInfo | null>(null);
  /** Controls that wait for the game or were refused, by action name. */
  states = $state<Record<string, ControlState>>({});
  /** One calm line after a refusal: a translation key and its parameters. */
  hint = $state<{ key: string; params?: Record<string, string> } | null>(null);
  #available = $derived(new Map((this.info?.available ?? []).map((a) => [a.name, a])));
  #timer: ReturnType<typeof setTimeout> | undefined;
  #hintTimer: ReturnType<typeof setTimeout> | undefined;
  #started = false;

  /** Controls are shown: switched on, wanted on this device, and the game offers actions. */
  get on(): boolean {
    return controls.shown && !!this.info?.enabled && this.#available.size > 0;
  }

  /** The action can be triggered now (and its control should show). */
  has(name: string): boolean {
    return this.on && this.#available.has(name);
  }

  holdable(name: string): boolean {
    return this.#available.get(name)?.holdable ?? false;
  }

  start() {
    if (this.#started) return;
    this.#started = true;
    void this.refresh();
  }

  async refresh() {
    clearTimeout(this.#timer);
    try {
      this.info = await api.actions();
    } catch {
      /* offline: keep the last answer */
    }
    this.#timer = setTimeout(() => this.refresh(), POLL_MS);
  }

  async setEnabled(enabled: boolean) {
    await api.setActions(enabled);
    await this.refresh();
  }

  /**
   * Sends a pressed action. `watch` reads the state the action changes (a switch): the control
   * waits until it differs, so the lamp shows what the game did, not what we hoped.
   */
  async trigger(name: string, opts: { holdMs?: number; watch?: () => unknown } = {}) {
    if (!this.has(name) || this.states[name] === 'waiting') return;
    const before = opts.watch?.();
    this.states[name] = 'waiting';
    let status: TriggerStatus;
    try {
      status = (await api.trigger(name, opts.holdMs)).status;
    } catch (e) {
      this.#refuse(name, 'actions.refused.error', { message: (e as Error).message });
      return;
    }
    if (status !== 'ok') {
      this.#refuse(name, `actions.refused.${status}`);
      return;
    }
    if (!opts.watch) {
      delete this.states[name];
      return;
    }
    const until = Date.now() + WAIT_MS;
    const poll = () => {
      if (this.states[name] !== 'waiting') return;
      if (opts.watch!() !== before || Date.now() > until) delete this.states[name];
      else setTimeout(poll, 100);
    };
    poll();
  }

  #refuse(name: string, key: string, params?: Record<string, string>) {
    this.states[name] = 'refused';
    setTimeout(() => {
      if (this.states[name] === 'refused') delete this.states[name];
    }, REFUSED_MS);
    this.hint = { key, params };
    clearTimeout(this.#hintTimer);
    this.#hintTimer = setTimeout(() => (this.hint = null), HINT_MS);
  }
}

export const actions = new Actions();
