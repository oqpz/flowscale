import {test} from 'node:test';
import assert from 'node:assert/strict';
import {normalizeRecordedKey} from './recordedKey.js';

test('recorded numpad digits and operators keep their physical codes', () => {
  for (const [key, code] of [
    ['*', 'NumpadMultiply'], ['+', 'NumpadAdd'], ['-', 'NumpadSubtract'],
    ['/', 'NumpadDivide'], ['.', 'NumpadDecimal'], [',', 'NumpadDecimal'], ['0', 'Numpad0'],
  ]) {
    assert.equal(normalizeRecordedKey(key, code), code);
  }
  assert.equal(normalizeRecordedKey('Delete', 'NumpadDecimal'), 'Delete');
  assert.equal(normalizeRecordedKey('ArrowUp', 'Numpad8'), 'UP');
  assert.equal(normalizeRecordedKey('/', 'Slash'), '/');
  assert.equal(normalizeRecordedKey('ArrowUp', 'ArrowUp'), 'UP');
  assert.equal(normalizeRecordedKey('Shift', 'ShiftLeft'), null);
});
