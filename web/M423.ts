/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M423 Long Delay (DSP (Digital Signal Processing) audit 2026-12-13, issue 128; was DLY-60): the M423K
 * grown up, four taps of 0 … 60 seconds, fractional, the distance at a temperature, DUMP for a call-in show.
 *
 *   `◄ TAP 1 ►`              which tap the keys below work on
 *   `1234.56 ms`             its time, milliseconds
 *   `59244.0 SMP`            its time in samples
 *   `42.34 m · 138.9 ft`     the time as a distance (metres, feet) at the temperature
 *   `−1 +1 −.01 +.01`        the fine keys (milliseconds; 0.01 milliseconds is about half a sample)
 *   TIME                     0.1 milliseconds … 60 seconds (logarithmic)
 *   LEVEL                    the tap's level, OFF … +6 decibels
 *   `TEMP`                   the temperature, −20 … 50 °C
 *   DUMP (the large key)     drops the delay now, picture and sound, and rebuilds it (REBUILD lit till it is back)
 *   DEPTH                    how much of the delay is there now, of the delay set
 *   IN                       beside DUMP
 *   COVER                    lit: while DUMP rebuilds, the KEY flow goes out in place of the sound (silence with none)
 *   PICTURE                  the video flow the Audio Tap delays with the sound, and what covers it while DUMP rebuilds
 *                            (PICTURE ALARM lit: picture and sound delays more than a frame apart, or no picture)
 *
 * Why a separate file: each module face has its own file. Used by: index.ts.
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';
import { racks } from '../../src/audio/engine/racks';
import { tapBase } from '../../src/core/tap-base';
import { pictureStatus, depthOf, tapIdentifier, videoOptions, type PictureState, type VideoFlow } from './picture-delay';

/** The width of the panel, its centre and its two columns, millimetres. Why: one module wide, as the M423K. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2, LEFT_COLUMN = 15, RIGHT_COLUMN = 40.5;

/** The M423 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'tap', at: [CENTRE, 188], width: 52 },
    { kind: 'html', key: 'ms', at: [CENTRE, 179], width: 52 },
    { kind: 'html', key: 'smp', at: [CENTRE, 171], width: 52 },
    { kind: 'html', key: 'dist', at: [CENTRE, 164], width: 52 },
    { kind: 'html', key: 'fine', at: [CENTRE, 157], width: 52 },
    { kind: 'knob', key: 'ms', label: 'TIME', at: [CENTRE, 137], diameter: 15, barrel: true, minimum: 0.1, maximum: 60000, step: 0.01, log: true, unit: 'ms', ticks: 7,
      scale: [[0.1, '.1'], [10, '10'], [1000, '1s'], [60000, '60s']] },
    { kind: 'text', at: [CENTRE, 122], text: 'TIME' },
    { kind: 'knob', flute: true, key: 'level_db', label: 'LEVEL', at: [LEFT_COLUMN, 111], diameter: 10, minimum: -60, maximum: 6, step: 0.5, unit: 'dB', ticks: 5,
      fmt: (decibels) => (decibels <= -60 ? 'OFF' : `${decibels > 0 ? '+' : ''}${decibels.toFixed(1)}`), scale: [[-60, 'OFF'], [-20, '-20'], [0, '0'], [6, '+6']] },
    { kind: 'text', at: [LEFT_COLUMN, 101], text: 'LEVEL dB' },
    { kind: 'knob', flute: true, key: 'temp_c', label: 'TEMP', at: [RIGHT_COLUMN, 111], diameter: 10, minimum: -20, maximum: 50, step: 1, unit: '°C', ticks: 8,
      scale: [[-20, '-20'], [0, '0'], [20, '20'], [50, '50']] },
    { kind: 'text', at: [RIGHT_COLUMN, 101], text: 'TEMP °C' },
    { kind: 'html', key: 'depth', at: [CENTRE, 93], width: 50 },
    { kind: 'led', label: 'REBUILD (the delay is growing back after a DUMP)', at: [LEFT_COLUMN, 84], colour: 'amber', meter: 'rebuild' },
    { kind: 'text', at: [LEFT_COLUMN + 11, 84], text: 'REBUILD', size: 2 },
    { kind: 'push', key: 'dump', label: 'DUMP (drop the delay now, picture and sound, and rebuild it)', at: [LEFT_COLUMN, 70], diameter: 18, colour: 'yellow' },
    { kind: 'text', at: [LEFT_COLUMN, 58], text: 'DUMP', size: 3 },
    { kind: 'led', label: 'IN', at: [RIGHT_COLUMN, 82], colour: 'red', meter: 'lamp' },
    { kind: 'push', key: 'insert', label: 'IN (lit: delayed)', at: [RIGHT_COLUMN, 74], diameter: 8, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('DLY', [RIGHT_COLUMN, 74]),
    { kind: 'push', key: 'cover', label: 'COVER (lit: while DUMP rebuilds, the KEY flow goes out in place of the sound)', at: [RIGHT_COLUMN, 63], diameter: 7, colour: 'white' },
    { kind: 'text', at: [RIGHT_COLUMN, 55.5], text: 'COVER', size: 2 },
    { kind: 'html', key: 'picture', at: [CENTRE, 46], width: 52 },
    { kind: 'html', key: 'cover_picture', at: [CENTRE, 37.5], width: 52 },
    { kind: 'led', label: 'PICTURE ALARM (picture and sound more than a frame apart, or no picture)', at: [8, 28], colour: 'red', meter: 'video_alarm' },
    { kind: 'html', key: 'picture_state', at: [CENTRE + 4, 28], width: 42 },
  ],
};

/** The video flows the Tap lists, and when they were asked for. */
let videoFlows: VideoFlow[] = [], askedAt = 0;

/** Asks the Tap for its video flows, at most each 5 s. Why: a new source shows without a reload. */
function askVideoFlows(): void {
  if (!racks.online || Date.now() - askedAt < 5000) return;
  askedAt = Date.now();
  void fetch(`${tapBase()}/api/racks/video`, { cache: 'no-store' })
    .then(async (response) => { if (response.ok) videoFlows = (await response.json()).sources ?? []; })
    .catch(() => {});
}

/** Sends the picture's source or cover to the Tap (POST /api/racks {id, video}), for the module of this window's console. */
function sendVideo(id: string, video: Partial<Record<'source' | 'cover', string>>): void {
  void fetch(`${tapBase()}/api/racks`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id: tapIdentifier(id, racks.console), video }) }).catch(() => {});
}

/** Sets `element`'s text when it changed. */
const say = (element: Element | null, text: string): void => { if (element && element.textContent !== text) element.textContent = text; };

/** Draws the depth meter, the picture's two lists and its state from what the Tap says (InsertFace.draw). */
function draw(moduleElement: HTMLElement): void {
  const id = moduleElement.dataset.irFace!;
  const rackModule = racks.modules[tapIdentifier(id, racks.console)] as (typeof racks.modules)[string] & { video?: PictureState } | undefined;
  const meters = (rackModule?.meters ?? {}) as Record<string, unknown>;
  const depth = depthOf(rackModule?.source ? meters.programme_seconds : null, racks.settingsOf(id));
  const bar = moduleElement.querySelector<HTMLElement>('.ldl-depth i');
  if (bar) bar.style.width = `${(depth.share * 100).toFixed(1)}%`;
  say(moduleElement.querySelector('.ldl-depth span'), depth.text);
  askVideoFlows();
  const chosen: PictureState = rackModule?.video ?? { source: '', cover: '' };
  moduleElement.querySelectorAll<HTMLSelectElement>('select[data-ldl-video]').forEach((select) => {
    const name = select.dataset.ldlVideo as 'source' | 'cover';
    if (!select.dataset.ldlHeard) { select.dataset.ldlHeard = '1'; select.addEventListener('change', () => sendVideo(id, { [name]: select.value })); }
    const options = videoOptions(name, videoFlows, chosen[name]);
    const listed = JSON.stringify(options);
    // an open list is left alone
    if (select.dataset.ldlListed !== listed && document.activeElement !== select) {
      select.dataset.ldlListed = listed;
      select.replaceChildren(...options.map(([value, label]) => new Option(label, value, false, value === chosen[name])));
    }
    if (document.activeElement !== select) select.value = chosen[name];
    select.disabled = !racks.online;
  });
  say(moduleElement.querySelector('.ldl-picture-state'), pictureStatus(meters.video, chosen.source));
}

/** Gives a short number for the distance line (1.2k, 343, 34.3, 3.43). */
const short = (distance: number) => (distance >= 1000 ? `${(distance / 1000).toFixed(2)}k` : distance >= 100 ? distance.toFixed(1) : distance.toFixed(2));
/** Draws a step key on `key` by `by` (at least 0, at most 60 000 milliseconds, or the tap 1 … 4). */
const step = (id: string, key: string, by: number, text: string, lowest: number, highest: number, title: string) =>
  `<button type="button" class="ldl-step" data-ir-mod="${id}" data-ir-key="${key}" data-ir-kind="step" data-ir-step="${by}" data-ir-min="${lowest}" data-ir-max="${highest}" title="${title}" aria-label="${title}">${text}</button>`;

/** Makes an M423 face with id `id`. Why: index.ts puts ten in the rack. */
export function m423(id: string): InsertFace {
  return {
    id, label: 'LONG DELAY', groups: [], panel: PANEL, draw, keyDoes: 'the cover sound while DUMP rebuilds',
    html: (settings: Record<string, Setting>) => {
      const milliseconds = +(settings.ms ?? 100), selected = Math.round(+(settings.sel ?? 1));
      const off = +(settings.level_db ?? 0) <= -60;
      return {
        tap: `<div class="ldl-row">${step(id, 'sel', -1, '◄', 1, 4, 'previous tap')}${dotName(`TAP ${selected}${off ? ' OFF' : ''}`, 9, 'ldl-dm')}${step(id, 'sel', 1, '►', 1, 4, 'next tap')}</div>`,
        ms: dotName(`${milliseconds.toFixed(2)} ms`, 11, 'ldl-dm'),
        smp: dotName(`${(+(settings.samples ?? 0)).toFixed(1)} SMP`, 11, 'ldl-dm'),
        dist: `<div class="ldl-dist" title="how far sound travels in ${milliseconds} ms at ${settings.temp_c ?? 20} °C">${short(+(settings.metres ?? 0))} m · ${short(+(settings.feet ?? 0))} ft</div>`,
        depth: '<div class="ldl-depth" title="DEPTH: the delay there is now, of the delay set"><i></i><span></span></div>',
        picture: `<select class="ldl-video" data-ldl-video="source" data-ir-mod="${id}" aria-label="PICTURE: the video flow delayed with the sound" title="PICTURE: the video flow delayed with the sound"><option value="">PICTURE: none</option></select>`,
        cover_picture: `<select class="ldl-video" data-ldl-video="cover" data-ir-mod="${id}" aria-label="COVER PICTURE while DUMP rebuilds" title="COVER PICTURE while DUMP rebuilds"><option value="">COVER: none</option></select>`,
        picture_state: '<div class="ldl-picture-state" aria-live="polite"></div>',
        fine: `<div class="ldl-fine">${step(id, 'ms', -1, '−1', 0, 60000, '1 ms shorter')}${step(id, 'ms', 1, '+1', 0, 60000, '1 ms longer')}${step(id, 'ms', -0.01, '−.01', 0, 60000, '0.01 ms shorter (half a sample)')}${step(id, 'ms', 0.01, '+.01', 0, 60000, '0.01 ms longer (half a sample)')}</div>`,
      };
    },
  };
}
