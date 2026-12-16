# M427 Flanger

A flanger for the Ward-Beck XTM and the Ward-Beck Audio Tap: the input mixed with itself a few milliseconds late, the lateness swept slowly, so a comb of notches moves up and down. For promos and music shows.

A free number in the M42x range. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.5
([XTM.WBSps.ca#142](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/142)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| DELAY      | 0.1 … 10 ms | the sweep's short end |
| DEPTH      | 0 … 10 ms | how much longer at the long end (at most 10 ms) |
| RATE       | 0.02 … 10 Hz | the sine LFO |
| FEEDBACK   | −95 … +95 % | + deepens, − hollows |
| MIX        | 0 … 100 % | dry … wet (50 %: the deepest notches) |
| WIDE       | in / out | the second channel's sweep a quarter turn behind |

Meters: `delay_ms` (now), `lo_ms`, `hi_ms`, `notch_lo_hz`, `notch_hi_hz` (the first notch's range, on the red screen), `lamp`.

## How it works

1. A sine LFO moves the delay between DELAY and DELAY + DEPTH.
2. The line is read between the samples by a 3rd-order Lagrange interpolator (the M423 Long Delay's), so the sweep is smooth and 0.73 ms is 0.73 ms.
3. FEEDBACK into the line; out (1 − MIX) × dry + MIX × delayed. With MIX 50 % and no feedback the first notch is at 1 / 2τ.

## Layout

- `rust/`: the DSP, crate `wbs-flanger` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M427`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M427`, `M427.2` …, output
  `<source>.Flanged`).
- `web/M427.ts`: the face, for the XTM.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
