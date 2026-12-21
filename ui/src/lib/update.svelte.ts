// The updater's status from the server. Polled slowly, and every second while a check, a download
// or an installation runs. "Later" hides the banner until a newer version than the dismissed one
// appears; it is remembered per device.
import { api } from './api';
import type { UpdateStatus } from './types';

const DISMISSED_KEY = 'rusty-mfd.update.dismissed';
const SLOW_MS = 5 * 60_000;
const FAST_MS = 1000;

function readDismissed(): string | null {
  try {
    return localStorage.getItem(DISMISSED_KEY);
  } catch {
    return null;
  }
}

class Updates {
  status = $state<UpdateStatus | null>(null);
  dismissed = $state<string | null>(readDismissed());
  /** The last failed request to the server (not a failed update check: that is in `status`). */
  requestError = $state<string | null>(null);
  /** This device started an installation, so its errors belong in the banner. */
  tried = $state(false);
  #timer: ReturnType<typeof setTimeout> | undefined;
  #started = false;

  get busy(): boolean {
    const k = this.status?.state.kind;
    return k === 'checking' || k === 'downloading' || k === 'installing';
  }

  /** The version the banner offers, or null: a newer version this device has not put off, or
   * one being installed, or whose installation failed. */
  get offer(): string | null {
    const s = this.status;
    if (!s?.latest) return null;
    switch (s.state.kind) {
      case 'available':
        return s.latest === this.dismissed ? null : s.latest;
      case 'downloading':
      case 'installing':
        return s.latest;
      case 'error':
        return this.tried ? s.latest : null;
      default:
        return null;
    }
  }

  start() {
    if (this.#started) return;
    this.#started = true;
    void this.refresh();
  }

  async refresh() {
    clearTimeout(this.#timer);
    try {
      this.status = await api.update();
      this.requestError = null;
    } catch (e) {
      this.requestError = (e as Error).message;
    }
    this.#timer = setTimeout(() => this.refresh(), this.busy ? FAST_MS : SLOW_MS);
  }

  async check() {
    try {
      await api.checkUpdate();
      this.requestError = null;
    } catch (e) {
      this.requestError = (e as Error).message;
    }
    await this.refresh();
  }

  async install() {
    this.tried = true;
    try {
      await api.installUpdate();
      this.requestError = null;
    } catch (e) {
      this.requestError = (e as Error).message;
    }
    await this.refresh();
  }

  async setChecks(enabled: boolean) {
    await api.putConfig({ updates: { check: enabled } });
    await this.refresh();
  }

  later() {
    const v = this.status?.latest;
    if (!v) return;
    this.dismissed = v;
    try {
      localStorage.setItem(DISMISSED_KEY, v);
    } catch {
      /* private mode: forget on reload */
    }
  }
}

export const updates = new Updates();
