import {test} from 'node:test';
import assert from 'node:assert/strict';
import {numberFromDraft} from './numberDraft.js';

test('empty and incomplete number drafts do not commit a minimum', () => {
  for (const draft of ['', ' ', '-', '.', '1e', 'Infinity']) {
    assert.equal(numberFromDraft(draft, 10, 1000), null);
  }
});

test('committed numbers respect bounds and fractional steps', () => {
  assert.equal(numberFromDraft('144', 10, 1000), 144);
  assert.equal(numberFromDraft('3', 1, 20), 3);
  assert.equal(numberFromDraft('0', 10, 1000), 10);
  assert.equal(numberFromDraft('1001', 10, 1000), 1000);
  assert.equal(numberFromDraft(0.004 + 0.001, 0, 0.5), 0.005);
  assert.equal(numberFromDraft('-5'), -5);
  assert.equal(numberFromDraft('0.0004', 0), 0.0004, 'typed digits are kept');
});
