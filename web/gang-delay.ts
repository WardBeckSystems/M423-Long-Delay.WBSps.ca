/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The GANGED DELAY rack (XTM (Ward-Beck XTM console) issue 274, "TIME SOUP"): eight delay modules and, two wide at the
 * right end, the one controller they follow. Each delay is an M423 Long Delay engine on the Audio Tap (M423.201 …
 * M423.208), so it takes any flow and runs with no page open: the controller sends each engine its own total.
 *
 *   A delay      its offset from the common delay, its total, keys by the millisecond and the frame, an OFFSET knob,
 *                masking tape for its name, BYPASS. The line through it runs to the controller.
 *   Controller   the MASTER knob and keys (milliseconds, frames, samples), the frame rate, five named delays, each with
 *                its time and a key that adds it, and the total.
 *
 * The Audio Tap holds the master, the offsets and the named delays (GET and POST /api/racks/gang), so they act with no
 * page open and a preset keeps them. Each named delay has a key whose legend says what it follows: its own time, or the
 * latency that the chroma keyer, the scaler, the dynamic range converter or the frame rate converter reports. TAKE SYNC moves the master by what the AV (audio and video) sync analyzer X768 measures. With a Tap
 * that does not hold them, this browser keeps them (xtm.gangdelay) and sends each engine its total, as before.
 *
 * Used by: src/app.ts (GangDelayView), src/views/data-stream-view.ts (GANG_DELAY_FACES).
 */

import { InsertRack, type InsertFace, type Panel, type Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { maskingTape, tapeStore } from '../../src/modules/masking-tape';
import { dotName, setDotName } from '../../src/views/xtm/lib/dot-name';
import { racks } from '../../src/audio/engine/racks';
import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';
import { channelDelay, commonDelay, fields, frames, handOver, namedDelay, newGang, oneFrame, samples, take, CHANNELS, FOLLOWS, FRAME_RATES, LONGEST_MILLISECONDS, NAMED, SAMPLE_RATE, type Gang } from './gang-arithmetic';

/** The localStorage key of the rack. */
const KEPT = 'xtm.gangdelay';
/** One module wide, millimetres (as the M423), and its centre. */
const PANEL_WIDTH = 55.49, CENTRE = PANEL_WIDTH / 2;
/** The id of the controller's face, and of the engine of delay `channel` (0 … 7). */
const CONTROLLER = 'M423G-MASTER', engine = (channel: number): string => `M423.${201 + channel}`;

/** Reads the kept rack; a part that is missing or broken starts new. */
function load(): Gang {
  const gang = newGang();
  try {
    const kept = JSON.parse(localStorage.getItem(KEPT) || '{}') as Partial<Gang>;
    if (Number.isFinite(kept.master)) gang.master = kept.master!;
    if (Number.isInteger(kept.rate)) gang.rate = kept.rate!;
    // a rack kept before the follow keys used its named delays by hand
    if (!kept.follow) gang.follow = gang.follow.map((follow, index) => (kept.named?.[index] || kept.engaged?.[index] ? 0 : follow));
    for (const part of ['offsets', 'bypass', 'named', 'engaged', 'follow'] as const) kept[part]?.forEach((value, index) => { if (index < gang[part].length) gang[part][index] = value as never; });
  } catch { /* nothing kept */ }
  return gang;
}
const gang = load();
const tapes = tapeStore(KEPT);
/** The element of the rack while it is built. */
let rack: HTMLElement | null = null;

/** True when the Tap holds the controller (it then sets the engines itself). */
let held = false;
/** The settings waiting to go to the Tap, and whether a POST is under way. */
let pending: Record<string, number | boolean | string> = {}, posting = false;

/** Posts what waits, one request at a time (a turning knob makes many changes). */
async function post(): Promise<void> {
  if (posting) return;
  posting = true;
  while (Object.keys(pending).length) {
    const body = pending;
    pending = {};
    try {
      const response = await fetch(`${tapBase()}/api/racks/gang`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
      if (response.ok) { const answer = await response.json(); if (!Object.keys(pending).length) { take(gang, answer); show(); } }
    } catch { /* the next poll says what the Tap holds */ }
  }
  posting = false;
}
/** Sends settings to the Tap. */
function tell(changes: Record<string, number | boolean | string>): void {
  Object.assign(pending, changes);
  void post();
}
/** Asks the Tap what it holds; a Tap with none yet takes what this browser kept. */
async function ask(): Promise<void> {
  if (posting) return;
  try {
    const response = await fetch(`${tapBase()}/api/racks/gang`, { cache: 'no-store' });
    const answer = response.ok ? await response.json() : null;
    held = typeof answer?.configured === 'boolean';
    if (!held || posting) return;
    if (!answer.configured) { tell(handOver(gang)); return; }
    const before = JSON.stringify(gang);
    take(gang, answer);
    if (JSON.stringify(gang) !== before) show();
  } catch { held = false; }
}
/** The poll of the Tap, only while the rack shows. */
const poll = new ShownTimer(500, () => void ask());

/** Sends one engine its total and its BYPASS, when the Tap has it and one of them differs. Why: a Tap of before. */
function send(channel: number): void {
  const module = racks.modules[engine(channel)];
  if (!module) return; // no source yet: it starts with these (InsertFace.initial)
  const delay = channelDelay(gang, channel), inserted = !gang.bypass[channel];
  if (Math.abs(+(module.settings.ms1 ?? 0) - delay) > 0.00005 || module.settings.insert !== inserted) racks.set(engine(channel), { ms1: delay, insert: inserted });
}

/** Tells the Tap what changed (or each engine of a Tap of before) and writes the screens. */
function changed(changes: Record<string, number | boolean | string>): void {
  if (held) tell(changes);
  else for (let channel = 0; channel < CHANNELS; channel++) send(channel);
  show();
}

/** Keeps the rack in this browser and writes the screens (a knob that turns does not draw the rack again). */
function show(): void {
  try { localStorage.setItem(KEPT, JSON.stringify(gang)); } catch { /* this session only */ }
  if (!rack) return;
  for (const [name, [text, columns]] of Object.entries(screens())) setDotName(rack.querySelector(`[data-gang="${name}"] .dm-name`), text, columns);
  rack.querySelectorAll<HTMLElement>('[data-gang-follow]').forEach((legend) => { legend.textContent = FOLLOWS[gang.follow[+legend.dataset.gangFollow!]!]![1]; });
}

/** A signed time for a screen. */
const signed = (milliseconds: number): string => `${milliseconds > 0 ? '+' : milliseconds < 0 ? '-' : ''}${Math.abs(milliseconds).toFixed(2)}`;
/** The words of every screen, by name, each with its width in letters. */
function screens(): Record<string, [string, number]> {
  const common = commonDelay(gang);
  const words: Record<string, [string, number]> = {
    total: [`${common.toFixed(2)} ms`, 11], inFrames: [`${frames(gang, common).toFixed(2)} FR`, 11], inSamples: [`${samples(common).toFixed(0)} SMP`, 11],
    master: [`${gang.master.toFixed(2)} ms`, 11], rate: [`${FRAME_RATES[gang.rate]} FPS`, 10],
  };
  for (let channel = 0; channel < CHANNELS; channel++) {
    words[`offset${channel}`] = [signed(gang.offsets[channel]!), 9];
    words[`delay${channel}`] = [channelDelay(gang, channel).toFixed(2), 9];
  }
  for (let index = 0; index < NAMED; index++) words[`named${index}`] = [namedDelay(gang, index).toFixed(2), 8];
  return words;
}
/** A screen of the panel. */
const screen = (name: string): string => { const [text, columns] = screens()[name]!; return `<div data-gang="${name}">${dotName(text, columns, 'ldl-dm')}</div>`; };
/** A row of step keys on `key` of face `id`: each [step, legend, lowest, highest, title]. */
const keys = (id: string, key: string, steps: [number, string, number, number, string][]): string => `<div class="ldl-fine">${steps.map(([by, legend, lowest, highest, title]) =>
  `<button type="button" class="ldl-step" data-ir-mod="${id}" data-ir-key="${key}" data-ir-kind="step" data-ir-step="${by}" data-ir-min="${lowest}" data-ir-max="${highest}" title="${title}" aria-label="${title}">${legend}</button>`).join('')}</div>`;

/** The panel of a delay. */
const DELAY_PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'text', at: [CENTRE, 189], text: 'OFFSET ms' },
    { kind: 'html', key: 'offset', at: [CENTRE, 179], width: 50 },
    { kind: 'text', at: [CENTRE, 168], text: 'DELAY ms' },
    { kind: 'html', key: 'delay', at: [CENTRE, 158], width: 50 },
    { kind: 'html', key: 'byTime', at: [CENTRE, 144], width: 52 },
    { kind: 'html', key: 'byFrame', at: [CENTRE, 134], width: 52 },
    { kind: 'knob', key: 'offset', label: 'OFFSET', at: [CENTRE, 111], diameter: 18, minimum: -500, maximum: 500, step: 0.1, unit: 'ms', ticks: 5, scale: [[-500, '-500'], [0, '0'], [500, '+500']] },
    // the line that runs to the controller at the right end (issue 274)
    { kind: 'wire', from: [0, 84], to: [PANEL_WIDTH, 84] },
    { kind: 'text', at: [PANEL_WIDTH - 4, 84], text: '▶' },
    { kind: 'html', key: 'tape', at: [CENTRE, 62], width: 46 },
    { kind: 'push', key: 'bypass', label: 'BYPASS (lit: straight through, no delay)', at: [CENTRE, 36], diameter: 9, colour: 'yellow' },
    keyName('BYP', [CENTRE, 36]),
  ],
};

/** The face of delay `channel` (0 … 7). */
function delayFace(channel: number): InsertFace {
  const id = engine(channel);
  return {
    id, model: 'M423G', label: `DELAY ${channel + 1}`, groups: [], panel: DELAY_PANEL, tapes, tapeMaximum: 24,
    get initial() { return { ms1: channelDelay(gang, channel), insert: !gang.bypass[channel] }; },
    own: {
      settings: () => ({ offset: gang.offsets[channel]!, bypass: gang.bypass[channel]! }),
      set: (key: string, value: Setting) => {
        if (key === 'offset') { gang.offsets[channel] = +value; changed({ [`offset_${channel + 1}_milliseconds`]: +value }); }
        if (key === 'bypass') { gang.bypass[channel] = !!value; changed({ [`bypass_${channel + 1}`]: !!value }); }
      },
      defaults: { offset: 0 },
    },
    html: () => ({
      offset: screen(`offset${channel}`), delay: screen(`delay${channel}`),
      byTime: keys(id, 'offset', [[-1, '−1', -500, 500, '1 ms earlier'], [-0.01, '−.01', -500, 500, '0.01 ms earlier'], [0.01, '+.01', -500, 500, '0.01 ms later'], [1, '+1', -500, 500, '1 ms later']]),
      byFrame: keys(id, 'offset', [[-oneFrame(gang), '−FR', -500, 500, 'one frame earlier'], [oneFrame(gang), '+FR', -500, 500, 'one frame later']]),
      tape: maskingTape(tapes, id, '', { className: 'ir-tape' }),
    }),
  };
}

/** The panel of the controller, two modules wide. */
const CONTROLLER_PANEL: Panel = {
  width: PANEL_WIDTH * 2, top: 196, bottom: 20,
  items: [
    { kind: 'text', at: [CENTRE, 189], text: 'COMMON DELAY' },
    { kind: 'html', key: 'total', at: [CENTRE, 179], width: 50 },
    { kind: 'html', key: 'inFrames', at: [CENTRE, 168], width: 50 },
    { kind: 'html', key: 'inSamples', at: [CENTRE, 157], width: 50 },
    { kind: 'knob', key: 'master', label: 'MASTER', at: [CENTRE + PANEL_WIDTH, 170], diameter: 22, minimum: 0, maximum: 2000, step: 0.1, unit: 'ms', ticks: 5, scale: [[0, '0'], [1000, '1s'], [2000, '2s']] },
    { kind: 'text', at: [CENTRE + PANEL_WIDTH, 150], text: 'MASTER' },
    { kind: 'html', key: 'master', at: [CENTRE, 141], width: 50 },
    { kind: 'html', key: 'byTime', at: [CENTRE + PANEL_WIDTH, 141], width: 52 },
    { kind: 'html', key: 'rate', at: [CENTRE, 129], width: 50 },
    { kind: 'html', key: 'byFrame', at: [CENTRE + PANEL_WIDTH, 129], width: 52 },
    ...Array.from({ length: NAMED }, (unused, index): Panel['items'] => {
      const height = 109 - index * 18;
      return [
        { kind: 'push', key: `engaged${index}`, label: `ALIGNMENT ${index + 1} (lit: added to the common delay)`, at: [9, height], diameter: 8, colour: 'white' },
        { kind: 'text', at: [31, height + 3.5], text: `ALIGNMENT ${index + 1}` },
        { kind: 'html', key: `follow${index}`, at: [31, height - 4], width: 20 },
        { kind: 'html', key: `named${index}`, at: [63, height], width: 34 },
        { kind: 'html', key: `byNamed${index}`, at: [96, height], width: 26 },
      ];
    }).flat(),
    { kind: 'html', key: 'takeSync', at: [CENTRE + PANEL_WIDTH, 23], width: 34 },
  ],
};

/** The face of the controller. */
const CONTROLLER_FACE: InsertFace = {
  id: CONTROLLER, model: 'M423M', label: 'MASTER DELAY', groups: [], panel: CONTROLLER_PANEL, units: 2,
  own: {
    standalone: true,
    settings: () => ({ master: gang.master, rate: gang.rate, take: 0, ...Object.fromEntries(gang.named.flatMap((unused, index) => [[`named${index}`, namedDelay(gang, index)], [`engaged${index}`, gang.engaged[index]!], [`follow${index}`, gang.follow[index]!]])) }),
    set: (key: string, value: Setting) => {
      const index = +key.replace(/\D/g, '');
      const name = `named_${index + 1}`;
      if (key === 'master') { gang.master = +value; changed({ master_milliseconds: +value }); }
      else if (key === 'rate') { gang.rate = Math.round(+value); changed({ frame_rate: gang.rate }); }
      else if (key === 'take') { if (held) tell({ take_av_sync: true }); }
      // a time set by hand ends the following
      else if (key.startsWith('named')) { gang.named[index] = +value; gang.follow[index] = 0; changed({ [`${name}_milliseconds`]: +value, [`${name}_follow`]: 'manual' }); }
      else if (key.startsWith('engaged')) { gang.engaged[index] = !!value; changed({ [`${name}_engaged`]: !!value }); }
      else if (key.startsWith('follow')) {
        gang.follow[index] = Math.round(+value) % FOLLOWS.length;
        gang.reported[index] = 0;
        changed({ [`${name}_follow`]: FOLLOWS[gang.follow[index]!]![0] });
      }
    },
    defaults: { master: 0 },
  },
  html: () => ({
    total: screen('total'), inFrames: screen('inFrames'), inSamples: screen('inSamples'), master: screen('master'),
    rate: `<div class="ldl-row">${keys(CONTROLLER, 'rate', [[-1, '◄', 0, FRAME_RATES.length - 1, 'previous frame rate']])}${screen('rate')}${keys(CONTROLLER, 'rate', [[1, '►', 0, FRAME_RATES.length - 1, 'next frame rate']])}</div>`,
    byTime: keys(CONTROLLER, 'master', [[-1, '−1', 0, LONGEST_MILLISECONDS, 'master 1 ms shorter'], [-0.01, '−.01', 0, LONGEST_MILLISECONDS, 'master 0.01 ms shorter'],
      [0.01, '+.01', 0, LONGEST_MILLISECONDS, 'master 0.01 ms longer'], [1, '+1', 0, LONGEST_MILLISECONDS, 'master 1 ms longer']]),
    byFrame: keys(CONTROLLER, 'master', [[-oneFrame(gang), '−FR', 0, LONGEST_MILLISECONDS, 'master one frame shorter'], [-1000 / SAMPLE_RATE, '−SMP', 0, LONGEST_MILLISECONDS, 'master one sample shorter'],
      [1000 / SAMPLE_RATE, '+SMP', 0, LONGEST_MILLISECONDS, 'master one sample longer'], [oneFrame(gang), '+FR', 0, LONGEST_MILLISECONDS, 'master one frame longer']]),
    takeSync: keys(CONTROLLER, 'take', [[1, 'SYNC', 0, 1, 'move the master by the offset the AV sync analyzer X768 measures']]),
    ...Object.fromEntries(Array.from({ length: NAMED }, (unused, index) => index).flatMap((index) => [
      [`named${index}`, screen(`named${index}`)],
      [`follow${index}`, keys(CONTROLLER, `follow${index}`, [[1, `<span data-gang-follow="${index}">${FOLLOWS[gang.follow[index]!]![1]}</span>`, 0, FOLLOWS.length, `what ALIGNMENT ${index + 1} follows: its own time, chroma keyer, scaler, dynamic range converter, frame rate converter`]])],
      [`byNamed${index}`, keys(CONTROLLER, `named${index}`, [[-oneFrame(gang), '−FR', 0, LONGEST_MILLISECONDS, 'one frame shorter'], [-1, '−1', 0, LONGEST_MILLISECONDS, '1 ms shorter'],
        [1, '+1', 0, LONGEST_MILLISECONDS, '1 ms longer'], [oneFrame(gang), '+FR', 0, LONGEST_MILLISECONDS, 'one frame longer']])],
    ])),
  }),
};

/** All the faces of the rack, in rack order: the eight delays, then the controller. */
export const GANG_DELAY_FACES: InsertFace[] = [...Array.from({ length: CHANNELS }, (unused, channel) => delayFace(channel)), CONTROLLER_FACE];

/** The GANGED DELAY view. Why: src/app.ts builds each footer view through one class with `build()`. */
export class GangDelayView {
  constructor(private element: HTMLElement) {}
  build(): this {
    rack = this.element;
    new InsertRack(this.element, GANG_DELAY_FACES, 'GDL').build();
    poll.watch(this.element);
    void ask().then(show);
    // When the Tap first answers, its engines take the totals kept here (changed while it was away).
    let synced = false;
    const sync = (): void => {
      if (!synced && racks.online) { synced = true; void ask().then(() => { if (!held) for (let channel = 0; channel < CHANNELS; channel++) send(channel); }); }
      else show(); // a rack drawn again takes the legends and screens of now
    };
    racks.onChange(sync);
    sync();
    return this;
  }
}
