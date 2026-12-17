// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M404F FIR Filter: any finite impulse response up to 16384 taps on a flow (1 … 64 channels; DSP audit
//! 2026-12-13, issue #143).
//!
//!   SOURCE   DESIGN: a linear-phase high or low pass, a windowed sinc (Kaiser window, β 0 … 14), 15 … 16383 taps;
//!            or IMPORT: coefficients as text (numbers apart by spaces, commas or lines; `#` starts a comment) or a
//!            WAV file (PCM 16 / 24 / 32 bit or float 32 / 64; its first channel), at most 16384
//!   GAIN     −24 … +24 dB on the coefficients
//!
//! The convolution: uniformly partitioned overlap-save (the AEC-1's, Plugin-Core inserts/src/aec.rs): blocks of
//! 256 samples, a 512-point FFT (rustfft, f64), the response in partitions of 256 and a delay line of the input's
//! spectra. Latency: one block (256 samples) more than the filter's own delay; `meters` reports both (a designed
//! filter's own delay: (taps − 1) / 2, the linear phase).
//!
//! Why: a measured loudspeaker or room correction is an impulse response; a linear-phase split has no phase error.

mod wav;

use rustfft::num_complex::Complex64;
use rustfft::{Fft, FftPlanner};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;
use std::sync::Arc;

pub use wav::{parse_text, parse_wav};

/// The most taps.
pub const MAX_TAPS: usize = 16384;
/// The block: the samples between two FFTs, and the latency of the convolution.
pub const BLOCK: usize = 256;
/// The FFT size: two blocks.
const N: usize = 2 * BLOCK;
/// The most channels. Why: the Tap's flows are 1 … 64 channels.
const MAX_CH: usize = 64;

/// What the coefficients come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The designer's low pass.
    LowPass,
    /// The designer's high pass.
    HighPass,
    /// The imported coefficients.
    Import,
}

impl Kind {
    /// The settings word: lp, hp, import.
    pub fn word(self) -> &'static str {
        match self {
            Kind::LowPass => "lp",
            Kind::HighPass => "hp",
            Kind::Import => "import",
        }
    }
}

/// Gives I0(x), the modified Bessel function of order 0 (its series). Why: the Kaiser window.
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, mut k) = (1.0, 1.0, 1.0);
    while term > 1e-17 * sum {
        term *= (x / (2.0 * k)).powi(2);
        sum += term;
        k += 1.0;
    }
    sum
}

/// Gives a linear-phase windowed-sinc low or high pass: `taps` (odd) coefficients, cut-off `hz` (−6 dB) at `rate`,
/// Kaiser window `beta`. A high pass is the low pass taken from a unit impulse at the centre (spectral inversion).
/// The low pass is scaled to 0 dB at DC.
///
/// Why: the designer of issue #143 ("linear-phase HP/LP designer (windowed sinc)").
pub fn design(kind: Kind, hz: f64, taps: usize, beta: f64, rate: f64) -> Vec<f64> {
    let n = (taps.clamp(3, MAX_TAPS - 1)) | 1;
    let m = (n - 1) as f64 / 2.0;
    let fc = (hz / rate).clamp(1e-6, 0.4999);
    let i0b = bessel_i0(beta);
    let mut h: Vec<f64> = (0..n)
        .map(|i| {
            let t = i as f64 - m;
            let sinc = if t == 0.0 { 2.0 * fc } else { (2.0 * PI * fc * t).sin() / (PI * t) };
            let r = t / m;
            sinc * bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b
        })
        .collect();
    let dc: f64 = h.iter().sum();
    h.iter_mut().for_each(|v| *v /= dc);
    if kind == Kind::HighPass {
        h.iter_mut().for_each(|v| *v = -*v);
        h[n / 2] += 1.0;
    }
    h
}

/// The response, in partitions: each the FFT of BLOCK taps padded to N.
struct Response {
    parts: Vec<Vec<Complex64>>,
}

/// One channel's state: the last two blocks of input, the ring of input spectra, the output block, the fill.
struct Chan {
    input: Vec<f64>,
    fdl: Vec<Vec<Complex64>>,
    pos: usize,
    out: Vec<f64>,
}

/// The M404F FIR Filter.
pub struct M404F {
    /// IN: false is straight through, with no latency.
    pub on: bool,
    /// What the coefficients come from.
    pub kind: Kind,
    /// The designer's cut-off (−6 dB), Hz.
    pub hz: f64,
    /// The designer's length, taps (odd).
    pub taps: usize,
    /// The designer's Kaiser window, β 0 … 14.
    pub beta: f64,
    /// The gain on the coefficients, −24 … +24 dB.
    pub gain_db: f64,
    /// the imported coefficients (kept as given; `kind` Import runs them)
    imported: Vec<f64>,
    /// the name of the import (a file name), for the screen
    pub name: String,
    rate: u32,
    /// the coefficients running (gain applied)
    h: Vec<f64>,
    resp: Response,
    chans: Vec<Chan>,
    fill: usize,
    fwd: Arc<dyn Fft<f64>>,
    inv: Arc<dyn Fft<f64>>,
    /// FFT work space
    buf: Vec<Complex64>,
    acc: Vec<Complex64>,
    scratch: Vec<Complex64>,
}

impl Default for M404F {
    fn default() -> Self {
        M404F::new()
    }
}

/// Gives the number in `v` if it is in lo … hi. Why: every control is checked.
fn num(k: &str, v: &Value, lo: f64, hi: f64) -> Result<f64, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))?;
    if (lo..=hi).contains(&x) {
        Ok(x)
    } else {
        Err(format!("{k} must be {lo} … {hi}"))
    }
}

impl M404F {
    /// Makes a linear-phase low pass at 20 kHz, 255 taps, Kaiser β 8, IN. Why: put on a flow it changes only the
    /// top of the band (and adds its latency, reported).
    pub fn new() -> M404F {
        let mut planner = FftPlanner::new();
        let (fwd, inv) = (planner.plan_fft_forward(N), planner.plan_fft_inverse(N));
        let sc = fwd.get_inplace_scratch_len().max(inv.get_inplace_scratch_len());
        M404F {
            on: true, kind: Kind::LowPass, hz: 20000.0, taps: 255, beta: 8.0, gain_db: 0.0, imported: Vec::new(), name: String::new(),
            rate: 0, h: Vec::new(), resp: Response { parts: Vec::new() }, chans: Vec::new(), fill: 0,
            fwd, inv, buf: vec![Complex64::default(); N], acc: vec![Complex64::default(); N], scratch: vec![Complex64::default(); sc],
        }
    }

    /// Gives the coefficients that run now (gain applied). Why: the tests and the face's curve.
    pub fn coefficients(&self) -> &[f64] {
        &self.h
    }

    /// Makes the coefficients from the source at the known rate, and their partitions. The input history is kept
    /// when the number of partitions stays. Why: after a change or a new rate.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let g = 10f64.powf(self.gain_db / 20.0);
        let mut h = match self.kind {
            Kind::Import if !self.imported.is_empty() => self.imported.clone(),
            Kind::Import => vec![1.0],
            k => design(k, self.hz, self.taps, self.beta, self.rate as f64),
        };
        h.iter_mut().for_each(|v| *v *= g);
        let p = h.len().div_ceil(BLOCK).max(1);
        let mut parts = Vec::with_capacity(p);
        for chunk in h.chunks(BLOCK) {
            let mut b = vec![Complex64::default(); N];
            for (d, s) in b.iter_mut().zip(chunk) {
                d.re = *s;
            }
            self.fwd.process_with_scratch(&mut b, &mut self.scratch);
            parts.push(b);
        }
        if parts.is_empty() {
            parts.push(vec![Complex64::default(); N]);
        }
        let keep = self.resp.parts.len() == parts.len();
        self.resp = Response { parts };
        self.h = h;
        if !keep {
            for c in &mut self.chans {
                c.fdl = vec![vec![Complex64::default(); N]; p];
                c.pos = 0;
            }
        }
    }

    /// Fits the channel states to `n` channels. Why: a flow of a new width starts from rest.
    fn fit(&mut self, n: usize) {
        if self.chans.len() != n {
            let p = self.resp.parts.len().max(1);
            self.chans = (0..n.min(MAX_CH)).map(|_| Chan { input: vec![0.0; N], fdl: vec![vec![Complex64::default(); N]; p], pos: 0, out: vec![0.0; BLOCK] }).collect();
            self.fill = 0;
        }
    }

    /// Runs one block of channel `c`: the newest BLOCK inputs (at the end of `input`) in, BLOCK outputs to `out`.
    /// Why: overlap-save, partitioned: Y = Σ_p H_p · X_(now − p), the last BLOCK of its inverse are valid.
    fn block(&mut self, c: usize) {
        let ch = &mut self.chans[c];
        for (b, x) in self.buf.iter_mut().zip(&ch.input) {
            *b = Complex64::new(*x, 0.0);
        }
        self.fwd.process_with_scratch(&mut self.buf, &mut self.scratch);
        let p = self.resp.parts.len();
        ch.pos = (ch.pos + 1) % p;
        ch.fdl[ch.pos].copy_from_slice(&self.buf);
        self.acc.iter_mut().for_each(|a| *a = Complex64::default());
        for (k, h) in self.resp.parts.iter().enumerate() {
            let x = &ch.fdl[(ch.pos + p - k) % p];
            for ((a, hh), xx) in self.acc.iter_mut().zip(h).zip(x) {
                *a += hh * xx;
            }
        }
        self.inv.process_with_scratch(&mut self.acc, &mut self.scratch);
        for (o, a) in ch.out.iter_mut().zip(&self.acc[BLOCK..]) {
            *o = a.re / N as f64;
        }
        ch.input.copy_within(BLOCK.., 0);
    }

    /// Runs planar audio in place, BLOCK samples late (nothing while out: straight through, no latency).
    /// Why: the Dsp trait's process.
    pub fn process(&mut self, rate: u32, chans: &mut [&mut [f32]]) {
        if rate != self.rate && rate > 0 {
            self.rate = rate;
            self.chans.clear();
            self.resp.parts.clear();
            self.design();
        }
        if !self.on || chans.is_empty() || self.rate == 0 {
            return;
        }
        self.fit(chans.len());
        let frames = chans[0].len();
        let n = self.chans.len();
        for i in 0..frames {
            for c in 0..n {
                let x = chans[c][i] as f64;
                let ch = &mut self.chans[c];
                ch.input[BLOCK + self.fill] = x;
                chans[c][i] = ch.out[self.fill] as f32;
            }
            self.fill += 1;
            if self.fill == BLOCK {
                self.fill = 0;
                for c in 0..n {
                    self.block(c);
                }
            }
        }
    }

    /// Gives the latency the convolution adds, samples (one block). Why: issue #143: "latency is reported".
    pub fn latency(&self) -> usize {
        if self.on { BLOCK } else { 0 }
    }

    /// Gives the filter's own delay, samples: (taps − 1) / 2 for a designed (linear-phase) one, the peak of an
    /// imported one. Why: what lines up with the picture is the latency and this.
    pub fn group_delay(&self) -> usize {
        match self.kind {
            Kind::Import => self.h.iter().enumerate().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())).map_or(0, |(i, _)| i),
            _ => self.h.len().saturating_sub(1) / 2,
        }
    }

    /// Gives the settings: insert, type (lp / hp / import), hz, taps, beta, gain_db, name, the imported coefficients
    /// as `coefs` (text, only when the source is import), and read only: `running` (taps running), `latency_ms`,
    /// `delay_ms` (the filter's own). Why: racks.json keeps them and gives them back; the face's screen.
    pub fn settings(&self) -> Value {
        let ms = |n: usize| if self.rate > 0 { (n as f64 * 1000.0 / self.rate as f64 * 100.0).round() / 100.0 } else { 0.0 };
        let mut v = json!({"insert": self.on, "type": self.kind.word(), "hz": self.hz, "taps": self.taps, "beta": self.beta, "gain_db": self.gain_db, "name": self.name,
            "running": self.h.len(), "latency_ms": ms(self.latency()), "delay_ms": ms(self.group_delay())});
        if self.kind == Kind::Import {
            v["coefs"] = json!(self.imported.iter().map(|c| format!("{c:e}")).collect::<Vec<_>>().join(" "));
        }
        v
    }

    /// Changes controls; nothing changes when one is wrong. `coefs`: coefficients as text; `wav`: a WAV file in
    /// base64 (either makes the source import). Why: the face imports a file, the store gives back `coefs`.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let (mut on, mut kind, mut hz, mut taps, mut beta, mut gain, mut name) = (self.on, self.kind, self.hz, self.taps, self.beta, self.gain_db, self.name.clone());
        let mut imported: Option<Vec<f64>> = None;
        for (k, v) in c {
            match k.as_str() {
                "insert" => on = v.as_bool().ok_or("insert must be true or false")?,
                "type" => {
                    kind = match v.as_str() {
                        Some("lp") => Kind::LowPass,
                        Some("hp") => Kind::HighPass,
                        Some("import") => Kind::Import,
                        _ => return Err("type must be lp, hp or import".into()),
                    }
                }
                "hz" => hz = num(k, v, 10.0, 22000.0)?,
                "taps" => taps = (num(k, v, 15.0, (MAX_TAPS - 1) as f64)?.round() as usize) | 1,
                "beta" => beta = num(k, v, 0.0, 14.0)?,
                "gain_db" => gain = num(k, v, -24.0, 24.0)?,
                "name" => name = v.as_str().ok_or("name must be text")?.chars().take(64).collect(),
                "running" | "latency_ms" | "delay_ms" => {} // read only
                "coefs" => imported = Some(parse_text(v.as_str().ok_or("coefs must be text")?)?),
                "wav" => imported = Some(parse_wav(&wav::base64(v.as_str().ok_or("wav must be base64 text")?)?)?),
                _ => return Err(format!("M404F has no control '{k}'")),
            }
        }
        if let Some(h) = imported {
            if h.is_empty() || h.len() > MAX_TAPS {
                return Err(format!("an import is 1 … {MAX_TAPS} coefficients (this one {})", h.len()));
            }
            if c.get("type").is_none() {
                kind = Kind::Import;
            }
            self.imported = h;
        }
        (self.on, self.kind, self.hz, self.taps, self.beta, self.gain_db, self.name) = (on, kind, hz, taps, beta, gain, name);
        self.design();
        Ok(())
    }

    /// Gives the meters: lamp (IN), taps running, latency (samples, ms), the filter's own delay (samples).
    /// Why: issue #143's "latency is reported"; the face's screen.
    pub fn meters(&self) -> Value {
        let ms = |s: usize| if self.rate > 0 { (s as f64 * 1000.0 / self.rate as f64 * 100.0).round() / 100.0 } else { 0.0 };
        json!({"lamp": self.on, "taps": self.h.len(), "latency": self.latency(), "latency_ms": ms(self.latency()), "delay": self.group_delay(), "delay_ms": ms(self.group_delay())})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gives `n` samples of noise from a small generator. Why: repeatable without a dependency.
    fn noise(n: usize, seed: u64) -> Vec<f32> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((s >> 33) as f64 / (1u64 << 31) as f64 - 1.0) as f32 * 0.5
            })
            .collect()
    }

    /// Gives the direct convolution of `x` with `h`, f64. Why: the known answer.
    fn direct(x: &[f32], h: &[f64]) -> Vec<f64> {
        (0..x.len()).map(|n| h.iter().enumerate().take(n + 1).map(|(k, c)| c * x[n - k] as f64).sum()).collect()
    }

    /// The issue's known answer: the output equals the direct convolution, BLOCK samples late, to −120 dB of its
    /// peak, for 16384 imported taps (decaying noise, a room), in uneven blocks, two channels; the latency reported
    /// is BLOCK.
    #[test]
    fn equals_direct_convolution_to_minus_120_db() {
        for taps in [1, 255, 256, 257, 3000, MAX_TAPS] {
            let h: Vec<f64> = noise(taps, 7).iter().enumerate().map(|(i, v)| *v as f64 * (-(i as f64) / 3000.0).exp()).collect();
            let mut m = M404F::new();
            let text = h.iter().map(|c| format!("{c:e}")).collect::<Vec<_>>().join("\n");
            m.set(json!({"coefs": text}).as_object().unwrap()).unwrap();
            let x = [noise(20000, 1), noise(20000, 2)];
            let mut y = x.clone();
            let mut at = 0;
            for len in [1usize, 100, 511, 64, 3000].iter().cycle() {
                if at >= y[0].len() {
                    break;
                }
                let e = (at + len).min(y[0].len());
                let (a, b) = y.split_at_mut(1);
                m.process(48000, &mut [&mut a[0][at..e], &mut b[0][at..e]]);
                at = e;
            }
            assert_eq!(m.latency(), BLOCK);
            for c in 0..2 {
                let want = direct(&x[c], m.coefficients());
                let peak = want.iter().fold(0.0f64, |a, v| a.max(v.abs()));
                let err = (BLOCK..x[c].len()).map(|n| (y[c][n] as f64 - want[n - BLOCK]).abs()).fold(0.0f64, f64::max);
                let db = 20.0 * (err / peak).log10();
                assert!(db < -120.0, "{taps} taps ch {c}: {db:.1} dB");
                assert!(y[c][..BLOCK].iter().all(|v| *v == 0.0));
            }
        }
    }

    /// The designer: a linear-phase low pass is symmetric, −6.02 dB at its cut-off, flat (± 0.01 dB) below it and
    /// under −80 dB above it, out of its transition band (Kaiser β 8: about 5.0 / taps of the rate each side);
    /// a high pass the mirror. 48 kHz, 1023 taps, 1 kHz.
    #[test]
    fn designer_is_linear_phase_and_meets_its_corner() {
        let rate = 48000.0;
        let resp = |h: &[f64], f: f64| {
            let w = 2.0 * PI * f / rate;
            let (r, i) = h.iter().enumerate().fold((0.0, 0.0), |(r, i), (n, c)| (r + c * (w * n as f64).cos(), i - c * (w * n as f64).sin()));
            10.0 * (r * r + i * i).log10()
        };
        let tw = 5.0 / 1023.0 * rate;
        for kind in [Kind::LowPass, Kind::HighPass] {
            let h = design(kind, 1000.0, 1023, 8.0, rate);
            assert_eq!(h.len(), 1023);
            assert!(h.iter().zip(h.iter().rev()).all(|(a, b)| (a - b).abs() < 1e-15), "symmetric");
            assert!((resp(&h, 1000.0) + 6.02).abs() < 0.05, "{:?} at the corner {:.3}", kind, resp(&h, 1000.0));
            let (pass, stop) = if kind == Kind::LowPass { ((20.0, 1000.0 - tw), (1000.0 + tw, 23900.0)) } else { ((1000.0 + tw, 23900.0), (20.0, 1000.0 - tw)) };
            for k in 0..=200 {
                let t = k as f64 / 200.0;
                let fp = pass.0 * (pass.1 / pass.0).powf(t);
                let fs = stop.0 * (stop.1 / stop.0).powf(t);
                assert!(resp(&h, fp).abs() < 0.01, "{kind:?} pass {fp:.0} Hz: {:.4}", resp(&h, fp));
                assert!(resp(&h, fs) < -80.0, "{kind:?} stop {fs:.0} Hz: {:.1}", resp(&h, fs));
            }
        }
    }

    /// The meters report the latency (BLOCK, in ms at the rate) and a designed filter's own delay ((taps − 1) / 2).
    #[test]
    fn latency_is_reported() {
        let mut m = M404F::new();
        m.set(json!({"type": "hp", "hz": 80.0, "taps": 4095}).as_object().unwrap()).unwrap();
        m.process(48000, &mut [&mut [0f32; 10][..]]);
        let v = m.meters();
        assert_eq!(v["latency"], json!(256));
        assert_eq!(v["latency_ms"], json!(5.33));
        assert_eq!(v["delay"], json!(2047));
        assert_eq!(v["taps"], json!(4095));
    }

    /// A WAV import (24-bit PCM, two channels: the first is taken) gives its samples as coefficients.
    #[test]
    fn imports_a_wav() {
        let h = [0.5f64, -0.25, 0.125, 0.0, -1.0 + 1.0 / 8388608.0];
        let mut data = Vec::new();
        for v in h {
            let s = (v * 8388608.0).round() as i32;
            data.extend_from_slice(&s.to_le_bytes()[..3]);
            data.extend_from_slice(&[0x11, 0x22, 0x33]);
        }
        let wav = wav::tests_make(1, 2, 24, 48000, &data);
        let got = parse_wav(&wav).unwrap();
        assert_eq!(got.len(), h.len());
        assert!(got.iter().zip(h).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?}");
        let mut m = M404F::new();
        m.set(json!({"wav": wav::tests_b64(&wav), "name": "ROOM.WAV"}).as_object().unwrap()).unwrap();
        assert_eq!(m.kind, Kind::Import);
        assert_eq!(m.settings()["name"], json!("ROOM.WAV"));
    }

    /// Settings round-trip (an import too, by its `coefs`); a wrong control or too many taps changes nothing.
    #[test]
    fn settings_round_trip_and_are_checked() {
        let mut m = M404F::new();
        m.set(json!({"coefs": "# a room\n1, 0.5 0.25\n-0.125", "gain_db": -3.0}).as_object().unwrap()).unwrap();
        let mut n = M404F::new();
        n.set(m.settings().as_object().unwrap()).unwrap();
        assert_eq!(n.settings(), m.settings());
        let before = n.settings();
        let big = vec!["0.1"; MAX_TAPS + 1].join(" ");
        for bad in [json!({"coefs": big}), json!({"type": "bp"}), json!({"taps": 20000}), json!({"q": 1}), json!({"coefs": "1 x 2"})] {
            assert!(n.set(bad.as_object().unwrap()).is_err());
            assert_eq!(n.settings(), before);
        }
    }

    /// OUT is straight through with no latency.
    #[test]
    fn out_is_straight_through() {
        let mut m = M404F::new();
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let x = noise(1000, 3);
        let mut y = x.clone();
        m.process(48000, &mut [&mut y[..]]);
        assert_eq!(x, y);
        assert_eq!(m.latency(), 0);
    }
}
