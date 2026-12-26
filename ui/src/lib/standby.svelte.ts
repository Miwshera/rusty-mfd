// What the standby screen shows besides the game's state: the weather, RSI's services and the
// RSI Launcher.
// The server asks wttr.in, for all devices together and only while a standby screen (or the
// settings) is open; without a place it asks nobody.

import { api } from './api';
import type { Info, RsiStatus, Weather } from './types';

/** How often to look at the server's report. It asks wttr.in much less often. */
const POLL_MS = 5 * 60_000;
/** While a request is on its way. */
const LOADING_MS = 1500;
/** wttr.in did not answer: the server retries soon, for example while the network comes up. */
const ERROR_MS = 10_000;
/** How often to look at the server's answer about RSI's services; it asks RSI every 5 minutes. */
const RSI_POLL_MS = 60_000;

class Standby {
  info = $state<Info | null>(null);
  weather = $state<Weather | null>(null);
  rsi = $state<RsiStatus | null>(null);
  #rsiTimer: ReturnType<typeof setTimeout> | undefined;
  #rsiAsked = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #watchers = 0;
  #asked = 0;

  /** Keeps the data fresh until the returned function is called. */
  watch(): () => void {
    this.#watchers++;
    void this.load();
    return () => {
      if (--this.#watchers > 0) return;
      clearTimeout(this.#timer);
      clearTimeout(this.#rsiTimer);
    };
  }

  async load(): Promise<void> {
    void this.loadInfo();
    void this.loadRsi();
    await this.#fetch();
  }

  async loadInfo(): Promise<void> {
    try {
      this.info = await api.info();
    } catch {
      /* RustyMFD is not reachable: keep what is known */
    }
  }

  async loadRsi(): Promise<void> {
    const mine = ++this.#rsiAsked;
    clearTimeout(this.#rsiTimer);
    try {
      const rsi = await api.rsiStatus();
      if (mine === this.#rsiAsked) this.rsi = rsi;
    } catch {
      /* RustyMFD is not reachable: the screen says so */
    }
    if (mine !== this.#rsiAsked || this.#watchers === 0) return;
    const pause = this.rsi?.loading ? LOADING_MS : this.rsi?.failed ? ERROR_MS : RSI_POLL_MS;
    this.#rsiTimer = setTimeout(() => void this.loadRsi(), pause);
  }

  #pause(): number {
    if (this.weather?.loading) return LOADING_MS;
    return this.weather?.error === 'unavailable' ? ERROR_MS : POLL_MS;
  }

  async #fetch(): Promise<void> {
    const mine = ++this.#asked;
    clearTimeout(this.#timer);
    try {
      const weather = await api.weather();
      if (mine === this.#asked) this.weather = weather;
    } catch {
      /* RustyMFD is not reachable: keep what is shown */
    }
    // A newer request sets the timer itself.
    if (mine !== this.#asked || this.#watchers === 0) return;
    this.#timer = setTimeout(() => void this.#fetch(), this.#pause());
  }
}

export const standby = new Standby();
