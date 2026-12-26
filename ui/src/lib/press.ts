// A deliberate press: the control acts when the finger (or mouse button) comes up on the control
// it went down on, however short the tap was. A little slip over the edge still counts; sliding
// further off cancels. Never acts in arrange mode.
//
// For holdable actions (radar ping, scan) `onpress` gets how long the control was held.
import type { Attachment } from 'svelte/attachments';
import { layout } from './layout.svelte';

/** How far (CSS px) the pointer may leave the control: a fingertip rolls when it lifts. */
const SLIP_PX = 12;

function slippedOff(node: HTMLElement, e: PointerEvent): boolean {
  const r = node.getBoundingClientRect();
  return (
    e.clientX < r.left - SLIP_PX ||
    e.clientX > r.right + SLIP_PX ||
    e.clientY < r.top - SLIP_PX ||
    e.clientY > r.bottom + SLIP_PX
  );
}

export interface PressOptions {
  onpress: (heldMs: number) => void;
  disabled?: boolean;
}

/**
 * After a tap the browser sends a click to whatever lies under the finger by then: a dialog that
 * the press just opened (it closed again at once), or a control of the next screen. No control gets
 * that click; the listeners on the window (fullscreen, awake) still do, they wait for it.
 */
function swallowClick(): void {
  const swallow = (e: MouseEvent) => {
    if (e.detail === 0) return;
    e.stopPropagation();
    e.preventDefault();
    done();
  };
  const done = () => {
    removeEventListener('click', swallow, true);
    removeEventListener('pointerdown', done, true);
  };
  addEventListener('click', swallow, true);
  // No click came (the control is gone, or the finger slipped): the next touch is a new one.
  addEventListener('pointerdown', done, true);
}

/** Attach with `{@attach press({ onpress })}`. */
export function press(opts: PressOptions): Attachment<HTMLElement> {
  return (node) => {
    let down: { id: number; at: number } | null = null;

    const cancel = () => {
      down = null;
      delete node.dataset.pressed;
    };
    const onDown = (e: PointerEvent) => {
      if (opts.disabled || layout.editing || e.button > 0) return;
      down = { id: e.pointerId, at: e.timeStamp };
      node.dataset.pressed = '';
      // Keep getting the pointer's events beyond the edge, to measure how far it slipped.
      node.setPointerCapture(e.pointerId);
    };
    const onMove = (e: PointerEvent) => {
      if (down?.id === e.pointerId && slippedOff(node, e)) cancel();
    };
    const onEnd = (e: PointerEvent) => {
      if (down?.id === e.pointerId) cancel();
    };
    const onUp = (e: PointerEvent) => {
      if (!down || e.pointerId !== down.id) return;
      const held = e.timeStamp - down.at;
      cancel();
      if (opts.disabled || layout.editing || slippedOff(node, e)) return;
      swallowClick();
      opts.onpress(Math.round(held));
    };
    // Keyboard (Enter/Space on a focused control) arrives as a click without a pointer.
    const onClick = (e: MouseEvent) => {
      if (e.detail === 0 && !opts.disabled && !layout.editing) opts.onpress(0);
    };

    node.addEventListener('pointerdown', onDown);
    node.addEventListener('pointerup', onUp);
    node.addEventListener('pointermove', onMove);
    node.addEventListener('pointercancel', onEnd);
    node.addEventListener('lostpointercapture', onEnd);
    node.addEventListener('click', onClick);
    return () => {
      node.removeEventListener('pointerdown', onDown);
      node.removeEventListener('pointerup', onUp);
      node.removeEventListener('pointermove', onMove);
      node.removeEventListener('pointercancel', onEnd);
      node.removeEventListener('lostpointercapture', onEnd);
      node.removeEventListener('click', onClick);
    };
  };
}
