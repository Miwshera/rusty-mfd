// What the standby screen shows besides the game's state: the weather and the RSI Launcher.
// The server asks wttr.in, for all devices together and only while a standby screen (or the
// settings) is open; without a place it asks nobody.

import { api } from './api';
import type { Info, Weather } from './types';

/** How often to look at the server's report. It asks wttr.in much less often. */
const POLL_MS = 5 * 60_000;
/** While a request is on its way. */
const LOADING_MS = 1500;
/** wttr.in did not answer: the server retries soon, for example while the network comes up. */
const ERROR_MS = 10_000;

class Standby {
  info = $state<Info | null>(null);
  weather = $state<Weather | null>(null);
  #timer: ReturnType<typeof setTimeout> | undefined;
  #watchers = 0;
  #asked = 0;

  /** Keeps the data fresh until the returned function is called. */
  watch(): () => void {
    this.#watchers++;
    void this.load();
    return () => {
      if (--this.#watchers === 0) clearTimeout(this.#timer);
    };
  }

  async load(): Promise<void> {
    api.info().then((i) => (this.info = i)).catch(() => {});
    await this.#fetch(api.weather);
  }

  refresh(): Promise<void> {
    return this.#fetch(api.refreshWeather);
  }

  #pause(): number {
    if (this.weather?.loading) return LOADING_MS;
    return this.weather?.error === 'unavailable' ? ERROR_MS : POLL_MS;
  }

  async #fetch(ask: () => Promise<Weather>): Promise<void> {
    const mine = ++this.#asked;
    clearTimeout(this.#timer);
    try {
      const weather = await ask();
      if (mine === this.#asked) this.weather = weather;
    } catch {
      /* RustyMFD is not reachable: keep what is shown */
    }
    // A newer request sets the timer itself.
    if (mine !== this.#asked || this.#watchers === 0) return;
    this.#timer = setTimeout(() => void this.#fetch(api.weather), this.#pause());
  }
}

export const standby = new Standby();
