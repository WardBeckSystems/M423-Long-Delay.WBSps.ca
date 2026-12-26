/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The arithmetic of the GANGED DELAY rack (XTM (Ward-Beck XTM console) issue 274): one master delay, five named delays
 * that add to it while engaged, and eight channels, each the total of those plus its own offset.
 *
 * The Audio Tap holds and applies these (apps/racks gang.rs, GET and POST /api/racks/gang); the page does the same
 * arithmetic for its screens, and alone for a Tap of before.
 *
 * Why a separate file: it has no page and no Audio Tap, so it is tested alone (test/gang-arithmetic.test.mjs).
 * Used by: gang-delay.ts.
 */

/** The longest delay, milliseconds: the longest of the M423 Long Delay engine (rust/src/lib.rs LONGEST_MILLISECONDS). */
export const LONGEST_MILLISECONDS = 60_000;
/** The delay channels, and the named delays of the controller. */
export const CHANNELS = 8, NAMED = 5;
/** The frame rates of the frame readout and the frame keys, frames a second. */
export const FRAME_RATES = [23.976, 25, 29.97, 50, 59.94];
/** The sample rate of the sample readout and the sample keys, samples a second. */
export const SAMPLE_RATE = 48_000;

/** Everything the rack keeps: all times in milliseconds. */
export interface Gang {
  master: number;
  /** The index in FRAME_RATES. */
  rate: number;
  offsets: number[];
  bypass: boolean[];
  named: number[];
  engaged: boolean[];
  /** What each named delay follows: an index in FOLLOWS (0: its own stored time). */
  follow: number[];
  /** The latency that each followed video function last reported. */
  reported: number[];
}

/** What a named delay can follow: the word on the Tap, and the key's legend. */
export const FOLLOWS: [word: string, legend: string][] = [['manual', 'MAN'], ['chroma', 'CHR'], ['scaler', 'SCL'], ['dynamic_range', 'HDR'], ['frame_rate', 'FRC']];

/** A new rack: no delay anywhere, 29.97 frames a second. */
export const newGang = (): Gang => ({
  master: 0, rate: 2, offsets: Array<number>(CHANNELS).fill(0), bypass: Array<boolean>(CHANNELS).fill(false),
  named: Array<number>(NAMED).fill(0), engaged: Array.from({ length: NAMED }, (unused, index) => index < FOLLOWS.length - 1),
  follow: Array.from({ length: NAMED }, (unused, index) => (index < FOLLOWS.length - 1 ? index + 1 : 0)), reported: Array<number>(NAMED).fill(0),
});

/** The time of one named delay: its own, or the latency it follows. */
export const namedDelay = (gang: Gang, index: number): number => (gang.follow[index] ? gang.reported[index]! : gang.named[index]!);

/** The delay every channel follows: the master and the engaged named delays. */
export const commonDelay = (gang: Gang): number =>
  gang.named.reduce((total, unused, index) => total + (gang.engaged[index] ? namedDelay(gang, index) : 0), gang.master);

/** The settings as POST /api/racks/gang names them. */
export function fields(gang: Gang): Record<string, number | boolean | string> {
  const out: Record<string, number | boolean | string> = { master_milliseconds: gang.master, frame_rate: gang.rate };
  gang.offsets.forEach((offset, channel) => { out[`offset_${channel + 1}_milliseconds`] = offset; out[`bypass_${channel + 1}`] = gang.bypass[channel]!; });
  gang.named.forEach((time, index) => {
    out[`named_${index + 1}_milliseconds`] = time;
    out[`named_${index + 1}_engaged`] = gang.engaged[index]!;
    out[`named_${index + 1}_follow`] = FOLLOWS[gang.follow[index]!]![0];
  });
  return out;
}

/**
 * What a browser that kept a rack of before hands to a Tap that has none yet: its master, offsets and BYPASS keys, and
 * the named delays that it used, each with its own time. The others stay as the Tap has them (they follow the video).
 */
export function handOver(gang: Gang): Record<string, number | boolean | string> {
  const out = fields(gang);
  for (let index = 0; index < NAMED; index++) {
    if (gang.named[index] || gang.engaged[index] && !gang.follow[index]) out[`named_${index + 1}_follow`] = 'manual';
    else for (const part of ['milliseconds', 'engaged', 'follow']) delete out[`named_${index + 1}_${part}`];
  }
  return out;
}

/** Takes what GET /api/racks/gang answers into `gang`. */
export function take(gang: Gang, answer: Record<string, unknown>): void {
  const number = (name: string, before: number): number => (Number.isFinite(answer[name]) ? (answer[name] as number) : before);
  const flag = (name: string, before: boolean): boolean => (typeof answer[name] === 'boolean' ? (answer[name] as boolean) : before);
  gang.master = number('master_milliseconds', gang.master);
  gang.rate = number('frame_rate', gang.rate);
  for (let channel = 0; channel < CHANNELS; channel++) {
    gang.offsets[channel] = number(`offset_${channel + 1}_milliseconds`, gang.offsets[channel]!);
    gang.bypass[channel] = flag(`bypass_${channel + 1}`, gang.bypass[channel]!);
  }
  for (let index = 0; index < NAMED; index++) {
    gang.named[index] = number(`named_${index + 1}_milliseconds`, gang.named[index]!);
    gang.engaged[index] = flag(`named_${index + 1}_engaged`, gang.engaged[index]!);
    const follow = FOLLOWS.findIndex(([word]) => word === answer[`named_${index + 1}_follow`]);
    if (follow >= 0) gang.follow[index] = follow;
    gang.reported[index] = number(`named_${index + 1}_reported_milliseconds`, gang.reported[index]!);
  }
}

/** The delay of one channel: the common delay and its offset, never below 0 and never above the engine's longest. */
export const channelDelay = (gang: Gang, channel: number): number =>
  Math.round(Math.max(0, Math.min(LONGEST_MILLISECONDS, commonDelay(gang) + (gang.offsets[channel] ?? 0))) * 10_000) / 10_000;

/** Milliseconds as frames at the rack's frame rate. */
export const frames = (gang: Gang, milliseconds: number): number => (milliseconds * (FRAME_RATES[gang.rate] ?? 29.97)) / 1000;
/** One frame, milliseconds. */
export const oneFrame = (gang: Gang): number => 1000 / (FRAME_RATES[gang.rate] ?? 29.97);
/** Milliseconds as samples. */
export const samples = (milliseconds: number): number => (milliseconds * SAMPLE_RATE) / 1000;
