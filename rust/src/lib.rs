// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M427, the Flanger: the input mixed with itself a few milliseconds late, the lateness swept slowly, so a comb of
//! notches moves up and down the spectrum. An effect for promos and music shows.
//!
//! A free number in the M42x range (DSP Modules Audit 2026-12-13, 2026|59, item 3.5, XTM.WBSps.ca#142; user,
//! 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's DSP, wrapped as an insert
//! by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the
//! XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).
//!
//! The signal, per channel:
//!
//! 1. The sweep: a sine LFO of RATE (0.02 … 10 Hz) moves the delay between DELAY and DELAY + DEPTH (DELAY 0.1 … 10 ms,
//!    DEPTH 0 … 10 ms; the sum at most 10 ms). With WIDE in, the second channel's LFO is a quarter turn behind.
//! 2. The fractional delay: the line read between the samples by a 3rd-order Lagrange interpolator (four samples;
//!    the interpolator of the M423 Long Delay), so the sweep is smooth and a delay of 0.73 ms is 0.73 ms.
//! 3. FEEDBACK (−95 … +95 %): the delayed signal fed back into the line. + deepens the notches into peaks between
//!    them; − moves the peaks onto the notches' places (the hollow sound).
//! 4. The output: (1 − MIX) × the input + MIX × the delayed (MIX 50 %: equal, the deepest notches).
//!
//! The notches: with MIX 50 % and no feedback, the comb 1 + z^−τ cancels at f = (2k + 1) / 2τ, so the first notch
//! sweeps between 1 / (2 (DELAY + DEPTH)) and 1 / (2 DELAY): the face prints that range.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of DELAY, ms: the short end of the sweep.
pub const DELAY_MS: (f32, f32) = (0.1, 10.0);
/// The range of DEPTH, ms: how much longer the long end is.
pub const DEPTH_MS: (f32, f32) = (0.0, 10.0);
/// The range of RATE, Hz: the speed of the sweep.
pub const RATE_HZ: (f32, f32) = (0.02, 10.0);
/// The range of FEEDBACK, %.
pub const FEEDBACK_PCT: (f32, f32) = (-95.0, 95.0);
/// The range of MIX, %: 0 dry, 100 wet.
pub const MIX_PCT: (f32, f32) = (0.0, 100.0);
/// The longest delay, ms. Why: DELAY + DEPTH stops here.
pub const MAX_MS: f32 = 10.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// The four 3rd-order Lagrange weights for reading `mu` (0 … 3) samples after the first of four. Why: the fractional
/// read; exact at whole samples, DC gain 1 (Laakso et al. 1996; the M423's).
pub fn lagrange(mu: f64) -> [f64; 4] {
    let (d0, d1, d2, d3) = (mu, mu - 1.0, mu - 2.0, mu - 3.0);
    [-d1 * d2 * d3 / 6.0, d0 * d2 * d3 / 2.0, -d0 * d1 * d3 / 2.0, d0 * d1 * d2 / 6.0]
}

/// The M427: its controls, the lines, the LFO and the meters.
pub struct M427 {
    insert: bool,
    delay_ms: f32,
    depth_ms: f32,
    rate_hz: f32,
    feedback_pct: f32,
    mix_pct: f32,
    wide: bool,
    shape: (u32, usize),
    lines: Vec<Vec<f32>>,
    w: usize,
    /// the LFO's phase, turns (0 … 1)
    phase: f64,
    /// the delay of the first channel now, ms (the meter)
    now_ms: f32,
}

impl Default for M427 {
    fn default() -> M427 {
        M427::new()
    }
}

impl M427 {
    /// In, DELAY 1 ms, DEPTH 3 ms, RATE 0.25 Hz, FEEDBACK +50 %, MIX 50 %, WIDE in. Why: the classic jet sweep.
    pub fn new() -> M427 {
        M427 { insert: true, delay_ms: 1.0, depth_ms: 3.0, rate_hz: 0.25, feedback_pct: 50.0, mix_pct: 50.0, wide: true, shape: (0, 0), lines: Vec::new(), w: 0, phase: 0.0, now_ms: 1.0 }
    }

    /// The sweep's range, ms: DELAY … DELAY + DEPTH, at most 10. Why: the face prints it, the tests check it.
    pub fn range_ms(&self) -> (f32, f32) {
        (self.delay_ms, (self.delay_ms + self.depth_ms).min(MAX_MS))
    }

    /// The first notch's range, Hz (MIX 50 %, no feedback): 1 / 2τ at each end. Why: the face prints it.
    pub fn notch_range_hz(&self) -> (f32, f32) {
        let (a, b) = self.range_ms();
        (500.0 / b, 500.0 / a)
    }

    /// Sets the LFO's phase (turns). Why: the tests freeze the sweep at one end.
    pub fn set_phase(&mut self, turns: f64) {
        self.phase = turns.rem_euclid(1.0);
    }

    fn shape(&mut self, rate: u32, chans: usize) {
        if (rate, chans) == self.shape {
            return;
        }
        self.shape = (rate, chans);
        let len = (MAX_MS as f64 * 1e-3 * rate as f64).ceil() as usize + 8;
        self.lines = vec![vec![0.0; len]; chans];
        self.w = 0;
    }

    /// Flanges `chans` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() {
            return;
        }
        if !self.insert {
            return;
        }
        self.shape(sample_rate, chans.len());
        let fs = sample_rate as f64;
        let len = self.lines[0].len();
        let (lo, hi) = self.range_ms();
        let (lo, span) = (lo as f64, (hi - lo) as f64);
        let step = self.rate_hz as f64 / fs;
        let fb = self.feedback_pct / 100.0;
        let (wet, dry) = (self.mix_pct / 100.0, 1.0 - self.mix_pct / 100.0);
        let n = chans[0].len();
        for i in 0..n {
            for (ch, c) in chans.iter_mut().enumerate() {
                let ph = self.phase - if self.wide && ch % 2 == 1 { 0.25 } else { 0.0 };
                // 0 … 1 over the sweep: (1 − cos) / 2, so phase 0 is DELAY and phase 0.5 is DELAY + DEPTH
                let u = 0.5 - 0.5 * (std::f64::consts::TAU * ph).cos();
                let ms = lo + span * u;
                if ch == 0 {
                    self.now_ms = ms as f32;
                }
                // read τ samples ago: the four samples around it, the Lagrange weights at mu = 1 + frac
                let d = ms * 1e-3 * fs;
                let base = d.floor() as usize;
                let frac = d - base as f64;
                let line = &self.lines[ch];
                // samples at w − (base − 1), w − base, w − (base + 1), w − (base + 2): the read is mu = 1 + frac in
                let at = |back: isize| line[((self.w as isize - back).rem_euclid(len as isize)) as usize] as f64;
                let wt = lagrange(1.0 + frac);
                let y = wt[0] * at(base as isize - 1) + wt[1] * at(base as isize) + wt[2] * at(base as isize + 1) + wt[3] * at(base as isize + 2);
                let y = y as f32;
                let x = c[i];
                self.lines[ch][self.w] = x + fb * y;
                c[i] = dry * x + wet * y;
            }
            self.w = (self.w + 1) % len;
            self.phase = (self.phase + step) % 1.0;
        }
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "delay_ms": self.delay_ms, "depth_ms": self.depth_ms, "rate_hz": self.rate_hz, "feedback_pct": self.feedback_pct, "mix_pct": self.mix_pct, "wide": self.wide})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let (mut ins, mut dl, mut dp, mut r, mut f, mut m, mut w) = (self.insert, self.delay_ms, self.depth_ms, self.rate_hz, self.feedback_pct, self.mix_pct, self.wide);
        for (k, v) in c {
            match k.as_str() {
                "insert" => ins = flag(k, v)?,
                "delay_ms" => dl = num(k, v, DELAY_MS)?,
                "depth_ms" => dp = num(k, v, DEPTH_MS)?,
                "rate_hz" => r = num(k, v, RATE_HZ)?,
                "feedback_pct" => f = num(k, v, FEEDBACK_PCT)?,
                "mix_pct" => m = num(k, v, MIX_PCT)?,
                "wide" => w = flag(k, v)?,
                _ => return Err(format!("M427 has no setting '{k}'")),
            }
        }
        (self.insert, self.delay_ms, self.depth_ms, self.rate_hz, self.feedback_pct, self.mix_pct, self.wide) = (ins, dl, dp, r, f, m, w);
        Ok(())
    }

    /// The meters: `delay_ms` (now), `lo_ms` / `hi_ms` (the sweep), `notch_lo_hz` / `notch_hi_hz` (the first notch's
    /// range), `lamp` (IN).
    pub fn meters(&self) -> Value {
        let (lo, hi) = self.range_ms();
        let (nl, nh) = self.notch_range_hz();
        json!({"delay_ms": self.now_ms, "lo_ms": lo, "hi_ms": hi, "notch_lo_hz": nl, "notch_hi_hz": nh, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(m: &mut M427, v: Value) {
        m.set(v.as_object().unwrap()).unwrap();
    }

    /// The level (dB) a sine of `hz` leaves `m` at, after 0.2 s to settle; the sweep frozen at `phase` (RATE at its
    /// lowest, so it moves less than 0.05 % of the sweep in the test).
    fn gain_db(m: &mut M427, hz: f32, phase: f64) -> f32 {
        m.set_phase(phase);
        let n = 48000 / 2;
        let mut x: Vec<f32> = (0..n).map(|i| (std::f32::consts::TAU * hz * i as f32 / 48000.0).sin()).collect();
        for c in x.chunks_mut(256) {
            m.process(48000, &mut [c]);
        }
        let tail = &x[9600..];
        let rms = (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt();
        20.0 * (rms * std::f32::consts::SQRT_2).log10()
    }

    #[test]
    fn notch_sweep_matches_the_set_range() {
        // The done-when of XTM.WBSps.ca#142: DELAY 0.73 ms, DEPTH 4.1 ms, MIX 50 %, no feedback. At the sweep's two ends
        // (phase 0: 0.73 ms; phase 0.5: 4.83 ms) the first notch is where 1 / 2τ puts it (684.9 Hz, 103.5 Hz), at
        // least 40 dB deep (the fractional delay: 35.04 and 231.84 samples), and an octave off it the comb is near +3 dB.
        let mut m = M427::new();
        set(&mut m, json!({"delay_ms": 0.73, "depth_ms": 4.1, "mix_pct": 50.0, "feedback_pct": 0.0, "rate_hz": 0.02, "wide": false}));
        let (nl, nh) = m.notch_range_hz();
        assert!((nh - 684.93).abs() < 0.01 && (nl - 103.52).abs() < 0.01, "{nl} … {nh}");
        for (phase, notch) in [(0.0, nh), (0.5, nl)] {
            let deep = gain_db(&mut m, notch, phase);
            assert!(deep < -40.0, "phase {phase}: the notch at {notch} Hz is {deep:.1} dB");
            let peak = gain_db(&mut m, 2.0 * notch, phase);
            assert!(peak > -0.5, "phase {phase}: between the notches {peak:.1} dB");
        }
        // the delay meter walks the whole range in one LFO period, and no further
        set(&mut m, json!({"rate_hz": 2.0}));
        m.set_phase(0.0);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let mut buf = vec![0.0f32; 64];
        for _ in 0..(24000 / 64 + 1) {
            m.process(48000, &mut [&mut buf]);
            let d = m.meters()["delay_ms"].as_f64().unwrap() as f32;
            lo = lo.min(d);
            hi = hi.max(d);
        }
        assert!((lo - 0.73).abs() < 0.01 && (hi - 4.83).abs() < 0.01, "{lo} … {hi}");
    }

    #[test]
    fn feedback_deepens_and_inverts() {
        // +80 %: between the notches the comb peaks (> +6 dB); −80 %: the peaks sit where the + notches were
        let mut m = M427::new();
        set(&mut m, json!({"delay_ms": 1.0, "depth_ms": 0.0, "mix_pct": 50.0, "feedback_pct": 80.0, "rate_hz": 0.02}));
        assert!(gain_db(&mut m, 1000.0, 0.0) > 6.0, "+: a peak at 1 / τ");
        set(&mut m, json!({"feedback_pct": -80.0}));
        assert!(gain_db(&mut m, 500.0, 0.0) > 6.0, "−: a peak at 1 / 2τ, where the notch was");
    }

    #[test]
    fn lagrange_and_out() {
        assert_eq!(lagrange(1.0), [0.0, 1.0, 0.0, 0.0]);
        assert!((lagrange(1.5).iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let mut m = M427::new();
        set(&mut m, json!({"insert": false}));
        let mut x = vec![0.5f32; 480];
        m.process(48000, &mut [&mut x]);
        assert!(x.iter().all(|v| *v == 0.5));
        assert!(m.set(json!({"delay_ms": 20.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"feedback_pct": -99.0}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["delay_ms"], json!(1.0));
        set(&mut m, json!({"delay_ms": 8.0, "depth_ms": 5.0}));
        assert_eq!(m.range_ms(), (8.0, 10.0), "DELAY + DEPTH stops at 10 ms");
    }
}
