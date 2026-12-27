//! From parts to a mixed track.

use crate::dsp::{self, Biquad, Rng, Stereo, SR};
use crate::score::{Clock, Note, Part};
use crate::synth;

/// One instrument on the stage, with what it plays and how loud it should be heard.
pub struct Stem {
    pub inst: &'static str,
    pub parts: Vec<Part>,
    /// Loudness of the stem in the mix, in LUFS, measured only where it plays.
    pub level: f32,
    pub pan: f32,
    /// How far back in the hall.
    pub hall: f32,
    pub low: f32,
    pub high: f32,
    /// Pairs of sixteenth and strength, for crescendos. Empty means always the same.
    pub swell: Vec<(f64, f32)>,
}

pub struct Song {
    pub tempo: Vec<(f64, f64)>,
    pub swing: [f64; 4],
    /// Length in sixteenths, before the last notes ring out.
    pub len: f64,
    pub loops: bool,
    pub stems: Vec<Stem>,
    /// Reverberation time, brightness in Hz, size.
    pub hall: (f32, f32, f32),
    pub lufs: f32,
}

pub fn is_line(inst: &str) -> bool {
    matches!(
        inst,
        "cello" | "violin" | "violins" | "violas" | "cellos" | "basses" | "spiccato" | "horns" | "trumpet" | "trumpets" | "muted"
            | "trombones" | "clarinet" | "flute" | "bassoon" | "accordion" | "choir" | "hum" | "drone"
    )
}

/// Gives a melody the shape a singer would: it grows towards its highest note and lets go at the end of the phrase.
pub fn phrase(p: &Part) -> Part {
    let mut out = vec![];
    let mut from = 0;
    for i in 0..p.len() {
        let last = i + 1 == p.len();
        if !last && p[i + 1].t - (p[i].t + p[i].d) < 3.0 && p[i + 1].t - p[from].t < 64.0 {
            continue;
        }
        let ph = &p[from..=i];
        let (lo, hi) = ph.iter().fold((f32::MAX, f32::MIN), |(a, b), n| (a.min(n.n), b.max(n.n)));
        let span = ph[ph.len() - 1].t + ph[ph.len() - 1].d - ph[0].t;
        for n in ph {
            let x = ((n.t - ph[0].t) / span) as f32;
            let arch = (std::f32::consts::PI * (0.12 + 0.80 * x)).sin();
            let high = if hi > lo { (n.n - lo) / (hi - lo) } else { 0.5 };
            out.push(Note { v: n.v * (0.66 + 0.20 * arch + 0.22 * high), ..*n });
        }
        from = i + 1;
    }
    out
}

impl Stem {
    pub fn new(inst: &'static str, level: f32, pan: f32, hall: f32, parts: Vec<Part>) -> Self {
        Stem { inst, parts, level, pan, hall, low: 0.0, high: 0.0, swell: vec![] }
    }
    /// Cuts below `low` and above `high`, in Hz; zero leaves it open.
    pub fn eq(mut self, low: f32, high: f32) -> Self {
        self.low = low;
        self.high = high;
        self
    }
    pub fn swell(mut self, s: &[(f64, f32)]) -> Self {
        self.swell = s.to_vec();
        self
    }

    fn strength(&self, t: f64) -> f32 {
        let s = &self.swell;
        if s.is_empty() {
            return 1.0;
        }
        if t <= s[0].0 {
            return s[0].1;
        }
        for w in s.windows(2) {
            if t < w[1].0 {
                return w[0].1 + (w[1].1 - w[0].1) * ((t - w[0].0) / (w[1].0 - w[0].0)) as f32;
            }
        }
        s[s.len() - 1].1
    }

    fn render(&self, clock: &Clock, len: usize, seed: u64) -> Stereo {
        let mut out = Stereo::new(len);
        if is_line(self.inst) {
            let reed = synth::reed(self.inst);
            // The swell is written in sixteenths and heard in seconds.
            let mut secs: Vec<(f64, f32)> = self.swell.iter().filter(|(t, _)| *t > 0.0).map(|(t, v)| (clock.at(*t), *v)).collect();
            if !self.swell.is_empty() {
                secs.insert(0, (0.0, self.strength(0.0)));
            }
            let timed = Stem { swell: secs, parts: vec![], ..Stem::new(self.inst, 0.0, 0.0, 0.0, vec![]) };
            let timed = &timed;
            // One melody breathes with its phrases; the voices of a chord do not.
            let sung: Vec<Part> = if self.parts.len() == 1 { vec![phrase(&self.parts[0])] } else { self.parts.clone() };
            for (i, p) in sung.iter().enumerate() {
                out.add(&synth::line(&reed, p, clock, &|t| timed.strength(t), len, seed * 131 + i as u64), 1.0);
            }
        } else {
            let notes: Vec<Note> = self.parts.concat();
            // Each note has its own luck, so the order in which they are computed changes nothing.
            let play = |k: usize, n: &Note| {
                let mut rng = Rng::new(seed * 100_003 + k as u64);
                let late = rng.bi() * 0.0045 + 0.0045;
                let at = clock.at(n.t) as f32 + late;
                let dur = (clock.at(n.t + n.d) - clock.at(n.t)) as f32;
                let v = n.v * self.strength(n.t) * (1.0 + 0.07 * rng.bi());
                ((at * SR) as usize, synth::struck(self.inst, n.n, dur, v, &mut rng))
            };
            let indexed: Vec<(usize, &Note)> = notes.iter().enumerate().collect();
            for group in indexed.chunks(128) {
                let hands: Vec<_> = group.chunks(16).collect();
                let sounds = synth::share(hands.len(), |h| hands[h].iter().map(|(k, n)| play(*k, n)).collect::<Vec<_>>());
                for (i, s) in sounds.into_iter().flatten() {
                    for (o, x) in [(&mut out.l, &s.l), (&mut out.r, &s.r)] {
                        if i < o.len() {
                            for (a, b) in o[i..].iter_mut().zip(x) {
                                *a += b;
                            }
                        }
                    }
                }
            }
        }
        if self.low > 0.0 {
            out.filter(Biquad::highpass(self.low, 0.7));
        }
        if self.high > 0.0 {
            out.filter(Biquad::lowpass(self.high, 0.7));
        }
        // Balance: narrow it a little towards its place.
        let (gl, gr) = ((1.0 - self.pan.max(0.0)).sqrt(), (1.0 + self.pan.min(0.0)).sqrt());
        if self.pan != 0.0 {
            let k = self.pan.abs() * 0.5;
            for i in 0..out.len() {
                let (l, r) = (out.l[i], out.r[i]);
                out.l[i] = (l * (1.0 - k) + r * k) * gl;
                out.r[i] = (r * (1.0 - k) + l * k) * gr;
            }
        }
        let g = 10f32.powf((self.level - dsp::loudness(&out)) / 20.0);
        out.gain(g);
        out
    }
}

impl Song {
    /// The same music with some instruments only (`"piano+violas"`), between two points, to listen to them alone.
    pub fn solo(mut self, inst: &str, from: f64, to: f64, lufs: f32) -> Song {
        self.stems.retain(|s| inst.split('+').any(|i| i == s.inst));
        for s in &mut self.stems {
            let line = is_line(s.inst);
            for p in &mut s.parts {
                p.retain_mut(|n| {
                    let end = (n.t + n.d).min(to);
                    // A bow that is already moving is heard from the start; a stroke that has passed is not.
                    let start = if line { n.t.max(from) } else { n.t };
                    (n.t, n.d) = (start - from, end - start);
                    start >= from && n.d > 0.0
                });
            }
            s.swell.iter_mut().for_each(|x| x.0 -= from);
        }
        self.tempo.iter_mut().for_each(|x| x.0 -= from);
        Song { len: to - from, loops: false, lufs, ..self }
    }

    /// How long it lasts, without the last echo.
    pub fn seconds(&self) -> f64 {
        Clock::new(&self.tempo, self.swing, self.len).at(self.len)
    }

    pub fn render(&self) -> (Stereo, Option<Stereo>) {
        let clock = Clock::new(&self.tempo, self.swing, self.len);
        let body = (clock.at(self.len) * SR as f64) as usize;
        let len = (body + (6.5 * SR) as usize).div_ceil(32) * 32;
        let mut mix = Stereo::new(len);
        let mut send = Stereo::new(len);
        // One instrument after the other: the threads are shared inside each, and only one is in memory.
        for (i, d) in self.stems.iter().enumerate() {
            let s = d.render(&clock, len, i as u64 + 1);
            if std::env::var("STEMS").is_ok() {
                println!("  {:10} peak {:6.1} dB at {:6.1} LUFS", d.inst, 20.0 * s.peak().log10(), d.level);
            }
            mix.add(&s, 1.0);
            send.add(&s, d.hall);
        }
        send.filter(Biquad::highpass(140.0, 0.7));
        mix.add(&dsp::hall(&send, self.hall.0, self.hall.1, self.hall.2), 0.75);
        let looped = self.loops.then(|| {
            // What still rings after the end is heard over the beginning, as if it had never stopped.
            let mut l = Stereo { l: mix.l[..body].to_vec(), r: mix.r[..body].to_vec() };
            for i in body..len {
                l.l[i - body] += mix.l[i];
                l.r[i - body] += mix.r[i];
            }
            // Twice in a row through the master, so that its memory at the start is the one of the end.
            let mut two = Stereo { l: [&l.l[..], &l.l[..]].concat(), r: [&l.r[..], &l.r[..]].concat() };
            dsp::master(&mut two, self.lufs);
            Stereo { l: two.l[body..].to_vec(), r: two.r[body..].to_vec() }
        });
        dsp::master(&mut mix, self.lufs);
        let n = mix.len();
        let f = (2.0 * SR) as usize;
        for i in 0..f {
            let g = (i as f32 / f as f32).powi(2);
            mix.l[n - 1 - i] *= g;
            mix.r[n - 1 - i] *= g;
        }
        (mix, looped)
    }
}
