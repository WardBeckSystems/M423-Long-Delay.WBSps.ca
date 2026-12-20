/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The LONG DELAY rack (EFFECTS → LONG DELAY, beside the REVERB rack's M423K): ten M423 Long Delays, each an insert on
 * any flow (DSP (Digital Signal Processing) audit 2026-12-13, issue 128: "Stadium delay towers set in metres/feet,
 * fractional alignment of two microphones, a programme delay up to 60 seconds with DUMP for call-in shows"). The DSP is
 * this repository's rust/ (wbs-m423), wrapped
 * as the insert "M423" in Ward-Beck-Plugin-Core/inserts and run by the Audio Tap (/api/racks); its output flow is
 * `<source>.Delayed`.
 *
 * Why ten: a rack is ten modules wide (racks of ten). Each keeps only the ring its longest tap needs.
 *
 * Used by: src/app.ts (LongDelayView), src/views/data-stream-view.ts (LONG_DELAY_FACES).
 */

import { InsertRack, type InsertFace } from '../../src/modules/insert-rack';
import { m423 } from './M423';

/** Gives the id of copy `copy` (M423, M423.2 …). */
const at = (copy: number) => (copy === 1 ? 'M423' : `M423.${copy}`);
/** All the faces of the LONG DELAY rack, in rack order. */
export const LONG_DELAY_FACES: InsertFace[] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((copy) => m423(at(copy)));

/** The LONG DELAY view. Why: src/app.ts builds each footer view through one class with `build()`. */
export class LongDelayView {
  constructor(private el: HTMLElement) {}
  build(): this {
    new InsertRack(this.el, LONG_DELAY_FACES, 'LDL').build();
    return this;
  }
}
