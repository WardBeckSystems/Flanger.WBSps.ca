/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the M427 Flanger (DSP Modules Audit 2026-12-13, 2026|59, item 3.5; XTM.WBSps.ca#142; was FLG-1): the
 * flow mixed with itself a few milliseconds late, the lateness swept, a comb of notches moving up and down. The DSP is
 * this repo's rust/ (wbs-flanger), the insert "M427" of Ward-Beck-Plugin-Core, run by the Audio Tap (/api/racks); its
 * output flow is `<source>.Flanged`.
 *
 *   104-685 HZ        the red screen: where the first notch sweeps (MIX 50 %, no feedback: 1 / 2τ at each end)
 *   DELAY             0.1 … 10 ms, the big knob: the sweep's short end
 *   DEPTH · RATE      0 … 10 ms more (the long end, at most 10 ms) · 0.02 … 10 Hz
 *   FEEDBACK · MIX    −95 … +95 % (− the hollow sound) · dry … wet (50 %: the deepest notches)
 *   WIDE              the white key: the second channel's sweep a quarter turn behind
 *   the tape · IN     the masking tape of the REVERB rack; the red key, in / out
 *
 * Why a separate file: each module face has its own file. Used by: XTM src/views/reverb-view.ts (REVERB rack 3).
 */

import type { InsertFace, Panel, Setting } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

/** The width of the panel and its centre line, mm; the left and right columns. Why: one module wide. */
const W = 55.49, C = W / 2, L = 15, R = 40.5;

/**
 * The knob caps, one colour per kind of parameter, the same on every new DSP face (user, 2026-12-13: "give the
 * parameters coloured knob caps"): time orange, level / mix / threshold white, feedback red, rate / depth green,
 * frequency amber; ratio, range and pan stay black (shape, like Q on the equalisers).
 */
/** The M427 panel. Why: the faces are data (src/modules/insert-face.ts). */
const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'notch', at: [C, 182], w: 52 },
    { kind: 'knob', key: 'delay_ms', cap: 'orange', label: 'DELAY', at: [C, 156], d: 18, barrel: true, min: 0.1, max: 10, log: true, step: 0.01, unit: 'ms', ticks: 5, scale: [[0.1, '.1'], [1, '1'], [10, '10']] },
    { kind: 'text', at: [C, 135], s: 'DELAY ms', size: 2.4 },
    { kind: 'knob', key: 'depth_ms', cap: 'green', label: 'DEPTH', at: [L, 118], d: 12, min: 0, max: 10, step: 0.05, unit: 'ms', ticks: 5, scale: [[0, '0'], [5, '5'], [10, '10']] },
    { kind: 'text', at: [L, 104], s: 'DEPTH ms', size: 2 },
    { kind: 'knob', key: 'rate_hz', cap: 'green', label: 'RATE', at: [R, 118], d: 12, min: 0.02, max: 10, log: true, step: 0.01, unit: 'Hz', ticks: 5, scale: [[0.02, '.02'], [0.5, '.5'], [10, '10']] },
    { kind: 'text', at: [R, 104], s: 'RATE Hz', size: 2 },
    { kind: 'knob', key: 'feedback_pct', cap: 'red', label: 'FEEDBACK', at: [L, 90], d: 12, min: -95, max: 95, step: 1, unit: '%', ticks: 5, scale: [[-95, '-'], [0, '0'], [95, '+']] },
    { kind: 'text', at: [L, 76], s: 'FEEDBACK', size: 2 },
    { kind: 'knob', key: 'mix_pct', cap: 'white', label: 'MIX', at: [R, 90], d: 12, min: 0, max: 100, step: 1, unit: '%', ticks: 5, scale: [[0, 'DRY'], [50, '50'], [100, 'WET']] },
    { kind: 'text', at: [R, 76], s: 'MIX %', size: 2 },
    { kind: 'push', key: 'wide', label: 'WIDE (lit: the second channel a quarter turn behind)', at: [L, 66], d: 7, colour: 'white' },
    { kind: 'text', at: [L, 60], s: 'WIDE', size: 2 },
    // A piece of masking tape, as every module of the REVERB rack (user, 2026-12-10: "masking tape on each of these").
    { kind: 'html', key: 'tape', at: [C, 50], w: 44 },
    // key, a line, the lamp in a row as on the EQ (user, 2026-12-14: "button line.... light line the eq")
    { kind: 'led', label: 'IN', at: [+(C + 11).toFixed(2), 32], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [+(C - 6).toFixed(2), 32], to: [+(C + 11).toFixed(2), 32] },
    { kind: 'push', key: 'insert', label: 'IN (lit: flanging)', at: [+(C - 6).toFixed(2), 32], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('FLG', [+(C - 6).toFixed(2), 32]),
  ],
};

/** Gives the first notch's range as the screen shows it (104-685 HZ). Why: what the knobs do, in the ear's terms. */
const notch = (s: Record<string, Setting>) => {
  const lo = +(s.delay_ms ?? 1), hi = Math.min(10, lo + +(s.depth_ms ?? 3));
  const f = (ms: number) => { const hz = 500 / ms; return hz >= 1000 ? `${(hz / 1000).toFixed(hz >= 10000 ? 0 : 1)}K` : `${Math.round(hz)}`; };
  return `${f(hi)}-${f(lo)}HZ`;
};

/** Makes an M427 face with id `id`. Why: the REVERB view puts three in its third rack. */
export function m427(id: string, rackBreak = false): InsertFace {
  return {
    id, label: 'FLANGER', groups: [], panel: PANEL, rackBreak,
    html: (s: Record<string, Setting>) => ({ notch: dotName(notch(s), 10, 'fl-dm') }),
  };
}
