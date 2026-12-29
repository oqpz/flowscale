import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createSessionLog, formatReport, targetOutputFps} from './sessionLog.js';

test('LSFG1 targets and reports fixed 2x regardless of the stored multiplier', () => {
  const profile = {frame_gen_engine: 'LSFG1', lsfg_multiplier: 5};
  assert.equal(targetOutputFps(profile, 60), 120);
  assert.match(formatReport(createSessionLog(), profile, 0), /FlowGen 1 ×2/);
});
