import assert from 'node:assert/strict';
import { test } from 'node:test';
import { kindOf } from './kind.ts';

/** The rule of `layoutFor` (profile.svelte.ts), which cannot be loaded outside a browser. */
const layout = (w: number, h: number) => {
  const r = w / h;
  return r < 0.95 ? 'portrait' : r >= 2.6 ? 'bar' : r >= 1.7 ? 'wide' : 'standard';
};
const kind = (w: number, h: number, touch: boolean) => kindOf(w, h, touch, layout(w, h));

test('phones and 7" displays, both ways up', () => {
  for (const [w, h] of [[360, 640], [390, 844], [412, 915], [430, 932], [480, 800]]) {
    assert.equal(kind(w, h, true), 'phone', `${w}x${h}`);
    assert.equal(kind(h, w, true), 'phone', `${h}x${w}`);
  }
  // On its side with the browser's bars, flatter than 2.6:1.
  assert.equal(kind(915, 330, true), 'phone');
});

test('tablets, both ways up', () => {
  for (const [w, h] of [[744, 1133], [800, 1280], [820, 1180], [1024, 1366]]) {
    assert.equal(kind(w, h, true), 'tablet', `${w}x${h}`);
    assert.equal(kind(h, w, true), 'tablet', `${h}x${w}`);
  }
});

test('bars and strips, whether they have touch or not', () => {
  assert.equal(kind(2560, 720, true), 'bar');
  assert.equal(kind(2560, 720, false), 'bar');
  assert.equal(kind(1920, 480, false), 'strip');
  assert.equal(kind(1920, 480, true), 'strip');
});

test('monitors and small windows on them', () => {
  for (const [w, h] of [[1920, 1080], [2560, 1440], [3440, 1440], [800, 600], [500, 900]]) {
    assert.equal(kind(w, h, false), 'monitor', `${w}x${h}`);
  }
});
