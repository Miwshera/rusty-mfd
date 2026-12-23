// Alarm sounds, generated with WebAudio (no sound files). Browsers start audio only after the
// user touched the page once, so the context resumes on the first pointer or key press.

const KEY = 'rusty-mfd.sound';

class Sound {
  enabled = $state(localStorage.getItem(KEY) !== 'off');
  #ctx: AudioContext | null = null;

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

  /** Tones of `ms` length at the given frequencies, one after another. */
  play(freqs: number[], ms = 140, gap = 70): void {
    // The app sets this while its window is hidden in the tray.
    if (!this.enabled || (window as { rustyMfdHidden?: boolean }).rustyMfdHidden) return;
    const ctx = this.#context();
    if (!ctx) return;
    void ctx.resume();
    let t = ctx.currentTime + 0.02;
    for (const f of freqs) {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'square';
      osc.frequency.value = f;
      gain.gain.setValueAtTime(0, t);
      gain.gain.linearRampToValueAtTime(0.12, t + 0.01);
      gain.gain.setValueAtTime(0.12, t + ms / 1000 - 0.02);
      gain.gain.linearRampToValueAtTime(0, t + ms / 1000);
      osc.connect(gain).connect(ctx.destination);
      osc.start(t);
      osc.stop(t + ms / 1000 + 0.01);
      t += (ms + gap) / 1000;
    }
  }

  warning(): void {
    this.play([660, 880]);
  }

  critical(): void {
    this.play([988, 740, 988, 740], 120, 40);
  }
}

export const sound = new Sound();
