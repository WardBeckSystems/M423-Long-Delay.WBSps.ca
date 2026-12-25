// The arithmetic of the GANGED DELAY rack (web/gang-arithmetic.ts): master, named delays, offsets and the clamp at zero.
// Run: node --experimental-strip-types test/gang-arithmetic.test.mjs
import assert from 'node:assert/strict';
import { channelDelay, commonDelay, frames, newGang, oneFrame, samples, LONGEST_MILLISECONDS } from '../web/gang-arithmetic.ts';

const gang = newGang();
gang.master = 100;
gang.named = [40, 33.3667, 5, 0, 0];
gang.engaged = [true, false, true, false, false];
assert.equal(commonDelay(gang), 145, 'the engaged named delays add to the master');
gang.offsets[0] = 12.5;
gang.offsets[1] = -200;
assert.equal(channelDelay(gang, 0), 157.5, 'a channel is the common delay and its offset');
assert.equal(channelDelay(gang, 1), 0, 'never below zero');
assert.equal(channelDelay(gang, 2), 145, 'a channel with no offset follows the common delay');
gang.master = LONGEST_MILLISECONDS;
assert.equal(channelDelay(gang, 0), LONGEST_MILLISECONDS, 'never above the engine\'s longest');
assert.ok(Math.abs(frames(gang, oneFrame(gang)) - 1) < 1e-12, 'one frame is one frame');
assert.equal(samples(1000), 48000);
console.log('gang-arithmetic: all pass');
