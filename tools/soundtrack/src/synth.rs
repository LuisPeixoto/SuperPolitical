//! The instruments. Nothing here is a recording: every sound is computed.
//!
//! Two families. *Lines* (bows, winds, brass, reeds, voices) sum harmonics whose strength follows the resonances of a
//! body, so vibrato makes each harmonic breathe as it does in wood. *Struck* sounds (piano, guitar, bars, skins, metal)
//! sum partials that ring and die at their own pace.

use crate::dsp::{Biquad, Rng, Stereo, SR};
use crate::score::{Clock, Note};
use std::f32::consts::PI;

pub fn hz(n: f32) -> f32 {
    440.0 * 2f32.powf((n - 69.0) / 12.0)
}

// ---------------------------------------------------------------------------------------------------- lines

/// A resonance of the body: centre in Hz, gain in dB, width in octaves.
type Peak = (f32, f32, f32);

#[derive(Clone)]
pub struct Reed {
    /// How fast the harmonics fall, in powers of their number, played softly and loudly.
    pub tilt: (f32, f32),
    /// How much of the even harmonics is heard.
    pub even: f32,
    pub body: &'static [Peak],
    /// Above this frequency the sound falls by 12 dB each octave, softly and loudly.
    pub top: (f32, f32),
    pub attack: f32,
    pub release: f32,
    pub glide: f32,
    /// Vibrato: speed in Hz, depth in cents, seconds until it blooms, share of tremor in the volume.
    pub vib: (f32, f32, f32, f32),
    /// Air or bow noise: amount, centre, width (Q).
    pub noise: (f32, f32, f32),
    pub players: usize,
    /// How far apart the players are in tune, in cents, and on the stage.
    pub spread: (f32, f32),
}

const CELLO: &[Peak] = &[(110.0, 3.0, 0.4), (225.0, 5.0, 0.3), (420.0, 4.0, 0.3), (620.0, -4.0, 0.25), (1050.0, 3.0, 0.4), (2300.0, 4.0, 0.5)];
const VIOLIN: &[Peak] = &[(285.0, 5.0, 0.25), (470.0, 5.0, 0.3), (750.0, -3.0, 0.3), (1200.0, 3.0, 0.35), (2700.0, 7.0, 0.55), (6000.0, -4.0, 0.6)];
const VIOLA: &[Peak] = &[(230.0, 5.0, 0.3), (370.0, 4.0, 0.3), (640.0, -3.0, 0.3), (1000.0, 4.0, 0.4), (2100.0, 4.0, 0.5)];
const BASS: &[Peak] = &[(70.0, 4.0, 0.4), (120.0, 4.0, 0.3), (260.0, 3.0, 0.4), (700.0, 1.0, 0.5)];
const HORN: &[Peak] = &[(340.0, 6.0, 0.7), (750.0, 2.0, 0.5), (1500.0, -3.0, 0.6)];
const TRUMPET: &[Peak] = &[(1150.0, 6.0, 0.7), (2300.0, 3.0, 0.5)];
const MUTED: &[Peak] = &[(400.0, -12.0, 1.0), (1600.0, 8.0, 0.4), (2700.0, 9.0, 0.4), (5000.0, 2.0, 0.5)];
const TROMBONE: &[Peak] = &[(520.0, 6.0, 0.8), (1100.0, 3.0, 0.6)];
const CLARINET: &[Peak] = &[(1500.0, 3.0, 0.5), (3200.0, 2.0, 0.6)];
const FLUTE: &[Peak] = &[(800.0, 2.0, 0.7)];
const BASSOON: &[Peak] = &[(460.0, 9.0, 0.45), (1150.0, 5.0, 0.4)];
const ACCORDION: &[Peak] = &[(600.0, 3.0, 0.6), (1700.0, 4.0, 0.7), (3500.0, 2.0, 0.5)];
const VOICE_AH: &[Peak] = &[(700.0, 11.0, 0.28), (1120.0, 9.0, 0.22), (2600.0, 9.0, 0.2), (3300.0, 5.0, 0.2), (1700.0, -8.0, 0.25)];
const VOICE_OO: &[Peak] = &[(380.0, 10.0, 0.35), (820.0, 5.0, 0.25), (1600.0, -10.0, 0.5), (2500.0, -4.0, 0.3)];

pub fn reed(name: &str) -> Reed {
    let base = Reed {
        tilt: (1.5, 1.0), even: 1.0, body: CELLO, top: (2200.0, 5000.0), attack: 0.07, release: 0.12, glide: 0.045,
        vib: (5.4, 16.0, 0.28, 0.06), noise: (0.010, 2600.0, 0.8), players: 1, spread: (0.0, 0.0),
    };
    match name {
        "cello" => Reed { attack: 0.085, release: 0.16, glide: 0.06, vib: (5.3, 20.0, 0.22, 0.08), noise: (0.012, 2200.0, 0.7), ..base },
        "violin" => Reed { body: VIOLIN, top: (3200.0, 7000.0), vib: (5.8, 20.0, 0.2, 0.07), ..base },
        "violins" => Reed { body: VIOLIN, top: (3000.0, 6500.0), attack: 0.13, release: 0.28, glide: 0.05, vib: (5.7, 15.0, 0.18, 0.05), noise: (0.010, 3600.0, 0.7), players: 8, spread: (9.0, 0.75), ..base },
        "violas" => Reed { body: VIOLA, top: (2400.0, 5000.0), attack: 0.15, release: 0.3, vib: (5.4, 13.0, 0.2, 0.05), players: 6, spread: (9.0, 0.7), ..base },
        "cellos" => Reed { body: CELLO, top: (1900.0, 4200.0), attack: 0.15, release: 0.3, vib: (5.2, 12.0, 0.2, 0.05), players: 5, spread: (8.0, 0.6), ..base },
        "basses" => Reed { body: BASS, tilt: (1.6, 1.2), top: (700.0, 1600.0), attack: 0.14, release: 0.3, vib: (4.8, 7.0, 0.3, 0.03), players: 3, spread: (6.0, 0.35), ..base },
        // Short, biting notes for the ostinatos.
        "spiccato" => Reed { body: VIOLA, tilt: (1.35, 0.95), top: (2600.0, 5500.0), attack: 0.014, release: 0.09, vib: (5.4, 3.0, 0.5, 0.0), noise: (0.035, 2800.0, 0.6), players: 6, spread: (9.0, 0.7), ..base },
        "horns" => Reed { body: HORN, tilt: (2.1, 1.15), top: (700.0, 2300.0), attack: 0.09, release: 0.2, glide: 0.035, vib: (4.8, 3.0, 0.5, 0.02), noise: (0.003, 900.0, 0.7), players: 4, spread: (7.0, 0.5), ..base },
        "trumpet" => Reed { body: TRUMPET, tilt: (1.5, 0.75), top: (2200.0, 6000.0), attack: 0.035, release: 0.1, glide: 0.025, vib: (5.4, 11.0, 0.35, 0.05), noise: (0.004, 2500.0, 0.7), ..base },
        "trumpets" => Reed { body: TRUMPET, tilt: (1.6, 0.8), top: (1900.0, 5500.0), attack: 0.04, release: 0.14, glide: 0.02, vib: (5.2, 5.0, 0.4, 0.03), noise: (0.004, 2500.0, 0.7), players: 3, spread: (6.0, 0.4), ..base },
        "muted" => Reed { body: MUTED, tilt: (1.15, 0.8), top: (3500.0, 7000.0), attack: 0.035, release: 0.11, glide: 0.05, vib: (5.1, 16.0, 0.3, 0.07), noise: (0.008, 3500.0, 0.8), ..base },
        "trombones" => Reed { body: TROMBONE, tilt: (1.7, 0.85), top: (900.0, 3400.0), attack: 0.055, release: 0.18, glide: 0.04, vib: (4.8, 3.0, 0.5, 0.02), noise: (0.003, 1200.0, 0.7), players: 3, spread: (6.0, 0.4), ..base },
        "clarinet" => Reed { body: CLARINET, tilt: (1.45, 1.05), even: 0.10, top: (1700.0, 3600.0), attack: 0.035, release: 0.09, glide: 0.02, vib: (5.0, 5.0, 0.4, 0.03), noise: (0.006, 2400.0, 0.6), ..base },
        "flute" => Reed { body: FLUTE, tilt: (2.5, 1.8), top: (2600.0, 4500.0), attack: 0.05, release: 0.12, glide: 0.025, vib: (5.2, 10.0, 0.25, 0.13), noise: (0.035, 2200.0, 0.5), ..base },
        "bassoon" => Reed { body: BASSOON, tilt: (1.3, 1.0), top: (1400.0, 3000.0), attack: 0.03, release: 0.09, glide: 0.02, vib: (5.0, 6.0, 0.4, 0.03), noise: (0.005, 1600.0, 0.7), ..base },
        "accordion" => Reed { body: ACCORDION, tilt: (1.05, 0.85), top: (3000.0, 5500.0), attack: 0.022, release: 0.06, glide: 0.001, vib: (5.0, 1.5, 0.6, 0.02), noise: (0.004, 3000.0, 0.7), players: 3, spread: (13.0, 0.35), ..base },
        "choir" => Reed { body: VOICE_AH, tilt: (1.5, 1.15), top: (2600.0, 4500.0), attack: 0.20, release: 0.4, glide: 0.09, vib: (5.3, 20.0, 0.25, 0.05), noise: (0.010, 2600.0, 0.6), players: 7, spread: (13.0, 0.85), ..base },
        "hum" => Reed { body: VOICE_OO, tilt: (1.7, 1.4), top: (1100.0, 1900.0), attack: 0.35, release: 0.7, glide: 0.09, vib: (5.0, 16.0, 0.3, 0.05), noise: (0.008, 1500.0, 0.6), players: 7, spread: (12.0, 0.9), ..base },
        "drone" => Reed { body: BASS, tilt: (1.3, 0.95), top: (400.0, 1500.0), attack: 0.9, release: 1.2, glide: 0.3, vib: (0.3, 6.0, 0.1, 0.10), noise: (0.006, 300.0, 0.6), players: 5, spread: (10.0, 0.8), ..base },
        _ => panic!("no such line instrument: {name}"),
    }
}

/// The answer of a body to each frequency, tabled by octave: 64 steps each, from 16 Hz up.
fn body(peaks: &[Peak]) -> Vec<f32> {
    (0..=720)
        .map(|i| {
            let o = 4.0 + i as f32 / 64.0;
            let db: f32 = peaks.iter().map(|(c, g, w)| g * (-((o - c.log2()) / w).powi(2)).exp()).sum();
            10f32.powf(db / 20.0)
        })
        .collect()
}

const BLOCK: usize = 32;

/// How many threads the whole program uses, the first one included. More than this has brought a computer down.
const THREADS: usize = 4;

/// Shares `n` pieces of work among the threads and gives the answers back in order. The only place that starts
/// threads: it is never called from inside itself, so `THREADS` is the total.
pub fn share<T: Send>(n: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let take = || {
        let mut done = vec![];
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                return done;
            }
            done.push((i, work(i)));
        }
    };
    let mut all = std::thread::scope(|sc| {
        let others: Vec<_> = (1..THREADS.min(n)).map(|_| sc.spawn(take)).collect();
        let mut all = take();
        others.into_iter().for_each(|h| all.extend(h.join().unwrap()));
        all
    });
    all.sort_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, t)| t).collect()
}

/// Plays a line, one note at a time, with every player of the section.
pub fn line(r: &Reed, notes: &[Note], clock: &Clock, dynamics: &(dyn Fn(f64) -> f32 + Sync), len: usize, seed: u64) -> Stereo {
    let mut out = Stereo::new(len);
    if notes.is_empty() {
        return out;
    }
    let place = |p: usize| {
        let x = if r.players > 1 { p as f32 / (r.players - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
        // Neighbours on the stage are not neighbours in tune.
        let cents = if r.players > 1 { r.spread.0 * (((p * 5 + 2) % r.players) as f32 / (r.players - 1) as f32 * 2.0 - 1.0) } else { 0.0 };
        (x * r.spread.1, cents)
    };
    let table = body(r.body);
    let all = share(r.players, |p| player(r, &table, notes, clock, dynamics, len, place(p).1, &mut Rng::new(seed * 64 + p as u64)));
    for (p, one) in all.iter().enumerate() {
        out.put(one, 0, place(p).0, 1.0 / (r.players as f32).sqrt());
    }
    out
}

fn player(r: &Reed, table: &[f32], notes: &[Note], clock: &Clock, dynamics: &(dyn Fn(f64) -> f32 + Sync), len: usize, cents: f32, rng: &mut Rng) -> Vec<f32> {
    struct Ev { on: f32, off: f32, n: f32, v: f32, tied: bool }
    let many = r.players > 1;
    let mut evs: Vec<Ev> = Vec::with_capacity(notes.len());
    let own = if many { rng.uni() * 0.018 } else { 0.0 };
    for n in notes {
        let jit = rng.bi() * if many { 0.012 } else { 0.005 };
        let on = (clock.at(n.t) as f32 + own + jit).max(0.0);
        let off = clock.at(n.t + n.d) as f32 + own;
        let tied = evs.last().map_or(false, |l| on - l.off < 0.030 && l.off - on < 0.2);
        if let Some(l) = evs.last_mut() {
            if tied { l.off = on } else { l.off = l.off.min(on - 0.004) }
        }
        evs.push(Ev { on, off: off.max(on + 0.03), n: n.n, v: n.v, tied });
    }
    // Same pitch twice is a new bow, not a longer note.
    let rate = r.vib.0 * (1.0 + 0.07 * rng.bi());
    let depth = r.vib.1 * (1.0 + 0.2 * rng.bi());
    let mut vph = rng.uni() * 2.0 * PI;
    let mut drift = 0f32;
    let mut drift_to = 0f32;
    let mut phase = rng.uni() as f64 * std::f64::consts::TAU;
    let mut env = 0f32;
    let mut press = 0f32;
    let mut amps = [0f32; 48];
    let mut goal = [0f32; 48];
    let shift: (Vec<f32>, Vec<f32>) = (0..48).map(|_| (rng.uni() * 2.0 * PI).sin_cos()).unzip();
    let logs: Vec<f32> = (1..=48).map(|h| (h as f32).log2()).collect();
    let mut nf = Biquad::bandpass(r.noise.1, r.noise.2);
    let mut out = vec![0f32; len];
    let dt = BLOCK as f32 / SR;
    let mut cur = 0usize;
    let mut f_prev = hz(evs[0].n);
    let mut g_prev = 0f32;
    for b in 0..len / BLOCK {
        let t = b as f32 * dt;
        while cur + 1 < evs.len() && t >= evs[cur + 1].on {
            cur += 1;
        }
        let e = &evs[cur];
        let since = t - e.on;
        let on = since >= 0.0 && t < e.off;
        // Pitch: from the note before, when the two are tied.
        let mut n = e.n;
        if e.tied && since < r.glide * 2.0 && cur > 0 {
            let x = (since / (r.glide * 2.0)).clamp(0.0, 1.0);
            let from = evs[cur - 1].n;
            let k = x * x * (3.0 - 2.0 * x);
            n = from + (e.n - from) * k;
        }
        if b % 64 == 0 {
            drift_to = rng.bi() * if many { 5.0 } else { 2.5 };
        }
        drift += (drift_to - drift) * 0.01;
        let bloom = ((since - r.vib.2 * 0.4) / r.vib.2.max(0.05)).clamp(0.0, 1.0);
        vph += 2.0 * PI * rate * (1.0 + 0.04 * drift * 0.2) * dt;
        let vib = vph.sin() * bloom;
        let f = hz(n + (cents + drift + vib * depth) / 100.0);
        // Volume and pressure: the player leans into a note and lets go near its end.
        let level = e.v * dynamics(t as f64);
        let long = e.off - e.on;
        let x = (since / long).clamp(0.0, 1.0);
        let swell = if long > 0.35 { 0.86 + 0.14 * (PI * x.powf(0.8)).sin() } else { 1.0 };
        let dip = if e.tied && since < 0.09 { 1.0 - 0.30 * (PI * (since / 0.09).clamp(0.0, 1.0)).sin() } else { 1.0 };
        let target = if on { level * swell * dip } else { 0.0 };
        let tc = if target > env { r.attack / 2.2 } else if on { 0.05 } else { r.release / 2.2 };
        env += (target - env) * (1.0 - (-dt / tc).exp());
        press += ((if on { level } else { press * 0.98 }) - press) * 0.12;
        let p = press.clamp(0.0, 1.0);
        let tilt = r.tilt.0 + (r.tilt.1 - r.tilt.0) * p;
        let top = r.top.0 + (r.top.1 - r.top.0) * p;
        let g = env * env.sqrt().max(0.2) * (1.0 + r.vib.3 * vib);
        let start = b * BLOCK;
        if env < 1e-4 && !on {
            phase += (f as f64 * dt as f64) * std::f64::consts::TAU;
            amps = [0.0; 48];
            f_prev = f;
            g_prev = 0.0;
            continue;
        }
        let count = ((13_000.0 / f) as usize).clamp(1, 48);
        let octave = f.log2();
        for (k, a) in goal.iter_mut().enumerate() {
            let h = (k + 1) as f32;
            *a = if k < count {
                let odd = if k % 2 == 1 { r.even } else { 1.0 };
                let at = ((octave + logs[k] - 4.0) * 64.0).clamp(0.0, 719.0);
                let (i, u) = (at as usize, at.fract());
                let wood = table[i] + (table[i + 1] - table[i]) * u;
                g * odd * (-tilt * logs[k]).exp2() * wood / (1.0 + (h * f / top) * (h * f / top))
            } else {
                0.0
            };
        }
        let mut step = [0f32; 48];
        for k in 0..48 {
            step[k] = (goal[k] - amps[k]) / BLOCK as f32;
        }
        let nz = r.noise.0 * (1.0 + 2.5 * (-since.max(0.0) / 0.04).exp());
        for i in 0..BLOCK {
            let u = i as f32 / BLOCK as f32;
            let ff = f_prev + (f - f_prev) * u;
            phase += (ff / SR) as f64 * std::f64::consts::TAU;
            if phase > std::f64::consts::TAU {
                phase -= std::f64::consts::TAU;
            }
            // Harmonics eight at a time: the first eight turns, then jumps of eight.
            let (s1, c1) = (phase as f32).sin_cos();
            let (mut s, mut c) = ([s1; 8], [c1; 8]);
            for k in 1..8 {
                s[k] = s[k - 1] * c1 + c[k - 1] * s1;
                c[k] = c[k - 1] * c1 - s[k - 1] * s1;
            }
            let (s8, c8) = (s[7], c[7]);
            let mut lanes = [0f32; 8];
            for g in 0..count.div_ceil(8) {
                let (am, st) = (&mut amps[g * 8..g * 8 + 8], &step[g * 8..g * 8 + 8]);
                let (sh, ch) = (&shift.0[g * 8..g * 8 + 8], &shift.1[g * 8..g * 8 + 8]);
                for k in 0..8 {
                    lanes[k] += am[k] * (s[k] * ch[k] + c[k] * sh[k]);
                    am[k] += st[k];
                    let t = s[k] * c8 + c[k] * s8;
                    c[k] = c[k] * c8 - s[k] * s8;
                    s[k] = t;
                }
            }
            let mut y: f32 = lanes.iter().sum();
            let ng = g_prev + (g - g_prev) * u;
            y += nf.run(rng.bi()) * nz * ng * 8.0;
            out[start + i] = y;
        }
        amps = goal;
        f_prev = f;
        g_prev = g;
    }
    out
}

// --------------------------------------------------------------------------------------------------- struck

/// Adds a partial that rings and dies: frequency, volume, seconds to fall by 60 dB, starting phase.
fn ring(out: &mut [f32], f: f32, a: f32, t60: f32, ph: f32) {
    if f >= SR * 0.42 || a.abs() < 1e-6 {
        return;
    }
    let d = (-6.9078 / (t60 * SR)) as f64;
    let w = std::f64::consts::TAU * (f / SR) as f64;
    let e = d.exp();
    let (cr, ci) = (e * w.cos(), e * w.sin());
    let (mut re, mut im) = (a as f64 * (ph as f64).cos(), a as f64 * (ph as f64).sin());
    // Until it falls under the noise of a silent room.
    let n = out.len().min((t60 * (a.abs() / 3e-6).log10().max(0.1) / 3.0 * SR) as usize);
    for o in &mut out[..n] {
        *o += im as f32;
        let t = re * cr - im * ci;
        im = re * ci + im * cr;
        re = t;
    }
}

fn burst(out: &mut [f32], f: f32, q: f32, a: f32, t60: f32, rng: &mut Rng) {
    let mut bp = Biquad::bandpass(f, q);
    let k = (-6.9078 / (t60 * SR)).exp();
    let mut e = a;
    let n = out.len().min((t60 * 1.3 * SR) as usize);
    for o in &mut out[..n] {
        *o += bp.run(rng.bi()) * e;
        e *= k;
    }
}

fn fade_in(x: &mut [f32], secs: f32) {
    let n = ((secs * SR) as usize).min(x.len());
    for (i, v) in x[..n].iter_mut().enumerate() {
        *v *= 0.5 - 0.5 * (PI * i as f32 / n as f32).cos();
    }
}

fn damp(x: &mut [f32], after: f32, t60: f32) {
    let s = (after * SR) as usize;
    let k = (-6.9078 / (t60 * SR)).exp();
    let mut g = 1.0;
    for v in x.iter_mut().skip(s) {
        *v *= g;
        g *= k;
    }
}

/// One struck or plucked note, in stereo. `dur` is how long the finger or the pedal holds it.
pub fn struck(kind: &str, n: f32, dur: f32, v: f32, rng: &mut Rng) -> Stereo {
    let f = hz(n);
    let v = v.clamp(0.02, 1.0);
    let secs = |s: f32| (s * SR) as usize;
    match kind {
        "piano" | "felt" | "close" => {
            // "close" is the same soft piano with the ear near the strings: warmer than the grand, clearer than the felt.
            let close = kind == "close";
            let felt = kind == "felt" || close;
            let t0 = 20.0 * 2f32.powf(-(n - 33.0) / 24.0).min(1.2);
            let len = secs((dur + 0.5).min(t0 * 1.1).max(0.3));
            let mut s = Stereo::new(len);
            let b = 0.00022 * 2f32.powf((n - 45.0).abs() / 9.5);
            let fc = if close { 470.0 + 2300.0 * v * v } else if felt { 380.0 + 900.0 * v } else { 700.0 + 3600.0 * v * v } * (f / 220.0).powf(0.28);
            for k in 1..=56 {
                let h = k as f32;
                let fk = f * h * (1.0 + b * h * h).sqrt();
                if fk > 13_000.0 {
                    break;
                }
                let hit = (PI * h * 0.121).sin().abs() * 0.9 + 0.1;
                let a = hit * h.powf(-0.85) / (1.0 + (fk / fc).powi(2)) * v.powf(1.35);
                let t = t0 / (1.0 + 0.00055 * fk * (1.0 + h * 0.03)) * (1.0 + 0.25 * rng.bi());
                // Two or three strings: a strong one that dies, and a quiet one that stays and beats.
                let det = 0.00026 * (1.0 + 0.6 * rng.bi());
                let side = 0.5 + 0.32 * ((k * 7 % 5) as f32 / 4.0 - 0.5);
                let ph = rng.bi() * 0.4;
                ring(&mut s.l, fk * (1.0 - det), a * side, t * 0.55, ph);
                ring(&mut s.r, fk * (1.0 + det), a * (1.0 - side), t * 0.55, ph);
                ring(&mut s.l, fk * (1.0 + det * 0.4), a * 0.32 * (1.0 - side), t * 1.5, ph + 0.7);
                ring(&mut s.r, fk * (1.0 - det * 0.6), a * 0.32 * side, t * 1.5, ph + 0.5);
            }
            fade_in(&mut s.l, if felt { 0.005 } else { 0.0015 });
            fade_in(&mut s.r, if felt { 0.005 } else { 0.0015 });
            let mut thump = vec![0f32; len.min(secs(0.25))];
            burst(&mut thump, 130.0, 0.8, 0.10 * v, 0.10, rng);
            burst(&mut thump, if felt { 420.0 } else { 1300.0 }, 0.7, 0.030 * v, 0.03, rng);
            if close {
                // The key reaching its bed, a moment after the string.
                let at = ((0.012 + 0.010 * rng.uni()) * SR) as usize;
                let side = (n - 64.0) / 40.0;
                let mut key = vec![0f32; 2400];
                burst(&mut key, 850.0 + 500.0 * rng.uni(), 1.1, 0.010 + 0.012 * v, 0.03, rng);
                s.put(&key, at, side, 1.0);
            }
            s.put(&thump, 0, 0.0, 1.0);
            let off = if n > 88.0 { 1.2 } else { 0.16 + (60.0 - n).max(0.0) * 0.006 };
            damp(&mut s.l, dur, off);
            damp(&mut s.r, dur, off);
            s
        }
        "nylon" | "steel" | "cavaco" | "harp" | "bass" | "pizz" => {
            // Where the finger is, how bright, how long it rings, how the body answers.
            let (pos, fc, t0, slope, thumb, courses): (f32, f32, f32, f32, f32, usize) = match kind {
                "nylon" => (0.19, 900.0 + 2300.0 * v, 5.2, 0.0016, 1.0, 1),
                "steel" => (0.14, 1700.0 + 4200.0 * v, 6.0, 0.0008, 0.6, 2),
                "cavaco" => (0.16, 1900.0 + 3500.0 * v, 2.4, 0.0011, 0.7, 1),
                "harp" => (0.38, 1100.0 + 2400.0 * v, 5.5, 0.0012, 0.35, 1),
                "bass" => (0.24, 420.0 + 900.0 * v, 5.0, 0.0050, 0.8, 1),
                _ => (0.27, 700.0 + 1500.0 * v, 0.95, 0.0022, 1.4, 4),
            };
            let t0 = t0 * 2f32.powf(-(n - 45.0) / 21.0).min(1.5);
            let len = secs((dur + 0.35).min(t0 * 1.1).max(0.2));
            let mut m = Stereo::new(len);
            for c in 0..courses {
                let mut one = vec![0f32; len];
                let cents = if courses > 1 { rng.bi() * if kind == "pizz" { 8.0 } else { 4.0 } } else { rng.bi() * 1.5 };
                let fc0 = f * 2f32.powf(cents / 1200.0);
                for k in 1..=44 {
                    let h = k as f32;
                    let fk = fc0 * h * (1.0 + 0.00006 * h * h).sqrt();
                    if fk > 12_000.0 {
                        break;
                    }
                    let a = (PI * h * pos).sin().abs().max(0.03) * h.powf(-0.95) / (1.0 + (fk / fc).powi(2)) * v.powf(1.2);
                    let t = t0 / (1.0 + slope * fk) * (1.0 + 0.2 * rng.bi());
                    // Each string moves in two directions, one of them losing itself faster in the wood.
                    ring(&mut one, fk, a * 0.66, t * 0.6, 0.0);
                    ring(&mut one, fk * 1.0004, a * 0.34, t * 1.35, 0.3);
                }
                let late = if courses > 1 { (rng.uni() * 0.010 * SR) as usize } else { 0 };
                let x = if courses > 1 { c as f32 / (courses - 1) as f32 * 1.0 - 0.5 } else { 0.0 };
                m.put(&one, late, x, 1.0 / (courses as f32).sqrt() * 1.41);
            }
            let mut wood = vec![0f32; len.min(secs(0.4))];
            let modes: &[(f32, f32, f32)] = match kind {
                "bass" => &[(62.0, 0.05, 0.22), (105.0, 0.05, 0.16), (210.0, 0.02, 0.09)],
                "cavaco" => &[(290.0, 0.05, 0.08), (560.0, 0.03, 0.06), (900.0, 0.015, 0.04)],
                "pizz" => &[(230.0, 0.07, 0.07), (430.0, 0.05, 0.05), (800.0, 0.02, 0.03)],
                _ => &[(102.0, 0.07, 0.20), (208.0, 0.06, 0.13), (395.0, 0.03, 0.08)],
            };
            for (mf, a, t) in modes {
                ring(&mut wood, *mf, a * thumb * v * 1.6, *t, 0.0);
            }
            burst(&mut wood, 2300.0, 0.6, 0.030 * thumb * v, 0.018, rng);
            m.put(&wood, 0, 0.0, 1.0);
            fade_in(&mut m.l, 0.0012);
            fade_in(&mut m.r, 0.0012);
            let off = if kind == "harp" { 0.9 } else if kind == "cavaco" { 0.07 } else { 0.12 };
            damp(&mut m.l, dur, off);
            damp(&mut m.r, dur, off);
            m
        }
        "marimba" | "vibes" | "celesta" | "glock" => {
            let (parts, t0, trem): (&[(f32, f32, f32)], f32, f32) = match kind {
                "marimba" => (&[(1.0, 1.0, 1.0), (3.98, 0.20, 0.28), (9.7, 0.09, 0.10), (2.0, 0.03, 0.4)], 2.0, 0.0),
                "vibes" => (&[(1.0, 1.0, 1.0), (3.99, 0.16, 0.5), (10.1, 0.05, 0.12), (6.3, 0.02, 0.2)], 6.5, 0.32),
                "celesta" => (&[(1.0, 1.0, 1.0), (2.0, 0.10, 0.7), (4.02, 0.18, 0.4), (8.1, 0.05, 0.2)], 3.2, 0.0),
                _ => (&[(1.0, 1.0, 1.0), (2.76, 0.25, 0.6), (5.4, 0.16, 0.35), (8.93, 0.07, 0.2)], 4.0, 0.0),
            };
            let t0 = t0 * 2f32.powf(-(n - 60.0) / 16.0).clamp(0.2, 2.2);
            let len = secs((if kind == "vibes" { dur + 0.6 } else { t0 }).min(t0).max(0.15));
            let mut m = vec![0f32; len];
            for (r, a, t) in parts {
                let hard = if *r > 1.5 { 0.35 + 0.9 * v } else { 1.0 };
                ring(&mut m, f * r, a * hard * 0.5 * v.powf(1.15), t0 * t, 0.0);
            }
            burst(&mut m, (f * 3.0).min(3000.0), 0.8, 0.05 * v, 0.02, rng);
            fade_in(&mut m, 0.001);
            let mut s = Stereo::new(len);
            let ph = rng.uni() * 2.0 * PI;
            for (i, x) in m.iter().enumerate() {
                let w = (2.0 * PI * 4.6 * i as f32 / SR + ph).sin() * trem;
                s.l[i] = x * (1.0 + w) * 0.7;
                s.r[i] = x * (1.0 + w * 0.6) * 0.7;
            }
            if kind == "vibes" {
                damp(&mut s.l, dur, 0.5);
                damp(&mut s.r, dur, 0.5);
            }
            s
        }
        "rhodes" => {
            let t0 = 7.0 * 2f32.powf(-(n - 48.0) / 20.0).min(1.4);
            let len = secs((dur + 0.3).min(t0).max(0.2));
            let mut s = Stereo::new(len);
            let (mut p, mut q) = (0f32, 0f32);
            let w = 2.0 * PI * f / SR;
            let ph = 0.4;
            for i in 0..len {
                let t = i as f32 / SR;
                let e = (-6.9 * t / t0).exp();
                let tine = (-6.9 * t / 0.35).exp() * v * 0.35;
                p += w;
                q += w * 14.02;
                let m = p.sin() * e * (0.5 + 2.4 * v * v) + 0.55;
                // The pickup is not in the middle, and that is where the bark comes from.
                let y = (m / (1.0 + m * m).sqrt() - 0.48) + p.sin() * e * 0.25 * v + q.sin() * tine * 0.12;
                let a = y * 0.5 * v.sqrt();
                let tr = (2.0 * PI * 4.3 * t + ph).sin() * 0.28;
                s.l[i] = a * (1.0 + tr);
                s.r[i] = a * (1.0 - tr);
            }
            for c in [&mut s.l, &mut s.r] {
                Biquad::lowpass(3800.0, 0.7).all(c);
                Biquad::highpass(45.0, 0.7).all(c);
                fade_in(c, 0.002);
                damp(c, dur, 0.18);
            }
            s
        }
        "timpani" => {
            let len = secs(3.5);
            let mut m = vec![0f32; len];
            for (r, a, t) in [(1.0, 1.0, 1.9), (1.5, 0.62, 2.4), (1.99, 0.34, 1.7), (2.44, 0.20, 1.2), (2.89, 0.11, 0.9), (0.55, 0.35, 0.25), (3.7, 0.05, 0.4)] {
                ring(&mut m, f * r, a * v * 0.55, t, 0.0);
            }
            burst(&mut m, 180.0 + 500.0 * v, 0.6, 0.35 * v * v, 0.07, rng);
            fade_in(&mut m, 0.002);
            wide(m, 0.0)
        }
        _ => drum(kind, n, dur, v, rng),
    }
}

fn wide(m: Vec<f32>, pan: f32) -> Stereo {
    let mut s = Stereo::new(m.len());
    s.put(&m, 0, pan, 1.0);
    s
}

/// A skin: the pitch falls a little after the stroke.
fn skin(out: &mut [f32], f0: f32, drop: f32, a: f32, t60: f32) {
    let mut p = 0f32;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let f = f0 * (1.0 + drop * (-t / 0.028).exp());
        p += 2.0 * PI * f / SR;
        *o += p.sin() * a * (-6.9 * t / t60).exp();
    }
}

fn drum(kind: &str, n: f32, dur: f32, v: f32, rng: &mut Rng) -> Stereo {
    let secs = |s: f32| vec![0f32; (s * SR) as usize];
    let f = hz(n);
    match kind {
        // The big samba drum. Low note: open. Notes above 50 are the answer, muffled by the hand.
        "surdo" => {
            let closed = n > 50.0;
            let mut m = secs(if closed { 0.35 } else { 1.3 });
            let f0 = if closed { 92.0 } else { f };
            skin(&mut m, f0, 0.35, 0.9 * v, if closed { 0.22 } else { 1.05 });
            skin(&mut m, f0 * 1.59, 0.3, 0.28 * v, if closed { 0.10 } else { 0.35 });
            burst(&mut m, 260.0, 0.7, 0.5 * v * v, 0.045, rng);
            wide(m, 0.0)
        }
        "taiko" => {
            let mut m = secs(2.2);
            skin(&mut m, f, 0.55, 1.0 * v, 1.3);
            skin(&mut m, f * 1.6, 0.4, 0.45 * v, 0.6);
            skin(&mut m, f * 2.3, 0.3, 0.25 * v, 0.35);
            burst(&mut m, 420.0, 0.5, 1.3 * v * v, 0.09, rng);
            burst(&mut m, 2200.0, 0.6, 0.35 * v * v, 0.03, rng);
            wide(m, 0.0)
        }
        // Baião drum: 36 the skin above, 37 the stick below.
        "zabumba" => {
            if n < 37.0 {
                let mut m = secs(0.8);
                skin(&mut m, 58.0, 0.5, 1.0 * v, 0.55);
                skin(&mut m, 98.0, 0.3, 0.3 * v, 0.2);
                burst(&mut m, 300.0, 0.6, 0.5 * v * v, 0.03, rng);
                wide(m, 0.0)
            } else {
                let mut m = secs(0.2);
                ring(&mut m, 410.0, 0.30 * v, 0.07, 0.0);
                burst(&mut m, 1500.0, 0.7, 1.0 * v, 0.045, rng);
                wide(m, 0.0)
            }
        }
        // 60 thumb, 61 jingles, 62 slap.
        "pandeiro" => {
            let mut m = secs(0.4);
            if n < 60.5 {
                skin(&mut m, 118.0, 0.25, 0.8 * v, 0.24);
            } else if n > 61.5 {
                skin(&mut m, 330.0, 0.1, 0.35 * v, 0.05);
                burst(&mut m, 1300.0, 0.7, 0.9 * v, 0.04, rng);
            }
            let j = if n < 60.5 { 0.25 } else { 0.6 };
            for (jf, a) in [(5200.0, 1.0), (7100.0, 0.9), (8900.0, 0.8), (11200.0, 0.5)] {
                burst(&mut m, jf * (1.0 + 0.02 * rng.bi()), 7.0, a * j * v, 0.09, rng);
            }
            wide(m, 0.0)
        }
        "shaker" => {
            let mut m = secs(0.13);
            burst(&mut m, 6200.0, 1.1, 0.8 * v, 0.085, rng);
            burst(&mut m, 9400.0, 1.5, 0.5 * v, 0.06, rng);
            fade_in(&mut m, 0.014);
            wide(m, 0.0)
        }
        "tamborim" => {
            let mut m = secs(0.16);
            skin(&mut m, 640.0, 0.15, 0.6 * v, 0.07);
            ring(&mut m, 1090.0, 0.25 * v, 0.05, 0.0);
            burst(&mut m, 2600.0, 0.8, 0.6 * v, 0.025, rng);
            wide(m, 0.0)
        }
        "rim" => {
            let mut m = secs(0.12);
            ring(&mut m, 1720.0, 0.5 * v, 0.045, 0.0);
            ring(&mut m, 2650.0, 0.25 * v, 0.03, 0.0);
            ring(&mut m, 480.0, 0.3 * v, 0.04, 0.0);
            burst(&mut m, 3500.0, 0.8, 0.3 * v, 0.012, rng);
            wide(m, 0.0)
        }
        "wood" => {
            let mut m = secs(0.2);
            ring(&mut m, f, 0.6 * v, 0.085, 0.0);
            ring(&mut m, f * 2.71, 0.2 * v, 0.04, 0.0);
            burst(&mut m, f * 2.0, 1.0, 0.2 * v, 0.01, rng);
            wide(m, 0.0)
        }
        "agogo" => {
            let mut m = secs(0.6);
            for (r, a, t) in [(1.0, 0.5, 0.42), (1.505, 0.28, 0.3), (2.62, 0.22, 0.2), (4.1, 0.12, 0.12)] {
                ring(&mut m, f * r, a * v, t, 0.0);
            }
            burst(&mut m, 4000.0, 0.8, 0.12 * v, 0.01, rng);
            wide(m, 0.0)
        }
        // 80 closed by the hand, 81 open.
        "triangle" => {
            let open = n > 80.5;
            let mut m = secs(if open { 0.9 } else { 0.12 });
            for (tf, a) in [(3920.0, 0.35), (5310.0, 0.5), (7460.0, 0.4), (9730.0, 0.3), (12100.0, 0.15)] {
                ring(&mut m, tf, a * 0.4 * v, if open { 0.75 } else { 0.07 }, 0.0);
            }
            wide(m, 0.0)
        }
        "snare" => {
            let mut m = secs(0.35);
            skin(&mut m, 192.0, 0.2, 0.40 * v, 0.10);
            skin(&mut m, 330.0, 0.1, 0.20 * v, 0.07);
            burst(&mut m, 3300.0, 0.45, 1.1 * v, 0.17, rng);
            burst(&mut m, 7000.0, 0.7, 0.6 * v, 0.11, rng);
            wide(m, 0.0)
        }
        "brush" => {
            let mut m = secs(0.3);
            burst(&mut m, 4200.0, 0.4, 0.8 * v, 0.22, rng);
            fade_in(&mut m, 0.03);
            wide(m, 0.0)
        }
        "clap" => {
            let mut m = secs(0.4);
            for k in 0..7 {
                let at = ((k as f32 * 0.0045 + rng.uni() * 0.004) * SR) as usize;
                let (c, a) = (1100.0 + 500.0 * rng.uni(), (0.5 + 0.4 * rng.uni()) * v);
                burst(&mut m[at..], c, 1.4, a, 0.06, rng);
            }
            wide(m, 0.0)
        }
        // A heart behind a wall.
        "heart" => {
            let mut m = secs(0.9);
            skin(&mut m, 46.0, 0.45, 1.0 * v, 0.5);
            skin(&mut m, 74.0, 0.3, 0.35 * v, 0.22);
            burst(&mut m, 150.0, 0.7, 0.4 * v, 0.05, rng);
            fade_in(&mut m, 0.004);
            wide(m, 0.0)
        }
        // The hand of a clock, in another room.
        "tick" => {
            let mut m = secs(0.09);
            ring(&mut m, 1850.0, 0.20 * v, 0.022, 0.0);
            ring(&mut m, 3120.0, 0.12 * v, 0.014, 0.0);
            burst(&mut m, 2600.0, 1.2, 0.7 * v, 0.010, rng);
            wide(m, 0.0)
        }
        // A deep bell: its hum is an octave below, and its third is minor.
        "bell" => {
            let mut s = Stereo::new((7.0 * SR) as usize);
            for (k, (r, a, t)) in [(0.5, 0.5, 6.5), (1.0, 0.6, 5.0), (1.2, 0.45, 3.6), (1.5, 0.25, 2.6), (2.0, 0.55, 2.8), (2.67, 0.22, 1.6), (3.01, 0.18, 1.3), (4.1, 0.12, 0.8)].into_iter().enumerate() {
                let side = if k % 2 == 0 { 0.6 } else { 0.4 };
                ring(&mut s.l, f * r * 0.9994, a * v * side, t, 0.0);
                ring(&mut s.r, f * r * 1.0006, a * v * (1.0 - side), t, 0.0);
            }
            fade_in(&mut s.l, 0.003);
            fade_in(&mut s.r, 0.003);
            s
        }
        // An electric pulse, round and dark.
        "pulse" => {
            let mut m = vec![0f32; ((dur + 0.4) * SR) as usize];
            for k in 1..=16 {
                let h = k as f32;
                let a = h.powf(-0.9) / (1.0 + (f * h / (130.0 + 320.0 * v)).powi(2)) * v;
                ring(&mut m, f * h * 1.0015, a * 0.5, 2.6 / (1.0 + 0.35 * h), 0.0);
                ring(&mut m, f * h * 0.9985, a * 0.5, 2.6 / (1.0 + 0.35 * h), 0.5);
            }
            fade_in(&mut m, 0.008);
            damp(&mut m, dur, 0.15);
            wide(m, 0.0)
        }
        // A cymbal struck once.
        "crash" | "ride" => {
            let long = if kind == "crash" { 4.0 } else { 1.4 };
            let mut s = Stereo::new((long * SR) as usize);
            for k in 0..70 {
                let mf = 380.0 * 1.0545f32.powi(k) * (1.0 + 0.03 * rng.bi());
                let a = 0.045 * v * (0.4 + rng.uni()) * if mf < 1500.0 { 0.4 } else { 1.0 };
                let t = long * (0.35 + 0.65 * rng.uni()) * (3000.0 / mf.max(3000.0)).sqrt();
                let ph = rng.uni() * 6.28;
                ring(if k % 2 == 0 { &mut s.l } else { &mut s.r }, mf, a, t, ph);
            }
            burst(&mut s.l, 8000.0, 0.5, 0.35 * v, long * 0.45, rng);
            burst(&mut s.r, 8300.0, 0.5, 0.35 * v, long * 0.45, rng);
            s
        }
        // A cymbal that grows for the whole note and is let go on the next beat.
        "swell" => {
            let n = ((dur + 2.5) * SR) as usize;
            let mut s = Stereo::new(n);
            let peak = dur * SR;
            for ch in [&mut s.l, &mut s.r] {
                let mut a = Biquad::bandpass(6500.0, 0.5);
                let mut b = Biquad::bandpass(3200.0, 0.8);
                for (i, o) in ch.iter_mut().enumerate() {
                    let x = i as f32 / peak;
                    let e = if x < 1.0 { x.powf(3.2) } else { (-(i as f32 - peak) / SR * 2.4).exp() };
                    let w = rng.bi();
                    *o = (a.run(w) * (0.4 + 0.6 * e) + b.run(w) * 0.5) * e * v;
                }
            }
            s
        }
        // A drum roll that grows.
        "roll" => {
            let n = ((dur + 0.4) * SR) as usize;
            let mut m = vec![0f32; n];
            let mut t = 0.0;
            while t < dur {
                let e = 0.18 + 0.82 * (t / dur).powf(1.6);
                let one = drum("snare", n as f32 * 0.0 + 40.0, 0.1, v * e * (0.8 + 0.2 * rng.uni()), rng);
                let at = (t * SR) as usize;
                for (i, x) in one.l.iter().enumerate() {
                    if at + i < n {
                        m[at + i] += x * 0.6;
                    }
                }
                t += 0.042 + 0.006 * rng.uni();
            }
            wide(m, 0.0)
        }
        _ => panic!("no such instrument: {kind}"),
    }
}
