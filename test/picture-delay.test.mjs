// What the M423 face says of its depth and its picture (web/picture-delay.ts).
// Run: node --experimental-strip-types test/picture-delay.test.mjs
import assert from 'node:assert/strict';
import { depthOf, pictureStatus, tapIdentifier, videoOptions } from '../web/picture-delay.ts';

// the depth is of the shortest tap that sounds
const settings = { ms1: 4000, level1_db: 0, ms2: 2000, level2_db: -6, ms3: 100, level3_db: -60 };
assert.deepEqual(depthOf(0.5, settings), { share: 0.25, text: '0.50 / 2.00 s' });
assert.deepEqual(depthOf(null, settings), { share: 0, text: '— / 2.00 s' });
assert.equal(depthOf(3, settings).share, 1);
assert.deepEqual(videoOptions('source', [{ id: 'a', label: 'CAMERA' }], 'gone'), [['', 'PICTURE: none'], ['gone', 'PICTURE: (gone)'], ['a', 'PICTURE: CAMERA']]);
assert.deepEqual(videoOptions('cover', [], 'black'), [['', 'COVER: none'], ['black', 'COVER: black']]);
assert.equal(pictureStatus(undefined, ''), '');
assert.equal(pictureStatus({ alarm: 'PICTURE 1.92 s, SOUND 2.00 s', picture_seconds: 1.92 }, 'a'), 'PICTURE 1.92 s, SOUND 2.00 s');
assert.equal(pictureStatus({ alarm: '', picture_seconds: 2 }, 'a'), 'PICTURE 2.00 s');
assert.equal(pictureStatus({ alarm: '', picture: 'cover', picture_seconds: null }, 'a'), 'COVERED');
// in a console's window the picture is that of the console's own module
assert.equal(tapIdentifier('M423', ''), 'M423');
assert.equal(tapIdentifier('M423.2', 'Pauline'), 'M423.2@Pauline');
console.log('picture-delay: passed');
