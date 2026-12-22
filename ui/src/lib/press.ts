// A deliberate press: the control acts when the finger (or mouse button) comes up on the same
// control. On touch the finger must have rested a short moment first, so brushing past on the
// way to a neighbour does nothing. Sliding off cancels. Never acts in arrange mode.
//
// For holdable actions (radar ping, scan) `onpress` gets how long the control was held.
import type { Attachment } from 'svelte/attachments';
import { layout } from './layout.svelte';

/** On touch, shorter contacts are slips, not presses. */
const MIN_TOUCH_MS = 80;

export interface PressOptions {
  onpress: (heldMs: number) => void;
  disabled?: boolean;
}

/** Attach with `{@attach press({ onpress })}`. */
export function press(opts: PressOptions): Attachment<HTMLElement> {
  return (node) => {
    let down: { id: number; at: number; touch: boolean } | null = null;

    const cancel = () => {
      down = null;
      delete node.dataset.pressed;
    };
    const onDown = (e: PointerEvent) => {
      if (opts.disabled || layout.editing || e.button > 0) return;
      down = { id: e.pointerId, at: performance.now(), touch: e.pointerType === 'touch' };
      node.dataset.pressed = '';
      // Touch captures the pointer implicitly: release it, so sliding off is noticed.
      if (down.touch && node.hasPointerCapture?.(e.pointerId)) node.releasePointerCapture(e.pointerId);
    };
    const onUp = (e: PointerEvent) => {
      if (!down || e.pointerId !== down.id) return;
      const held = performance.now() - down.at;
      const touch = down.touch;
      cancel();
      if (opts.disabled || layout.editing) return;
      if (touch && held < MIN_TOUCH_MS) return;
      opts.onpress(Math.round(held));
    };
    // Keyboard (Enter/Space on a focused control) arrives as a click without a pointer.
    const onClick = (e: MouseEvent) => {
      if (e.detail === 0 && !opts.disabled && !layout.editing) opts.onpress(0);
    };

    node.addEventListener('pointerdown', onDown);
    node.addEventListener('pointerup', onUp);
    node.addEventListener('pointerleave', cancel);
    node.addEventListener('pointercancel', cancel);
    node.addEventListener('click', onClick);
    return () => {
      node.removeEventListener('pointerdown', onDown);
      node.removeEventListener('pointerup', onUp);
      node.removeEventListener('pointerleave', cancel);
      node.removeEventListener('pointercancel', cancel);
      node.removeEventListener('click', onClick);
    };
  };
}
