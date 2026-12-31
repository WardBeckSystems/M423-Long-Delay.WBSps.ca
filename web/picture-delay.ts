/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * What the M423 face says of its depth and of its picture (XTM (Ward-Beck XTM console) issue 282): the words and the
 * numbers, with no page, so that they are tested by themselves (test/picture-delay.test.mjs).
 *
 * Used by: M423.ts.
 */

/** What the Audio Tap holds for the picture of a module (GET /api/racks: `video`). */
export interface PictureState { source: string; cover: string }
/** One video flow (GET /api/racks/video). */
export interface VideoFlow { id: string; label: string }

/**
 * Gives the name the Audio Tap knows a face by: in a console's window the module is the console's own
 * (`M423@Pauline`), as `racks.console` says (src/audio/engine/racks.ts of the XTM); else the face's own id.
 */
export function tapIdentifier(id: string, consoleName: string): string {
  return consoleName ? `${id}@${consoleName}` : id;
}

/** Gives the delay the module works to, seconds: that of the shortest tap that sounds (what DUMP removes). */
function setSeconds(settings: Record<string, unknown>): number {
  const times = [1, 2, 3, 4].filter((tap) => Number(settings[`level${tap}_db`] ?? (tap === 1 ? 0 : -60)) > -60).map((tap) => Number(settings[`ms${tap}`] ?? 0));
  return (times.length ? Math.min(...times) : Number(settings.ms1 ?? settings.ms ?? 0)) / 1000;
}

/** Gives the depth meter: the share of the set delay that is there now (0 … 1), and both in words. */
export function depthOf(now: unknown, settings: Record<string, unknown>): { share: number; text: string } {
  const set = setSeconds(settings);
  if (typeof now !== 'number') return { share: 0, text: `— / ${set.toFixed(2)} s` };
  return { share: set > 0 ? Math.min(1, Math.max(0, now / set)) : 1, text: `${now.toFixed(2)} / ${set.toFixed(2)} s` };
}

/** Gives the entries of a picture list: [value, words]. A chosen flow that is gone stays listed. */
export function videoOptions(name: 'source' | 'cover', flows: VideoFlow[], chosen: string): [string, string][] {
  const first: [string, string][] = name === 'source' ? [['', 'PICTURE: none']] : [['', 'COVER: none'], ['black', 'COVER: black']];
  const listed = flows.map((flow): [string, string] => [flow.id, `${name === 'source' ? 'PICTURE' : 'COVER'}: ${flow.label}`]);
  if (chosen && ![...first, ...listed].some(([value]) => value === chosen)) listed.unshift([chosen, `${name === 'source' ? 'PICTURE' : 'COVER'}: (gone)`]);
  return [...first, ...listed];
}

/** Gives the picture's line: the alarm, else the delay it has; '' with no picture chosen. */
export function pictureStatus(video: unknown, source: string): string {
  if (!source) return '';
  const state = video as { alarm?: string; picture?: string; picture_seconds?: number | null } | undefined;
  if (!state) return 'WAITING FOR THE TAP';
  if (state.alarm) return state.alarm;
  if (typeof state.picture_seconds === 'number') return `PICTURE ${state.picture_seconds.toFixed(2)} s`;
  return state.picture === 'cover' ? 'COVERED' : state.picture === 'black' ? 'PICTURE BLACK' : 'WAITING FOR THE PICTURE';
}
