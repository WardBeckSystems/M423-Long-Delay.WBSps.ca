// The arithmetic of the GANGED DELAY rack (web/gang-arithmetic.ts): master, named delays, offsets and the clamp at zero.
// Run: node --experimental-strip-types test/gang-arithmetic.test.mjs
import assert from 'node:assert/strict';
import { channelDelay, commonDelay, fields, frames, handOver, namedDelay, newGang, oneFrame, samples, take, LONGEST_MILLISECONDS } from '../web/gang-arithmetic.ts';

const gang = newGang();
assert.equal(commonDelay(gang), 0, 'a new rack delays nothing');
gang.follow = [0, 0, 0, 0, 0];
gang.engaged = [false, false, false, false, false];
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

// a followed named delay is the latency the Tap reports
const followed = newGang();
take(followed, { master_milliseconds: 10, named_1_reported_milliseconds: 80, named_4_reported_milliseconds: 100, offset_8_milliseconds: 2, bypass_8: true });
assert.equal(namedDelay(followed, 0), 80);
assert.equal(commonDelay(followed), 190);
assert.equal(fields(followed).named_1_follow, 'chroma');
assert.equal(fields(followed).offset_8_milliseconds, 2);
// a browser of before hands over only the named delays it used, as its own times
const before = newGang();
before.named = [0, 40, 0, 0, 0];
before.engaged = [false, true, false, false, false];
before.follow = [1, 2, 3, 4, 0];
before.engaged = [true, true, true, true, false];
const sent = handOver(before);
assert.equal(sent.named_2_follow, 'manual');
assert.equal(sent.named_2_milliseconds, 40);
assert.equal('named_1_follow' in sent, false);
console.log('gang-arithmetic: all pass');
