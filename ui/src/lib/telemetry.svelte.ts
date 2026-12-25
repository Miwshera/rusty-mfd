// The WebSocket connection to rusty-mfd and the newest snapshot, as reactive state.

import { reloadIfOutdated } from './fresh';
import { followServer } from './move';
import { inAppWindow, profileParam, rateParam, token, touchDevice } from './params';
import type { FieldDef, Hello, Reading, Snapshot } from './types';

export type LinkState = 'connecting' | 'open' | 'closed' | 'unauthorized';

/** The server is never silent for longer than 5 s (ws.rs). After this long it is gone: a computer
 * that is switched off or asleep closes no connection. */
const SILENCE_MS = 15_000;

export const NO_DATA = '—';

class Telemetry {
  link = $state<LinkState>('connecting');
  hello = $state.raw<Hello | null>(null);
  /** Replaced as a whole on every message: raw state, no deep proxies at 20 Hz. */
  snap = $state.raw<Snapshot | null>(null);
  catalog = $derived(new Map<string, FieldDef>((this.hello?.catalog ?? []).map((d) => [d.id, d])));

  #socket: WebSocket | null = null;
  #retry = 0;

  start(): void {
    if (import.meta.env.MODE === 'demo') {
      void import('./demo').then((demo) => demo.play(this));
      return;
    }
    const q = new URLSearchParams();
    if (profileParam) q.set('profile', profileParam);
    // A phone or tablet fits itself; the default profile is meant for the computer's display.
    else if (touchDevice && !inAppWindow) q.set('fit', 'true');
    if (rateParam) q.set('rate', rateParam);
    if (token) q.set('token', token);
    const proto = location.protocol === 'https:' ? 'wss' : 'ws';
    const url = `${proto}://${location.host}/ws?${q}`;

    this.link = 'connecting';
    const socket = new WebSocket(url);
    this.#socket = socket;
    let greeted = false;
    let heard = Date.now();
    const watch = setInterval(() => {
      if (Date.now() - heard < SILENCE_MS) return;
      socket.close();
      void lost(); // the browser may wait long for the other side to agree
    }, 2000);

    socket.onmessage = (ev) => {
      heard = Date.now();
      const msg = JSON.parse(ev.data);
      if (msg.type === 'hello') {
        greeted = true;
        if (this.hello) void reloadIfOutdated(); // not the first connection of this page
        this.#retry = 0;
        this.hello = msg as Hello;
        this.link = 'open';
      } else if (msg.type === 'snapshot') {
        this.snap = msg as Snapshot;
      } else if (msg.type === 'moved') {
        followServer(msg.from, msg.port);
      }
    };
    const lost = async () => {
      clearInterval(watch);
      if (this.#socket !== socket) return;
      this.#socket = null;
      this.link = 'closed';
      if (!greeted && (await this.#unauthorized())) {
        this.link = 'unauthorized';
        return; // a reload with the right token is needed
      }
      const delay = Math.min(500 * 2 ** this.#retry++, 5000);
      setTimeout(() => this.start(), delay);
    };
    socket.onclose = lost;
  }

  /** A failed upgrade hides its status; ask the API instead. */
  async #unauthorized(): Promise<boolean> {
    try {
      const res = await fetch('/api/info', {
        headers: token ? { Authorization: `Bearer ${token}` } : {},
      });
      return res.status === 401;
    } catch {
      return false;
    }
  }

  /** The reading of a catalog field, or `undefined` if the frame has no data for it. */
  field(id: string): Reading | undefined {
    return this.snap?.fields[id];
  }

  /** The catalog text of a field, or `—`. */
  text(id: string): string {
    return this.snap?.fields[id]?.text ?? NO_DATA;
  }

  def(id: string): FieldDef | undefined {
    return this.catalog.get(id);
  }
}

export const telemetry = new Telemetry();
