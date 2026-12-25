// Alarm sounds: two short files by Kenney (CC0, see NOTICE), as WAV, which every browser reads.
// Browsers start audio only after the user touched the page once, so the context resumes on the
// first pointer or key press.
import alarm from '../assets/sounds/alarm.wav';
import warning from '../assets/sounds/warning.wav';

const KEY = 'rusty-mfd.sound';
/** An alarm that could not start within this time is dropped. */
const MAX_LATE_MS = 1000;

type Name = 'warning' | 'alarm';

/** Loaded with the page, so that an alarm needs no connection. */
const load = async (url: string): Promise<ArrayBuffer | null> => {
  try {
    const res = await fetch(url);
    return res.ok ? await res.arrayBuffer() : null;
  } catch {
    return null;
  }
};

class Sound {
  enabled = $state(localStorage.getItem(KEY) !== 'off');
  #ctx: AudioContext | null = null;
  #files: Record<Name, Promise<ArrayBuffer | null>> = { warning: load(warning), alarm: load(alarm) };
  #buffers: Partial<Record<Name, Promise<AudioBuffer | null>>> = {};

  constructor() {
    const unlock = () => void this.#context()?.resume();
    window.addEventListener('pointerdown', unlock);
    window.addEventListener('keydown', unlock);
  }

  set(on: boolean): void {
    this.enabled = on;
    localStorage.setItem(KEY, on ? 'on' : 'off');
  }

  #context(): AudioContext | null {
    try {
      this.#ctx ??= new AudioContext();
    } catch {
      return null;
    }
    return this.#ctx;
  }

  #buffer(name: Name): Promise<AudioBuffer | null> {
    const ctx = this.#context();
    if (!ctx) return Promise.resolve(null);
    // decodeAudioData takes the bytes away, so it gets a copy.
    return (this.#buffers[name] ??= this.#files[name].then((bytes) => bytes && ctx.decodeAudioData(bytes.slice(0))).catch(() => null));
  }

  async #play(name: Name): Promise<void> {
    // The app sets this while its window is hidden in the tray.
    if (!this.enabled || (window as { rustyMfdHidden?: boolean }).rustyMfdHidden) return;
    const ctx = this.#context();
    if (!ctx) return;
    const asked = performance.now();
    const [buffer] = await Promise.all([this.#buffer(name), ctx.resume()]);
    // Before the first touch the browser holds everything back; what is old by then stays silent,
    // or all missed alarms would sound at once.
    if (!buffer || performance.now() - asked > MAX_LATE_MS) return;
    const source = ctx.createBufferSource();
    source.buffer = buffer;
    source.connect(ctx.destination);
    source.start();
  }

  warning(): void {
    void this.#play('warning');
  }

  critical(): void {
    void this.#play('alarm');
  }
}

export const sound = new Sound();
