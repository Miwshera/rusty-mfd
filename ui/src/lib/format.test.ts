import assert from 'node:assert/strict';
import { test } from 'node:test';
import { degrees, heading, shortSpeed } from './format.ts';
import type { Snapshot } from './types';

const speed = (value: number, unit = 'km/h') => shortSpeed({ text: `${value.toFixed(1)} ${unit}`, value });

test('speeds keep their full number until it gets too long', () => {
  assert.equal(speed(356.4), null);
  assert.equal(speed(99_999), null);
  assert.equal(shortSpeed(undefined), null);
  assert.equal(shortSpeed({ text: '—' }), null);
});

test('speeds of a quantum jump are short', () => {
  assert.equal(speed(517_962_988.8), '518.0M km/h');
  assert.equal(speed(143_878_608, 'm/s'), '143.9M m/s');
  assert.equal(speed(250_000), '250.0K km/h');
  assert.equal(speed(999_960), '1.0M km/h');
});

test('the heading reads in three digits', () => {
  assert.equal(degrees(0), '000°');
  assert.equal(degrees(7), '007°');
  assert.equal(degrees(327.6), '328°');
  assert.equal(degrees(359.6), '000°');
  assert.equal(degrees(undefined), '—');
});

test('without a planet below there is no heading', () => {
  const snap = (fields: object) => ({ fields }) as unknown as Snapshot;
  assert.equal(heading(snap({ heading: { text: '', value: 90 }, radar_alt: { text: '', value: 1200 } })), 90);
  assert.equal(heading(snap({ heading: { text: '', value: 90 } })), undefined);
  assert.equal(heading(null), undefined);
});
