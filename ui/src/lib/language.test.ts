import assert from 'node:assert/strict';
import { test } from 'node:test';
import { preferredLanguage } from './language.ts';

const AVAILABLE = ['en', 'de', 'es', 'fr', 'pl'];
const pick = (...wanted: string[]) => preferredLanguage(wanted, AVAILABLE);

test('the region and the case do not matter', () => {
  assert.equal(pick('de'), 'de');
  assert.equal(pick('de-AT'), 'de');
  assert.equal(pick('ES-mx'), 'es');
});

test('the first available language wins', () => {
  assert.equal(pick('nl', 'de'), 'de');
  assert.equal(pick('en-US', 'de'), 'en');
});

test('nothing without a translation', () => {
  assert.equal(pick('nl', 'ja-JP'), undefined);
  assert.equal(pick('des'), undefined);
  assert.equal(pick(), undefined);
});
