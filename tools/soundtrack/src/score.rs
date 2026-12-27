//! Notes, chords and time. The unit of time of every score is the sixteenth note.

/// A note: when it starts, how long it is written, its pitch (MIDI) and how hard it is played.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub t: f64,
    pub d: f64,
    pub n: f32,
    pub v: f32,
}

pub type Part = Vec<Note>;

pub fn pitch(s: &str) -> i32 {
    let b = s.as_bytes();
    let base = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("not a note: {s}"),
    };
    let mut i = 1;
    let mut acc = 0;
    while i < b.len() && (b[i] == b'#' || b[i] == b'b') {
        acc += if b[i] == b'#' { 1 } else { -1 };
        i += 1;
    }
    let oct: i32 = s[i..].parse().unwrap_or_else(|_| panic!("no octave: {s}"));
    12 * (oct + 1) + base + acc
}

/// Reads a melody such as `"D4:3 A4:3 G4:2 A4:8 | r:4"`. Bars are checked: each has to have `bar` sixteenths.
pub fn mel(text: &str, start: f64, vel: f32, bar: f64) -> Part {
    let mut t = start;
    let mut out = vec![];
    for (i, b) in text.split('|').enumerate() {
        let t0 = t;
        for tok in b.split_whitespace() {
            let (n, d) = tok.split_once(':').unwrap_or_else(|| panic!("no length: {tok}"));
            let accent = n.ends_with('!');
            let n = n.trim_end_matches('!');
            let d: f64 = d.parse().unwrap();
            if n != "r" {
                out.push(Note { t, d, n: pitch(n) as f32, v: if accent { (vel * 1.2).min(1.0) } else { vel } });
            }
            t += d;
        }
        assert!((t - t0 - bar).abs() < 1e-9, "bar {} of {text:?} has {} sixteenths", i + 1, t - t0);
    }
    out
}

pub fn up(p: &Part, semis: i32) -> Part {
    p.iter().map(|n| Note { n: n.n + semis as f32, ..*n }).collect()
}

pub fn vel(p: &Part, g: f32) -> Part {
    p.iter().map(|n| Note { v: (n.v * g).min(1.0), ..*n }).collect()
}

/// Shortens every note, for a detached way of playing.
pub fn stac(p: &Part, k: f64) -> Part {
    p.iter().map(|n| Note { d: n.d * k, ..*n }).collect()
}

pub fn join(ps: &[Part]) -> Part {
    let mut v: Part = ps.concat();
    v.sort_by(|a, b| a.t.total_cmp(&b.t));
    v
}

#[derive(Clone, Debug)]
pub struct Chord {
    pub t: f64,
    pub d: f64,
    pub bass: i32,
    pub tones: Vec<i32>,
    pub name: String,
}

fn quality(q: &str) -> &'static [i32] {
    match q {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "5" => &[0, 7],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "9" => &[0, 4, 10, 2, 7],
        "m9" => &[0, 3, 10, 2, 7],
        "maj9" => &[0, 4, 11, 2, 7],
        "13" => &[0, 4, 10, 9, 2],
        "7b9" => &[0, 4, 10, 1, 7],
        "7b13" => &[0, 4, 10, 8],
        "m7b5" => &[0, 3, 6, 10],
        "dim7" => &[0, 3, 6, 9],
        "sus4" => &[0, 5, 7],
        "7sus4" => &[0, 5, 7, 10],
        "9sus4" => &[0, 5, 10, 2],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "69" => &[0, 4, 9, 2, 7],
        "m69" => &[0, 3, 9, 2, 7],
        "maj7#11" => &[0, 4, 11, 6, 7],
        "9#11" => &[0, 4, 10, 6, 2],
        "add9" => &[0, 4, 7, 2],
        "madd9" => &[0, 3, 7, 2],
        "b9" => &[0, 1, 7],
        "mb6" => &[0, 3, 7, 8],
        _ => panic!("unknown chord quality: {q}"),
    }
}

/// Reads a progression such as `"Dm9:16 Bbmaj7:8 C/E:8"`.
pub fn prog(text: &str, start: f64) -> Vec<Chord> {
    let mut t = start;
    text.split_whitespace()
        .filter(|x| *x != "|")
        .map(|tok| {
            let (name, d) = tok.split_once(':').unwrap();
            let d: f64 = d.parse().unwrap();
            let (body, bass) = match name.split_once('/') {
                Some((a, b)) => (a, Some(b)),
                None => (name, None),
            };
            let cut = 1 + body[1..].chars().take_while(|c| *c == '#' || *c == 'b').count();
            // "Bb9" is B flat nine; "Bb" alone never means "B, flat nine".
            let root = pitch(&format!("{}0", &body[..cut])).rem_euclid(12);
            let bass = bass.map_or(root, |b| pitch(&format!("{b}0")).rem_euclid(12));
            let tones = quality(&body[cut..]).iter().map(|i| (root + i) % 12).collect();
            let c = Chord { t, d, bass, tones, name: name.into() };
            t += d;
            c
        })
        .collect()
}

/// The first note with the pitch class of the bass at or above `lo`.
pub fn bass_of(c: &Chord, lo: i32) -> i32 {
    lo + (c.bass - lo).rem_euclid(12)
}

/// Gives each chord `n` notes between `lo` and `hi`, moving each voice as little as possible.
pub fn voice(ch: &[Chord], n: usize, lo: i32, hi: i32) -> Vec<Vec<i32>> {
    let mut prev: Option<Vec<i32>> = None;
    ch.iter()
        .map(|c| {
            let pool: Vec<i32> = (lo..=hi).filter(|p| c.tones.contains(&(p % 12))).collect();
            let mut best = (f32::MAX, vec![]);
            let mut pick = vec![];
            search(&pool, n, 0, &mut pick, &mut |v| {
                let mut cost = 0.0;
                for (i, tone) in c.tones.iter().enumerate() {
                    if !v.iter().any(|p| p % 12 == *tone) {
                        cost += [3.0, 14.0, 7.0, 5.0, 2.0][i.min(4)];
                    }
                }
                for w in v.windows(2) {
                    let gap = w[1] - w[0];
                    cost += match gap {
                        1 => 9.0,
                        2 => 1.5,
                        3..=9 => 0.0,
                        _ => (gap - 9) as f32,
                    };
                }
                match &prev {
                    Some(p) => cost += p.iter().zip(v).map(|(a, b)| (a - b).abs() as f32 * 0.9).sum::<f32>(),
                    None => {
                        let mid = (lo + hi) as f32 / 2.0;
                        cost += (v.iter().sum::<i32>() as f32 / n as f32 - mid).abs() * 0.8;
                    }
                }
                if cost < best.0 {
                    best = (cost, v.to_vec());
                }
            });
            assert!(!best.1.is_empty(), "no voicing for {}", c.name);
            prev = Some(best.1.clone());
            best.1
        })
        .collect()
}

fn search(pool: &[i32], n: usize, from: usize, pick: &mut Vec<i32>, f: &mut dyn FnMut(&[i32])) {
    if pick.len() == n {
        return f(pick);
    }
    for i in from..pool.len() {
        pick.push(pool[i]);
        search(pool, n, i + 1, pick, f);
        pick.pop();
    }
}

/// Turns the voicings into `n` singing lines; a note that stays is held.
pub fn lines(ch: &[Chord], n: usize, lo: i32, hi: i32, v: f32) -> Vec<Part> {
    let vs = voice(ch, n, lo, hi);
    (0..n)
        .map(|k| {
            let mut out: Part = vec![];
            for (c, notes) in ch.iter().zip(&vs) {
                let n = notes[k] as f32;
                match out.last_mut() {
                    Some(l) if l.n == n && (l.t + l.d - c.t).abs() < 1e-6 && l.d < 48.0 => l.d += c.d,
                    _ => out.push(Note { t: c.t, d: c.d, n, v }),
                }
            }
            out
        })
        .collect()
}

/// Plays chords with a pattern of one character for each sixteenth, repeated over the progression.
/// `0`-`9` play a voice, `b` and `B` the bass (low and high), `x` `X` the whole chord, `.` waits.
pub fn pattern(ch: &[Chord], n: usize, lo: i32, hi: i32, bass_lo: i32, pat: &str, ring: f64, v: f32) -> Part {
    let vs = voice(ch, n, lo, hi);
    let pat: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
    let t0 = ch[0].t;
    let mut out = vec![];
    for (c, notes) in ch.iter().zip(&vs) {
        for s in 0..c.d as usize {
            let t = c.t + s as f64;
            let ch = pat[(t - t0) as usize % pat.len()];
            let left = c.d - s as f64;
            let d = ring.min(left + 0.5);
            let acc = if s % 8 == 0 { 1.0 } else { 0.86 };
            match ch {
                '0'..='9' => {
                    let i = ch as usize - '0' as usize;
                    let oct = 12 * (i / n) as i32;
                    out.push(Note { t, d, n: (notes[i % n] + oct) as f32, v: v * acc * (0.92 + 0.08 * ((s * 7) % 3) as f32) });
                }
                'b' => out.push(Note { t, d: left.min(ring * 1.5), n: bass_of(c, bass_lo) as f32, v: v * 1.08 }),
                'B' => {
                    // The fifth above, or the bass again when the chord has none.
                    let b = bass_of(c, bass_lo);
                    let f = if c.tones.contains(&((b + 7) % 12)) { b + 7 } else { b };
                    out.push(Note { t, d: left.min(ring * 1.5), n: f as f32, v });
                }
                'x' | 'X' => {
                    for (k, p) in notes.iter().enumerate() {
                        // A hand never lands on all the strings at once.
                        out.push(Note { t: t + k as f64 * 0.05, d, n: *p as f32, v: v * if ch == 'X' { 1.15 } else { 0.85 } });
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Reads a rhythm: `X` strong, `x` normal, `o` soft, `.` silence. One character for each sixteenth.
pub fn grid(start: f64, len: f64, pat: &str, note: f32, v: f32) -> Part {
    let pat: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
    (0..len as usize)
        .filter_map(|s| {
            let g = match pat[s % pat.len()] {
                'X' => 1.0,
                'x' => 0.72,
                'o' => 0.42,
                _ => return None,
            };
            Some(Note { t: start + s as f64, d: 1.0, n: note, v: v * g })
        })
        .collect()
}

/// Time of the score to seconds, with a tempo that can move and a swing inside each beat.
#[derive(Clone)]
pub struct Clock {
    marks: Vec<(f64, f64)>,
    swing: [f64; 4],
    secs: Vec<f64>,
}

impl Clock {
    /// `marks` are pairs of sixteenth and beats per minute; the tempo glides between them.
    pub fn new(marks: &[(f64, f64)], swing: [f64; 4], len: f64) -> Self {
        let mut c = Clock { marks: marks.to_vec(), swing, secs: vec![0.0] };
        let mut t = 0.0;
        for i in 0..(len as usize + 64) * 4 {
            t += 0.25 * 15.0 / c.bpm(i as f64 / 4.0 + 0.125);
            c.secs.push(t);
        }
        c
    }
    fn bpm(&self, s: f64) -> f64 {
        let m = &self.marks;
        if s <= m[0].0 {
            return m[0].1;
        }
        for w in m.windows(2) {
            if s < w[1].0 {
                return w[0].1 + (w[1].1 - w[0].1) * (s - w[0].0) / (w[1].0 - w[0].0);
            }
        }
        m[m.len() - 1].1
    }
    pub fn at(&self, s: f64) -> f64 {
        let s = s.max(0.0);
        let beat = (s / 4.0).floor();
        let x = s - beat * 4.0;
        let i = x as usize;
        let a = self.swing[i];
        let b = if i == 3 { 4.0 } else { self.swing[i + 1] };
        let s = beat * 4.0 + a + (b - a) * (x - i as f64);
        let q = s * 4.0;
        let k = (q as usize).min(self.secs.len() - 2);
        self.secs[k] + (self.secs[k + 1] - self.secs[k]) * (q - k as f64)
    }
}

pub const STRAIGHT: [f64; 4] = [0.0, 1.0, 2.0, 3.0];
