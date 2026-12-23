// Fullscreen for browsers on phones and tablets: hides the address bar. Over plain HTTP, which
// is what other devices use, Android opens home screen shortcuts as ordinary tabs whatever the
// manifest says, so the page offers fullscreen itself.
//
// Browsers allow it only after a tap and end it on every reload. So the choice is kept for this
// device, and the first tap after a reload brings fullscreen back.

import { inAppWindow } from './params';

const KEY = 'rusty-mfd.fullscreen';

class Fullscreen {
  /** The app window has its own fullscreen; iPhones offer none to pages. */
  readonly available = !inAppWindow && document.fullscreenEnabled === true;
  active = $state(document.fullscreenElement !== null);

  start(): void {
    if (!this.available) return;
    document.addEventListener('fullscreenchange', () => {
      this.active = document.fullscreenElement !== null;
      // Left with the back gesture or Esc: do not force it again. Hidden (screen off, another
      // app), the browser may end it by itself: keep the choice.
      if (this.active) localStorage.setItem(KEY, 'on');
      else if (document.visibilityState === 'visible') localStorage.removeItem(KEY);
    });
    addEventListener('click', (e) => {
      const onButton = e.target instanceof Element && e.target.closest('[data-fullscreen]');
      if (!this.active && !onButton && localStorage.getItem(KEY) === 'on') void this.#enter();
    }, { capture: true });
  }

  toggle(): void {
    if (this.active) void document.exitFullscreen();
    else void this.#enter();
  }

  async #enter(): Promise<void> {
    try {
      await document.documentElement.requestFullscreen({ navigationUI: 'hide' });
    } catch {
      /* the browser refused; the page works without */
    }
  }
}

export const fullscreen = new Fullscreen();
