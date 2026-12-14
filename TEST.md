# Test: M427 Flanger

## Automated

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Flanger.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-flanger` from a workspace that patches it in. Known answers:

- **notch_sweep_matches_the_set_range**: the done-when of XTM.WBSps.ca#142: DELAY 0.73 ms, DEPTH 4.1 ms; at the sweep's two ends the first notch is at 684.9 Hz and 103.5 Hz (1 / 2τ), at least 40 dB deep (fractional delays of 35.04 and 231.84 samples), the comb near +3 dB an octave above; the delay meter walks 0.73 … 4.83 ms.
- **feedback_deepens_and_inverts**: +80 %: a peak at 1/τ; −80 %: a peak where the notch was.
- **lagrange_and_out**: the interpolator, IN out, ranges.

The insert wrapper and its golden file (`tests/golden/M427.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Flanger.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on the view, and
`/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM.

1. On an M427 pick a flow on the RECEIVER (music). Its output is `<source>.Flanged`.
2. The jet sweep: the red screen shows where the first notch sweeps.
3. FEEDBACK + and −: the two colours of it.
4. IN off: straight through.
