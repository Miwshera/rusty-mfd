// Keeps the screen on while the game sends data: of a phone or tablet, and of the computer with
// RustyMFD's own window (a second computer gets no input while its user plays).
//
// Browsers offer a wake lock only to secure pages, and other devices reach RustyMFD over plain
// HTTP. Chrome also keeps the screen on while a page plays a video stream, even a silent one, so
// a tiny stream from a canvas does it there. Safari counts only videos with sound: on iPhones
// and iPads the automatic lock has to be changed in the system's settings (`unsupported`).

import { api } from './api';
import { inAppWindow, touchDevice } from './params';

const KEY = 'rusty-mfd.awake';
/** iPads call themselves Macs, but no Mac has a touch screen. */
const apple = /iPhone|iPad|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);

class Awake {
  /** A browser on a computer leaves this to the computer's energy settings. */
  readonly available = inAppWindow || touchDevice;
  readonly unsupported = apple && !('wakeLock' in navigator);
  /** Off until chosen in the app window: the computer does not lock itself meanwhile. */
  setting = $state((localStorage.getItem(KEY) ?? (inAppWindow ? 'off' : 'on')) === 'on');
  #wanted: boolean | null = null;
  #lock: WakeLockSentinel | null = null;
  #video: HTMLVideoElement | null = null;
  #timer: ReturnType<typeof setInterval> | undefined;

  constructor() {
    // The browser drops both when the page is hidden, and may wait for a first tap.
    const again = () => {
      if (!inAppWindow && this.#wanted && document.visibilityState === 'visible') void this.#hold();
    };
    document.addEventListener('visibilitychange', again);
    addEventListener('click', again, { capture: true });
  }

  set(on: boolean): void {
    this.setting = on;
    localStorage.setItem(KEY, on ? 'on' : 'off');
  }

  want(on: boolean): void {
    if (on === this.#wanted) return;
    this.#wanted = on;
    // The program does it for its own window, also after this page was loaded anew.
    if (inAppWindow) {
      api.windowAction({ action: 'awake', wanted: on }).catch(() => {});
      return;
    }
    if (on) void this.#hold();
    else this.#release();
  }

  async #hold(): Promise<void> {
    if ('wakeLock' in navigator) {
      if (this.#lock && !this.#lock.released) return;
      try {
        const lock = await navigator.wakeLock.request('screen');
        if (this.#wanted) this.#lock = lock;
        else void lock.release();
      } catch {
        /* battery saver, or hidden meanwhile: the next tap tries again */
      }
      return;
    }
    if (this.unsupported) return;
    try {
      this.#video ??= this.#stream();
      if (this.#video.paused) await this.#video.play();
    } catch {
      /* not before a tap */
    }
  }

  #stream(): HTMLVideoElement {
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 2;
    const pen = canvas.getContext('2d')!;
    let odd = false;
    const draw = () => {
      odd = !odd;
      pen.fillStyle = odd ? '#000' : '#010101';
      pen.fillRect(0, 0, 2, 2);
    };
    draw();
    // A new picture now and then, else the stream never starts.
    this.#timer = setInterval(draw, 1000);
    const video = document.createElement('video');
    video.muted = true;
    video.playsInline = true;
    video.srcObject = canvas.captureStream(1);
    video.setAttribute('aria-hidden', 'true');
    video.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;pointer-events:none';
    document.body.append(video);
    return video;
  }

  #release(): void {
    void this.#lock?.release();
    this.#lock = null;
    clearInterval(this.#timer);
    this.#video?.remove();
    this.#video = null;
  }
}

export const awake = new Awake();
