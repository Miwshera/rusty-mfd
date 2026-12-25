import assert from 'node:assert/strict';
import { test } from 'node:test';
import { shortSpeed } from './format.ts';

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
