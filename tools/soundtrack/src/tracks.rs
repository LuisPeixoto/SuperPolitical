//! The music. Everything grows from one idea of four notes: the leap of a fifth, D A, and its answer, G A, in the
//! rhythm 3 + 3 + 2 of Brazilian music. One voice that rises above the others: the orange dot of the symbol.

use crate::mix::{Song, Stem};
use crate::score::*;

type Make = fn() -> Song;

pub fn all() -> Vec<(&'static str, Make)> {
    vec![
        ("01-tema-principal", main_theme as Make),
        ("02-um-mundo-que-nao-espera", world),
        ("03-praca-da-matriz", town),
        ("04-gabinete", cabinet),
        ("05-corpo-a-corpo", campaign),
        ("06-noite-de-apuracao", election),
        ("07-sala-de-crise", crisis),
        ("08-bastidores", backstage),
        ("09-posse", inauguration),
        ("10-legado", legacy),
    ]
}

const B: f64 = 16.0;

/// The theme: eight bars that ask.
const ASK: &str = "D4:3 A4:3 G4:2 A4:8 | C5:3 A4:3 G4:2 F4:4 G4:4 | G4:3 D5:3 C5:2 D5:6 E5:2 | F5!:3 E5:3 C#5:2 A4:8 |
    D4:3 A4:3 G4:2 A4:8 | C5:3 E5:3 D5:2 C5:8 | D5:3 C5:3 Bb4:2 A4:3 G4:3 F4:2 | E4:4 C#4:4 D4:8";
const ASK_CH: &str = "Dm9:16 Bbmaj7:16 Gm9:16 A7:16 Dm9:16 Fmaj7:16 Bbmaj7:8 Gm7:8 A7:8 Dm:8";
/// Its answer: eight bars that hope, in the relative major.
const HOPE: &str = "A4:6 C5:2 F5:8 | E5:3 D5:3 C5:2 G4:8 | F4:6 A4:2 D5:8 | C5:3 Bb4:3 A4:2 F4:8 |
    Bb4:6 D5:2 G5!:8 | F5:3 E5:3 D5:2 E5:8 | F5:3 E5:3 D5:2 C5:3 Bb4:3 A4:2 | D5:8 C#5:8";
const HOPE_CH: &str = "Fmaj9:16 C/E:16 Dm9:16 Bbmaj9:16 Gm9:16 A7/C#:16 Bbmaj7:8 Gm6:8 A7sus4:8 A7:8";
/// The theme in the major, for the days when it comes true.
const JOY: &str = "D4:3 A4:3 G4:2 A4:8 | B4:3 A4:3 G4:2 F#4:4 G4:4 | G4:3 D5:3 C#5:2 D5:6 E5:2 | F#5!:3 E5:3 C#5:2 A4:8 |
    D4:3 A4:3 G4:2 A4:8 | C#5:3 E5:3 D5:2 C#5:8 | D5:3 C#5:3 B4:2 A4:3 G4:3 F#4:2 | E4:4 C#4:4 D4:8";
const JOY_CH: &str = "D:16 Gmaj7:16 Em7:16 A7:16 D/F#:16 F#m7:16 Bm7:8 G:8 A7:8 D:8";

fn chords(t: &str, start: f64, semis: i32) -> Vec<Chord> {
    let mut c = prog(t, start);
    for x in &mut c {
        x.bass = (x.bass + semis).rem_euclid(12);
        x.tones.iter_mut().for_each(|p| *p = (*p + semis).rem_euclid(12));
    }
    c
}

fn cat(v: &[Vec<Chord>]) -> Vec<Chord> {
    v.concat()
}

/// A bass line: a rhythm over the roots. `x` root, `5` fifth, `8` octave, `n` the step into the next root.
fn walk(ch: &[Chord], lo: i32, pat: &str, v: f32) -> Part {
    let pat: Vec<char> = pat.chars().filter(|c| !c.is_whitespace()).collect();
    let t0 = ch[0].t;
    let mut out: Part = vec![];
    for (i, c) in ch.iter().enumerate() {
        let root = bass_of(c, lo);
        let next = ch.get(i + 1).map_or(root, |n| bass_of(n, lo));
        for s in 0..c.d as usize {
            let t = c.t + s as f64;
            let n = match pat[(t - t0) as usize % pat.len()] {
                'x' => root,
                '5' => {
                    if c.tones.contains(&((root + 7) % 12)) { if root + 7 > lo + 14 { root - 5 } else { root + 7 } } else { root }
                }
                '8' => root + 12,
                'n' => if next > root { next - 1 } else if next < root { next + 1 } else { root + 12 },
                _ => continue,
            };
            if let Some(l) = out.last_mut() {
                l.d = (t - l.t).min(l.d);
            }
            out.push(Note { t, d: c.d - s as f64, n: n as f32, v });
        }
    }
    out
}

fn hits(list: &[(f64, f32, f32)], d: f64) -> Part {
    list.iter().map(|(t, n, v)| Note { t: *t, d, n: *n, v: *v }).collect()
}

fn note(t: f64, d: f64, n: &str, v: f32) -> Note {
    Note { t, d, n: pitch(n) as f32, v }
}

// ------------------------------------------------------------------------------------------------------------

/// Main menu. A guitar alone, a cello that asks, and the whole country answering.
fn main_theme() -> Song {
    let bar = |b: f64| b * B;
    // 0 intro, 4 ask, 12 ask again, 20 hope, 28 breath, 32 tutti, 40 hope in full, 48 coda, 54 end
    let intro = "Dm9:16 Bbmaj7:16 Gm9:16 A7sus4:8 A7:8";
    let coda = "Bbmaj9:16 Gm9:16 Dm9/A:16 A7:16 Dadd9:32";
    let harm = cat(&[
        chords(intro, 0.0, 0), chords(ASK_CH, bar(4.0), 0), chords(ASK_CH, bar(12.0), 0), chords(HOPE_CH, bar(20.0), 0),
        chords("Dm9:16 Bbmaj9:16 Gm9:16 A7sus4:8 A7:8", bar(28.0), 0), chords(ASK_CH, bar(32.0), 0),
        chords(HOPE_CH, bar(40.0), 0), chords(coda, bar(48.0), 0),
    ]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let ask = |b: f64, v: f32| mel(ASK, bar(b), v, B);
    let hope = |b: f64, v: f32| mel(HOPE, bar(b), v, B);
    let counter = "A4:16 | A4:8 D5:8 | Bb4:16 | C#5:8 E5:8 | F5:16 | E5:8 C5:8 | D5:8 Bb4:8 | A4:16";
    let counter2 = "C5:16 | C5:8 E5:8 | D5:8 F5:8 | D5:16 | D5:8 Bb4:8 | C#5:16 | D5:8 Bb4:8 | A4:8 G4:8";

    let guitar = pattern(&from(0.0, 32.0), 4, 55, 74, 40, "b..1.2.3 ..2.1.2.", 7.0, 0.62);
    let guitar2 = pattern(&from(32.0, 48.0), 4, 55, 74, 40, "b.12B.21 b.32B.12", 4.0, 0.55);
    let guitar3 = pattern(&from(48.0, 53.0), 4, 55, 74, 40, "b..1.2.3 ..2.1.2.", 8.0, 0.55);
    let last = vec![note(bar(53.0), 16.0, "D2", 0.55), note(bar(53.0) + 0.3, 16.0, "A3", 0.4), note(bar(53.0) + 0.6, 16.0, "F#4", 0.42), note(bar(53.0) + 0.9, 16.0, "E4", 0.35)];

    let motif = "D5:3 A5:3 G5:2 A5:8 | r:16 | D5:3 A5:3 G5:2 A5:8 | r:16";
    let piano = join(&[
        mel(motif, bar(0.0), 0.34, B),
        pattern(&from(20.0, 28.0), 4, 60, 79, 38, "b...0123 4.3.2.1.", 9.0, 0.44),
        // The breath: the piano says it alone.
        mel("D5:3 A5:3 G5:2 A5:8 | C6:3 A5:3 G5:2 F5:4 G5:4 | G5:3 D6:3 C6:2 D6:8 | E6:8 C#6:8", bar(28.0), 0.52, B),
        pattern(&from(28.0, 32.0), 3, 55, 69, 38, "b...1.2. 0...1.2.", 12.0, 0.34),
        pattern(&from(32.0, 48.0), 4, 58, 77, 38, "X..x..x. ..x..x..", 3.0, 0.56),
        mel("D5:3 A5:3 G5:2 A5:8 | r:16 | D5:3 A5:3 G5:2 A5:8 | r:16 | D5:4 A5:4 G5:4 A5:4 | F#6:16", bar(48.0), 0.36, B),
    ]);
    let cello = join(&[up(&ask(4.0, 0.80), -12), up(&ask(12.0, 0.78), -12), up(&mel(counter2, bar(20.0), 0.6, B), -12),
        up(&mel("D4:3 A4:3 G4:2 A4:8 | r:16 | D4:3 A4:3 G4:2 A4:8 | E4:8 C#4:8 | D4:16 | r:16", bar(48.0), 0.72, B), -12)]);
    let flute = join(&[mel(counter, bar(12.0), 0.55, B), up(&mel(counter2, bar(40.0), 0.7, B), 12)]);
    let vln = join(&[hope(20.0, 0.72), up(&ask(32.0, 0.86), 12), hope(40.0, 0.92)]);
    let vln2 = join(&[up(&hope(40.0, 0.9), 12)]);
    let horns = join(&[up(&mel(counter, bar(32.0), 0.75, B), -12), up(&hope(40.0, 0.72), -12)]);
    let tpt = ask(32.0, 0.78);
    let mut pads = vec![];
    for l in lines(&from(4.0, 20.0), 4, 52, 72, 0.5) { pads.push(l) }
    for (p, l) in pads.iter_mut().zip(lines(&from(20.0, 28.0), 4, 52, 74, 0.6)) { p.extend(l) }
    for (p, l) in pads.iter_mut().zip(lines(&from(28.0, 53.0), 4, 53, 74, 0.75)) { p.extend(l) }
    let bass = join(&[
        walk(&from(4.0, 12.0), 28, "x.......x.......", 0.55), walk(&from(12.0, 28.0), 28, "x.....x.5.....n.", 0.68),
        walk(&from(32.0, 48.0), 28, "x..x..8.5..x..n.", 0.8), walk(&from(48.0, 53.0), 28, "x...............", 0.5),
    ]);
    let low = walk(&from(28.0, 53.0), 33, "x.......x.......", 0.8);
    let choir = lines(&from(40.0, 50.0), 4, 57, 79, 0.7);
    let surdo = join(&[grid(bar(12.0), 8.0 * B, "o.......X.......", 34.0, 0.62), grid(bar(20.0), 8.0 * B, "o...o...X.....o.", 34.0, 0.7),
        grid(bar(32.0), 16.0 * B, "x..oo...X..o..x.", 34.0, 0.95)]);
    let shaker = join(&[grid(bar(12.0), 16.0 * B, "xooxooxo xooxooxo", 60.0, 0.6), grid(bar(32.0), 16.0 * B, "XooxooXo XooxooXo", 60.0, 0.9)]);
    let tamb = join(&[grid(bar(24.0), 4.0 * B, "x..x..x. ..x.x...", 60.0, 0.4), grid(bar(32.0), 16.0 * B, "X.x.XX.x .X.x.XX.", 60.0, 0.7)]);
    let timp = hits(&[(bar(20.0), 41.0, 0.5), (bar(31.0) + 8.0, 45.0, 0.45), (bar(31.0) + 12.0, 45.0, 0.6), (bar(31.0) + 14.0, 45.0, 0.75), (bar(32.0), 38.0, 1.0),
        (bar(35.0), 45.0, 0.8), (bar(36.0), 38.0, 0.9), (bar(39.0), 45.0, 0.85), (bar(39.0) + 8.0, 38.0, 0.9), (bar(39.0) + 14.0, 40.0, 0.8),
        (bar(40.0), 41.0, 1.0), (bar(42.0), 38.0, 0.8), (bar(44.0), 43.0, 0.9), (bar(47.0), 45.0, 0.8), (bar(47.0) + 8.0, 45.0, 0.9), (bar(48.0), 46.0, 0.8)], 8.0);
    let swells = vec![Note { t: bar(19.0), d: 16.0, n: 60.0, v: 0.5 }, Note { t: bar(31.0), d: 16.0, n: 60.0, v: 0.9 }, Note { t: bar(39.0), d: 16.0, n: 60.0, v: 0.8 }];
    let crash = hits(&[(bar(32.0), 60.0, 0.8), (bar(40.0), 60.0, 0.9)], 16.0);

    Song {
        tempo: vec![(0.0, 80.0), (bar(4.0), 84.0), (bar(27.0), 87.0), (bar(28.0), 80.0), (bar(31.0), 80.0), (bar(32.0), 90.0), (bar(47.0), 90.0), (bar(48.0), 82.0), (bar(51.0), 76.0), (bar(53.0), 58.0)],
        swing: [0.0, 1.03, 2.0, 2.98], len: bar(54.0), loops: false, hall: (2.6, 5200.0, 1.0), lufs: -16.0,
        stems: vec![
            Stem::new("nylon", -23.0, -0.25, 0.22, vec![guitar, guitar2, guitar3, last]).eq(75.0, 0.0),
            Stem::new("piano", -25.0, 0.18, 0.30, vec![piano]).eq(60.0, 0.0),
            Stem::new("cello", -20.5, 0.08, 0.32, vec![cello]).swell(&[(bar(4.0), 0.7), (bar(8.0), 0.9), (bar(19.0), 1.0), (bar(48.0), 0.85), (bar(52.0), 0.7), (bar(53.0), 0.25)]),
            Stem::new("flute", -26.5, 0.3, 0.42, vec![flute]).eq(200.0, 0.0),
            Stem::new("violins", -21.0, -0.35, 0.38, vec![vln]).eq(180.0, 0.0).swell(&[(bar(20.0), 0.6), (bar(27.0), 0.85), (bar(32.0), 1.0)]),
            Stem::new("violins", -25.0, -0.2, 0.42, vec![vln2]).eq(250.0, 0.0),
            Stem::new("violas", -25.5, 0.2, 0.42, pads).eq(140.0, 0.0)
                .swell(&[(bar(4.0), 0.25), (bar(8.0), 0.5), (bar(20.0), 0.75), (bar(27.0), 0.9), (bar(28.0), 0.5), (bar(31.0), 0.6), (bar(32.0), 1.0), (bar(47.0), 1.0), (bar(52.0), 0.5), (bar(53.0), 0.1)]),
            Stem::new("horns", -23.5, 0.3, 0.5, vec![horns]).eq(90.0, 0.0),
            Stem::new("trumpets", -26.0, 0.15, 0.48, vec![tpt]).eq(150.0, 0.0),
            Stem::new("choir", -26.5, 0.0, 0.6, choir).eq(200.0, 0.0).swell(&[(bar(40.0), 0.7), (bar(44.0), 1.0), (bar(48.0), 0.8), (bar(50.0), 0.15)]),
            Stem::new("bass", -23.5, 0.0, 0.06, vec![bass]),
            Stem::new("basses", -25.5, 0.25, 0.25, vec![low]).swell(&[(bar(28.0), 0.4), (bar(31.0), 0.6), (bar(32.0), 1.0), (bar(47.0), 1.0), (bar(49.0), 0.6), (bar(53.0), 0.2)]),
            Stem::new("surdo", -25.0, 0.0, 0.18, vec![surdo]),
            Stem::new("shaker", -34.0, 0.45, 0.15, vec![shaker]),
            Stem::new("tamborim", -34.0, -0.5, 0.25, vec![tamb]),
            Stem::new("timpani", -26.0, 0.1, 0.4, vec![timp]),
            Stem::new("swell", -30.0, 0.0, 0.3, vec![swells]).eq(400.0, 0.0),
            Stem::new("crash", -32.0, -0.2, 0.3, vec![crash]).eq(300.0, 0.0),
        ],
    }
}

/// The map and the observer. The planet turning, with the theme heard from very far.
fn world() -> Song {
    let bar = |b: f64| b * B;
    let a = "Fmaj7#11:32 Em7:32 Dm9:32 Am9:32";
    let b = "Bbmaj7#11:32 Am7:32 Gm9:32 Asus4:16 A7:16";
    let harm = cat(&[chords(a, 0.0, 0), chords(a, bar(8.0), 0), chords(b, bar(16.0), 0), chords(a, bar(24.0), 0), chords(b, bar(32.0), 0)]);
    let len = bar(40.0);
    let hum = lines(&harm, 4, 55, 74, 0.6);
    let strings = lines(&harm[4..], 3, 64, 81, 0.5);
    let marimba = pattern(&harm, 4, 57, 76, 45, "0..1..2. 3..2..1. 0..2..1. 3..1..2.", 3.0, 0.42);
    let harp = pattern(&harm[8..12], 4, 57, 76, 45, "b.0.1.2.3.4.5.6. 7...6...5...4...", 14.0, 0.45);
    // The four notes at half speed, passing from one to another.
    let piano = join(&[
        mel("r:8 A4:6 E5:6 D5:4 E5:8 | r:8 G4:6 D5:6 C5:4 D5:8 | r:8 D4:6 A4:6 G4:4 A4:8 | C5:6 B4:6 G4:4 E4:16", 0.0, 0.42, 32.0),
        mel("r:32 | r:24 B5:4 D6:4 | r:32 | r:16 E5:4 G5:4 B5:8", bar(8.0), 0.33, 32.0),
        mel("r:8 A4:6 E5:6 D5:4 E5:8 | r:8 G4:6 D5:6 C5:4 D5:8 | r:8 D4:6 A4:6 G4:4 A4:8 | C5:6 B4:6 G4:4 E4:16", bar(24.0), 0.42, 32.0),
    ]);
    let flute = mel("F5:6 E5:6 D5:4 A4:16 | C5:6 B4:6 A4:4 E4:8 G4:8 | Bb4:6 D5:6 A5:4 G5:12 F5:4 | E5:16 C#5:16", bar(16.0), 0.6, 32.0);
    let cello = join(&[
        up(&mel("D4:6 A4:6 G4:4 A4:16 | r:32 | D4:6 A4:6 G4:4 A4:12 C5:4 | B4:16 A4:16", bar(8.0), 0.5, 32.0), -12),
        up(&mel("F4:6 E4:6 D4:4 A3:16 | C4:6 E4:6 G4:4 E4:16 | D4:6 Bb4:6 A4:4 G4:12 F4:4 | E4:16 C#4:16", bar(32.0), 0.65, 32.0), 0),
    ]);
    let vib = join(&[pattern(&harm[4..8], 4, 65, 84, 45, "........3....... ....2.......1...", 16.0, 0.4), pattern(&harm[16..], 4, 65, 84, 45, "3.....2.....1... ....2.....3.....", 14.0, 0.42)]);
    let bass = walk(&harm, 29, "x............... ..........x.....", 0.55);
    let surdo = grid(bar(8.0), bar(32.0), "x............... ..........o.....", 33.0, 0.5);
    let shaker = join(&[grid(bar(8.0), bar(8.0), "x.o.o.x.o.o.x.o.", 60.0, 0.4), grid(bar(24.0), bar(16.0), "x.o.o.x.o.o.x.o.", 60.0, 0.5)]);
    Song {
        tempo: vec![(0.0, 76.0)], swing: STRAIGHT, len, loops: true, hall: (4.2, 4200.0, 1.25), lufs: -19.0,
        stems: vec![
            Stem::new("hum", -24.0, 0.0, 0.7, hum).eq(150.0, 0.0).swell(&[(0.0, 0.8), (bar(8.0), 0.6), (bar(16.0), 0.9), (bar(23.0), 1.0), (bar(26.0), 0.65), (bar(38.0), 1.0), (bar(40.0), 0.8)]),
            Stem::new("violins", -29.0, 0.0, 0.8, strings).eq(250.0, 7000.0),
            Stem::new("marimba", -26.0, -0.3, 0.35, vec![marimba]),
            Stem::new("harp", -26.0, 0.35, 0.5, vec![harp]),
            Stem::new("felt", -22.0, 0.0, 0.45, vec![piano]).eq(60.0, 0.0),
            Stem::new("flute", -23.5, 0.2, 0.55, vec![flute]).eq(200.0, 0.0),
            Stem::new("cello", -22.5, -0.12, 0.5, vec![cello]),
            Stem::new("vibes", -28.0, 0.4, 0.5, vec![vib]),
            Stem::new("bass", -25.0, 0.0, 0.1, vec![bass]),
            Stem::new("surdo", -29.0, 0.0, 0.3, vec![surdo]),
            Stem::new("shaker", -38.0, -0.4, 0.3, vec![shaker]),
        ],
    }
}

/// The small town and its council: a choro on the bandstand of the square.
fn town() -> Song {
    let bar = |b: f64| b * B;
    let a = "G4:3 D5:3 C5:2 D5:4 B4:2 D5:2 | E5:3 D5:3 B4:2 G#4:2 B4:2 D5:2 E5:2 | C5:3 E5:3 D5:2 C5:2 B4:2 A4:2 C5:2 | F#4:2 A4:2 C5:2 E5:2 D5:6 r:2 |
        G4:3 D5:3 C5:2 D5:4 G5:4 | E5:2 G5:2 E5:2 C5:2 Eb5:2 C5:2 A4:2 G4:2 | B4:3 D5:3 G5:2 G#4:2 B4:2 D5:2 E5:2 | C#5:2 E5:2 C5:2 F#4:2 G4:6 r:2";
    let a_ch = "G6:16 E7/G#:16 Am7:16 D7:16 G6:16 C:8 Cm6:8 G/D:8 E7:8 A7:4 D7:4 G6:8";
    let b = "B4:3 E5:3 F#5:2 G5:6 F#5:2 | F#5:3 D#5:3 B4:2 A4:6 r:2 | C5:3 E5:3 F#5:2 A5:4 G5:2 F#5:2 | E5:3 B4:3 G4:2 B4:6 r:2 |
        D5:2 E5:2 G#4:2 B4:2 D5:6 C5:2 | C5:2 E5:2 A5:4 Eb5:2 C5:2 A4:4 | B4:3 D5:3 G5:2 E5:2 D5:2 B4:2 G#4:2 | C#5:2 E5:2 G5:4 F#5:2 D5:2 C5:2 A4:2";
    let b_ch = "Em:16 B7/D#:16 Am6:16 Em:16 E7/G#:16 Am7:8 Cm6:8 G/D:8 E7:8 A7:8 D7:8";
    let cp = "B4:8 G4:8 | G#4:8 E4:8 | E4:4 A4:4 G4:8 | C5:4 A4:4 F#4:2 G4:2 A4:2 F#4:2 | B4:8 B4:2 A4:2 G4:4 | C5:8 A4:4 Eb4:4 | D4:4 G4:4 E4:4 G#4:4 | G4:4 F#4:4 G4:8";
    let harm = cat(&[chords("G6:16 A7:8 D7:8", 0.0, 0), chords(a_ch, bar(2.0), 0), chords(a_ch, bar(10.0), 0), chords(b_ch, bar(18.0), 0), chords(a_ch, bar(26.0), 0)]);
    let clar = join(&[mel(a, bar(2.0), 0.7, B), mel(cp, bar(10.0), 0.5, B), mel(b, bar(18.0), 0.74, B), mel(a, bar(26.0), 0.72, B)]);
    let flute = join(&[up(&mel(a, bar(10.0), 0.7, B), 12), up(&mel(a, bar(26.0), 0.66, B), 12)]);
    // The seven-string guitar and its running basses.
    let bass_a = "G2:4 B2:4 D3:2 B2:2 A2:2 G2:2 | G#2:4 B2:4 E3:2 D3:2 B2:2 G#2:2 | A2:4 C3:4 E3:2 D3:2 C3:2 A2:2 | D3:2 C3:2 B2:2 A2:2 F#2:2 E2:2 D2:4 |
        G2:4 B2:4 D3:2 G3:2 F3:2 D3:2 | C3:4 E3:4 C3:4 Eb3:4 | D3:4 G2:4 E2:4 G#2:4 | A2:4 D2:4 G2:4 D2:2 F#2:2";
    let bass_b = "E2:4 B2:4 G2:2 A2:2 B2:4 | D#2:4 F#2:4 B2:2 A2:2 G2:2 F#2:2 | A2:4 C3:4 E3:2 D3:2 C3:2 B2:2 | E2:4 B2:4 E3:2 D3:2 C3:2 B2:2 |
        G#2:4 B2:4 E3:2 D3:2 B2:2 G#2:2 | A2:4 E3:4 C3:4 Eb3:4 | D3:4 G2:4 E2:2 F#2:2 G#2:4 | A2:4 C#3:4 D3:2 C3:2 B2:2 A2:2";
    let seven = join(&[mel("G2:4 B2:4 D3:2 E3:2 F#3:2 G3:2 | A2:4 C#3:4 D3:2 C3:2 B2:2 A2:2", 0.0, 0.66, B), mel(bass_a, bar(2.0), 0.62, B), mel(bass_a, bar(10.0), 0.64, B), mel(bass_b, bar(18.0), 0.66, B), mel(bass_a, bar(26.0), 0.68, B),
        vec![note(bar(34.0), 12.0, "G2", 0.7), note(bar(34.0) + 0.1, 12.0, "D3", 0.5)]]);
    let comp = pattern(&harm, 3, 55, 69, 40, "..x...x...x.x.x.", 1.6, 0.42);
    let mut cavaco = pattern(&harm[1..], 4, 62, 77, 40, "x.XX.Xx. XX.X.xX.", 0.9, 0.5);
    cavaco.extend(["G4", "B4", "D5", "G5"].iter().enumerate().map(|(i, n)| note(bar(34.0) + i as f64 * 0.12, 8.0, n, 0.55)));
    let mut pand = vec![];
    for (p, n, v) in [("X.......X.......", 60.0, 0.75), ("..o.o.o.o.o.o.o.", 61.0, 0.6), (".o.x.o.x.o.x.o.x", 61.0, 0.55), ("....x.......X...", 62.0, 0.6)] {
        pand.push(grid(bar(1.0), bar(33.0), p, n, v));
    }
    pand.push(vec![Note { t: bar(34.0), d: 2.0, n: 60.0, v: 0.8 }, Note { t: bar(34.0), d: 2.0, n: 62.0, v: 0.7 }]);
    let end = vec![note(bar(34.0), 8.0, "G4", 0.6)];
    let end_f = vec![note(bar(34.0), 8.0, "D6", 0.55)];
    Song {
        tempo: vec![(0.0, 82.0), (bar(1.0), 86.0), (bar(33.0), 86.0), (bar(33.5), 74.0), (bar(34.0), 66.0)], swing: SAMBA, len: bar(35.0), loops: false, hall: (1.3, 5200.0, 0.7), lufs: -17.0,
        stems: vec![
            Stem::new("clarinet", -20.5, -0.12, 0.2, vec![clar, end]).eq(120.0, 0.0),
            Stem::new("flute", -23.0, 0.25, 0.22, vec![flute, end_f]).eq(250.0, 0.0),
            Stem::new("nylon", -21.5, 0.12, 0.12, vec![seven]).eq(60.0, 0.0),
            Stem::new("nylon", -27.0, -0.35, 0.14, vec![comp]).eq(120.0, 0.0),
            Stem::new("cavaco", -28.0, 0.5, 0.14, vec![cavaco]).eq(200.0, 0.0),
            Stem::new("pandeiro", -27.5, -0.2, 0.12, pand),
        ],
    }
}

/// The daily work of power: a dry, clever clockwork of plucked strings.
fn cabinet() -> Song {
    let bar = |b: f64| b * B;
    let a = "r:2 D4:2 G4:2 A4:2 Bb4:3 A4:1 G4:4 | r:2 D4:2 G4:2 A4:2 Bb4:3 C5:1 C#5:4 | D5:3 C5:3 Bb4:2 A4:4 G4:4 | F#4:2 A4:2 C5:2 Eb5:2 D5:6 r:2 |
        r:2 D4:2 G4:2 A4:2 Bb4:3 A4:1 G4:4 | r:2 Eb4:2 G4:2 Bb4:2 Eb5:3 D5:1 C5:4 | A4:2 C5:2 Eb5:2 C5:2 D5:3 Bb4:3 G4:2 | A4:3 F#4:3 D4:2 G4:6 r:2";
    let a_ch = "Gm6:16 Gm6/E:16 Gm7:8 Cm6:8 D7b9:16 Gm6:16 Cm7/Eb:16 Am7b5:8 Gm/D:8 D7b9:8 Gm6:8";
    let c_ch = "Ebmaj7#11:16 D7b9:16 Gm9:16 E7:16 Ebmaj7#11:16 D7b9:16 Gm9:16 Am7b5:8 D7b9:8";
    let intro = "Gm6:16 Gm6/E:16 Gm6:16 D7b9:16";
    let harm = cat(&[chords(intro, 0.0, 0), chords(a_ch, bar(4.0), 0), chords(a_ch, bar(12.0), 0), chords(HOPE_CH, bar(20.0), 5), chords(c_ch, bar(28.0), 0), chords(a_ch, bar(36.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let pizz = join(&[pattern(&from(0.0, 20.0), 4, 55, 74, 43, "b.1.B.2.b.1.3.2.", 1.5, 0.6), pattern(&from(20.0, 28.0), 4, 57, 76, 43, "0.1.2.3.2.1.3.1.", 1.5, 0.45), pattern(&from(28.0, 44.0), 4, 55, 74, 43, "b.1.B.2.b.1.3.2.", 1.5, 0.6)]);
    let clar = join(&[stac(&mel(a, bar(4.0), 0.7, B), 0.82), mel("r:16 | r:8 A4:4 C#5:4 | Bb4:8 Eb4:8 | C5:8 A4:8 | r:16 | G4:8 Bb4:8 | C5:8 Bb4:8 | F#4:8 G4:8", bar(12.0), 0.45, B), stac(&mel(a, bar(36.0), 0.74, B), 0.82)]);
    let bsn = join(&[up(&stac(&mel(a, bar(12.0), 0.72, B), 0.8), -12), up(&stac(&mel(a, bar(36.0), 0.6, B), 0.8), -12)]);
    let vln = up(&mel(HOPE, bar(20.0), 0.7, B), 5);
    let pads = lines(&from(20.0, 28.0), 4, 55, 74, 0.6);
    let vib = join(&[
        // The motif upside down: the fall instead of the leap.
        mel("G5:3 D5:3 Eb5:2 D5:8 | C5:3 F#4:3 G4:2 F#4:8 | Bb4:3 F5:3 Eb5:2 D5:4 A4:4 | G#4:6 B4:2 D5:8 | G5:3 D5:3 Eb5:2 D5:8 | C5:3 F#4:3 G4:2 A4:8 | Bb4:3 A5:3 G5:2 F5:4 D5:4 | C5:4 Eb5:4 F#5:8", bar(28.0), 0.55, B),
    ]);
    let piano = join(&[pattern(&from(28.0, 36.0), 3, 60, 74, 43, "..x..x.. ..x...x.", 1.2, 0.42), pattern(&from(36.0, 44.0), 3, 60, 76, 43, "....x..x ....x...", 1.0, 0.45)]);
    let bass = join(&[walk(&from(4.0, 20.0), 31, "x...5...x...5.n.", 0.6), walk(&from(20.0, 28.0), 31, "x.....x.5.....n.", 0.62), walk(&from(28.0, 44.0), 31, "x...5...x...5.n.", 0.66)]);
    let tick = join(&[grid(0.0, bar(44.0), "x...o...x...o...", 84.0, 0.5), grid(0.0, bar(44.0), "..o...o...o...oo", 79.0, 0.45)]);
    let rim = join(&[grid(bar(12.0), bar(8.0), "..x..x....x.x...", 60.0, 0.5), grid(bar(28.0), bar(16.0), "..x..x....x.x...", 60.0, 0.55)]);
    let brush = grid(bar(4.0), bar(40.0), "....x.......x...", 60.0, 0.5);
    Song {
        tempo: vec![(0.0, 102.0)], swing: [0.0, 1.05, 2.0, 3.0], len: bar(44.0), loops: true, hall: (1.5, 5000.0, 0.75), lufs: -18.5,
        stems: vec![
            Stem::new("pizz", -22.0, -0.2, 0.25, vec![pizz]).eq(70.0, 0.0),
            Stem::new("clarinet", -21.5, 0.15, 0.25, vec![clar]).eq(120.0, 0.0),
            Stem::new("bassoon", -23.0, 0.3, 0.25, vec![bsn]).eq(60.0, 0.0),
            Stem::new("violins", -21.5, -0.25, 0.4, vec![vln]).eq(180.0, 0.0),
            Stem::new("violas", -26.0, 0.2, 0.4, pads).eq(140.0, 0.0),
            Stem::new("vibes", -23.0, 0.2, 0.35, vec![vib]),
            Stem::new("piano", -26.5, -0.1, 0.2, vec![piano]).eq(120.0, 0.0),
            Stem::new("bass", -23.5, 0.0, 0.06, vec![bass]),
            Stem::new("wood", -33.0, 0.4, 0.2, vec![tick]),
            Stem::new("rim", -33.0, -0.4, 0.2, vec![rim]),
            Stem::new("brush", -35.0, 0.0, 0.15, vec![brush]),
        ],
    }
}

/// Campaign: a baião on the back of a truck, from town to town.
fn campaign() -> Song {
    let bar = |b: f64| b * B;
    let a = "D5:3 A5:3 G5:2 A5:4 F#5:2 G5:2 | A5:3 C6:3 B5:2 A5:6 r:2 | B5:3 A5:3 G5:2 F#5:2 G5:2 A5:4 | F#5:3 E5:3 D5:2 A4:6 r:2 |
        D5:3 A5:3 G5:2 A5:4 F#5:2 G5:2 | G5:3 E5:3 C5:2 E5:4 G5:4 | B5:2 A5:2 G5:2 D5:2 E5:2 G5:2 A5:2 C#6:2 | D6!:3 A5:3 F#5:2 D5:6 r:2";
    let a_ch = "D:16 D7:16 G:16 D:16 D:16 C:16 G:8 A7:8 D:16";
    let b = "B4:6 D5:2 G5:8 | F#5:3 E5:3 D5:2 A4:8 | G4:6 B4:2 E5:8 | D5:3 C5:3 B4:2 G4:8 | C5:6 E5:2 A5!:8 | G5:3 F#5:3 E5:2 F#5:8 | G5:3 F#5:3 E5:2 D5:3 C5:3 B4:2 | E5:8 C#5:8";
    let b_ch = "Gmaj9:16 D/F#:16 Em9:16 Cmaj7:16 Am9:16 B7/D#:16 Cmaj7:8 Am6:8 A7sus4:8 A7:8";
    let brk = "D7:32 C:16 G:16";
    let harm = cat(&[chords("D7:64", 0.0, 0), chords(a_ch, bar(4.0), 0), chords(a_ch, bar(12.0), 0), chords(b_ch, bar(20.0), 0), chords(brk, bar(28.0), 0), chords(a_ch, bar(32.0), 0), chords(b_ch, bar(40.0), 0), chords(a_ch, bar(48.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let acc = join(&[mel(a, bar(4.0), 0.72, B), mel(a, bar(12.0), 0.74, B), mel("D5:3 A5:3 G5:2 A5:8 | D5:3 A5:3 G5:2 A5:8 | E5:3 G5:3 C6:2 G5:8 | D5:3 G5:3 B5:2 A5:4 C#5:4", bar(28.0), 0.7, B), mel(a, bar(32.0), 0.78, B), mel(a, bar(48.0), 0.8, B)]);
    // The bellows open and close on the off-beat.
    let mut pump: Vec<Part> = vec![vec![]; 3];
    for (c, v) in harm.iter().zip(voice(&harm, 3, 57, 71)) {
        for s in 0..c.d as usize {
            if matches!(s % 16, 2 | 6 | 10 | 14) {
                for (k, n) in v.iter().enumerate() {
                    pump[k].push(Note { t: c.t + s as f64, d: 1.3, n: *n as f32, v: 0.55 });
                }
            }
        }
    }
    let tpt = join(&[mel("r:16 | r:8 A4:2 A4:2 C5:4 | r:16 | r:8 F#4:2 A4:2 D5:4 | r:16 | r:8 E4:2 G4:2 C5:4 | r:16 | A4:3 F#4:3 A4:2 D5:6 r:2", bar(12.0), 0.7, B), mel(b, bar(20.0), 0.66, B), mel(b, bar(40.0), 0.75, B), up(&mel(a, bar(48.0), 0.66, B), -12)]);
    let tbn = join(&[up(&mel(b, bar(40.0), 0.7, B), -12), walk(&from(48.0, 56.0), 41, "x..x..x.........", 0.7).iter().map(|n| Note { d: n.d.min(2.0), ..*n }).collect(), walk(&from(20.0, 28.0), 41, "x.......5.......", 0.55)]);
    let vln = join(&[up(&mel(b, bar(20.0), 0.6, B), 12), up(&mel(b, bar(40.0), 0.7, B), 12)]);
    let viola = pattern(&from(4.0, 56.0), 4, 55, 74, 45, "b.12.312 b.12.321", 1.8, 0.55);
    let bass = join(&[walk(&from(0.0, 20.0), 33, "x..x..5.x..x..5.", 0.74), walk(&from(20.0, 28.0), 33, "x..x..5.x..x..n.", 0.76), walk(&from(28.0, 56.0), 33, "x..x..5.x..x..n.", 0.78)]);
    let zab = join(&[grid(0.0, bar(56.0), "X..x..o.X..x....", 36.0, 0.9), grid(0.0, bar(56.0), "....x..x....x.xo", 37.0, 0.6)]);
    let tri = join(&[grid(0.0, bar(56.0), "x.xxx.xxx.xxx.xx", 80.0, 0.6), grid(0.0, bar(56.0), "..X...X...X...X.", 81.0, 0.8)]);
    let agogo = join(&[grid(bar(12.0), bar(44.0), "x..x....x..x....", 79.0, 0.55), grid(bar(12.0), bar(44.0), "......x.......x.", 74.0, 0.6)]);
    let clap = join(&[grid(bar(28.0), bar(4.0), "x..x..x.........", 60.0, 0.8), grid(bar(48.0), bar(8.0), "x..x..x.........", 60.0, 0.7)]);
    let snare = join(&[grid(bar(20.0), bar(8.0), "o.oxo.oxo.oxoxox", 60.0, 0.5), grid(bar(40.0), bar(16.0), "o.oxo.oxo.oxoxox", 60.0, 0.6)]);
    let crash = hits(&[(bar(20.0), 60.0, 0.6), (bar(32.0), 60.0, 0.7), (bar(40.0), 60.0, 0.7), (bar(48.0), 60.0, 0.8)], 8.0);
    Song {
        tempo: vec![(0.0, 116.0)], swing: [0.0, 1.06, 2.0, 2.96], len: bar(56.0), loops: true, hall: (1.2, 5600.0, 0.7), lufs: -16.5,
        stems: vec![
            Stem::new("accordion", -20.0, -0.08, 0.16, vec![acc]).eq(150.0, 0.0),
            Stem::new("accordion", -29.0, -0.3, 0.14, pump).eq(200.0, 0.0),
            Stem::new("trumpets", -23.5, 0.25, 0.28, vec![tpt]).eq(150.0, 0.0),
            Stem::new("trombones", -25.0, 0.4, 0.28, vec![tbn]).eq(80.0, 0.0),
            Stem::new("violins", -25.0, -0.4, 0.35, vec![vln]).eq(250.0, 0.0).swell(&[(bar(20.0), 0.7), (bar(27.0), 0.9), (bar(40.0), 1.0)]),
            Stem::new("steel", -26.5, 0.45, 0.14, vec![viola]).eq(110.0, 0.0),
            Stem::new("bass", -22.5, 0.0, 0.04, vec![bass]),
            Stem::new("zabumba", -22.0, 0.0, 0.1, vec![zab]),
            Stem::new("triangle", -35.0, 0.35, 0.1, vec![tri]),
            Stem::new("agogo", -34.0, -0.45, 0.16, vec![agogo]),
            Stem::new("clap", -29.0, 0.0, 0.22, vec![clap]),
            Stem::new("snare", -32.0, 0.12, 0.18, vec![snare]),
            Stem::new("crash", -33.0, -0.2, 0.2, vec![crash]).eq(400.0, 0.0),
        ],
    }
}

/// The count. Every bar another ballot box, every turn a step higher.
fn election() -> Song {
    let bar = |b: f64| b * B;
    let turn = "Dm:16 Dm/F:16 Gm:16 A7:16 Bbmaj7:16 C/Bb:16 Asus4:16 A7:16";
    let turn2 = "Dm9:16 F:16 Gm9:16 Bbmaj7:16 Em7b5:16 A7/C#:16 Dm:8 C:8 B7sus4:8 B7:8";
    let ask_up = chords(ASK_CH, bar(32.0), 2);
    let tail = "Cmaj7:16 Am9:16 Em/B:16 B7:16 Gm6/Bb:16 Asus4:16 A7:16 A7b9:16";
    let harm = cat(&[chords(turn, 0.0, 0), chords(turn, bar(8.0), 0), chords(turn2, bar(16.0), 0), chords(turn2, bar(24.0), 0), ask_up, chords(tail, bar(40.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let spic = |v: Vec<Chord>, p: &str, vel: f32| stac(&pattern(&v, 3, 50, 65, 38, p, 1.0, vel), 0.62);
    let ost = join(&[spic(from(0.0, 16.0), "0.00.10.0.00.120", 0.6), spic(from(16.0, 32.0), "0010012001001210", 0.7), spic(from(32.0, 40.0), "0010012001001210", 0.82), spic(from(40.0, 48.0), "0.00.10.0.00.120", 0.6)]);
    let ost2 = join(&[stac(&pattern(&from(8.0, 40.0), 3, 62, 77, 38, "..1..2..1..2..1.", 1.0, 0.6), 0.7)]);
    let piano = join(&[pattern(&from(0.0, 16.0), 3, 62, 77, 38, "b.......2...1...", 7.0, 0.45), pattern(&from(16.0, 32.0), 3, 62, 79, 38, "b.....2...1...2.", 5.0, 0.52), pattern(&from(40.0, 48.0), 3, 62, 77, 38, "b.......2...1...", 7.0, 0.42)]);
    let horns = join(&[
        up(&mel("D4:6 A4:6 G4:4 | A4:16 | r:16 | r:16 | D4:6 A4:6 G4:4 | C5:12 Bb4:4 | A4:16 | r:16", bar(8.0), 0.6, B), -12),
        up(&mel("D4:6 A4:6 G4:4 | A4:8 C5:8 | Bb4:6 D5:6 C5:4 | D5:16 | E4:6 Bb4:6 A4:4 | G4:8 E4:8 | F4:8 G4:8 | F#4:8 D#4:8", bar(24.0), 0.75, B), -12),
        up(&mel("A4:16 | A4:8 D5:8 | Bb4:16 | C#5:8 E5:8 | F5:16 | E5:8 C5:8 | D5:8 Bb4:8 | A4:16", bar(32.0), 0.8, B), -10),
    ]);
    let vln = join(&[mel("r:16 | r:16 | r:16 | r:8 F5:8 | E5:16 | G5:16 | F5:8 E5:8 | F#5:8 D#5:8", bar(16.0), 0.55, B), mel("A5:16 | C6:16 | Bb5:16 | A5:8 F5:8 | G5:16 | E5:8 A5:8 | A5:8 G5:8 | A5:8 B5:8", bar(24.0), 0.72, B), up(&mel(ASK, bar(32.0), 0.92, B), 14), mel("B5:16 | A5:8 G5:8 | G5:16 | F#5:16 | r:16 | r:16 | r:16 | r:16", bar(40.0), 0.6, B)]);
    let tpt = up(&mel(ASK, bar(32.0), 0.8, B), 2);
    let pads: Vec<Part> = lines(&harm, 4, 52, 72, 0.7);
    let low = walk(&harm, 28, "x...............", 0.8);
    let pulse = join(&[walk(&from(0.0, 16.0), 33, "x.x.x.x.x.x.x.x.", 0.6), walk(&from(16.0, 40.0), 33, "x.x.x.x.x.x.x.x.", 0.75), walk(&from(40.0, 48.0), 33, "x.......x.......", 0.55)]);
    let tick = join(&[grid(0.0, bar(48.0), "X...o...x...o...", 91.0, 0.6), grid(bar(8.0), bar(32.0), "..o...o...o...o.", 96.0, 0.4)]);
    let taiko = join(&[grid(bar(8.0), bar(8.0), "x...............", 36.0, 0.7), grid(bar(16.0), bar(16.0), "X.....x...x.....", 36.0, 0.75), grid(bar(32.0), bar(8.0), "X..x..x.X..x..xx", 36.0, 0.95), grid(bar(40.0), bar(8.0), "x...............", 36.0, 0.6)]);
    let snare = join(&[grid(bar(24.0), bar(8.0), "o.ooo.ooo.ooo.oo", 60.0, 0.5), grid(bar(32.0), bar(8.0), "o.oox.ooo.oox.ox", 60.0, 0.7)]);
    let roll = vec![Note { t: bar(31.0), d: 16.0, n: 60.0, v: 0.8 }];
    let swells = vec![Note { t: bar(15.0), d: 16.0, n: 60.0, v: 0.5 }, Note { t: bar(23.0), d: 16.0, n: 60.0, v: 0.6 }, Note { t: bar(31.0), d: 16.0, n: 60.0, v: 1.0 }];
    let crash = hits(&[(bar(32.0), 60.0, 0.9), (bar(40.0), 60.0, 0.7)], 8.0);
    Song {
        tempo: vec![(0.0, 124.0)], swing: STRAIGHT, len: bar(48.0), loops: true, hall: (2.2, 5200.0, 0.95), lufs: -16.5,
        stems: vec![
            Stem::new("spiccato", -21.0, -0.15, 0.3, vec![ost]).eq(100.0, 0.0).swell(&[(0.0, 0.55), (bar(16.0), 0.75), (bar(32.0), 1.0), (bar(40.0), 0.8), (bar(48.0), 0.55)]),
            Stem::new("spiccato", -26.0, 0.4, 0.35, vec![ost2]).eq(200.0, 0.0),
            Stem::new("piano", -24.0, 0.1, 0.3, vec![piano]).eq(50.0, 0.0),
            Stem::new("horns", -22.0, 0.3, 0.45, vec![horns]).eq(90.0, 0.0),
            Stem::new("violins", -21.5, -0.3, 0.42, vec![vln]).eq(220.0, 0.0),
            Stem::new("trumpets", -24.0, 0.12, 0.42, vec![tpt]).eq(150.0, 0.0),
            Stem::new("violas", -27.0, 0.0, 0.5, pads).eq(140.0, 0.0).swell(&[(0.0, 0.5), (bar(16.0), 0.6), (bar(32.0), 1.0), (bar(40.0), 0.9), (bar(48.0), 0.5)]),
            Stem::new("basses", -25.5, 0.1, 0.25, vec![low]).swell(&[(0.0, 0.6), (bar(32.0), 1.0), (bar(40.0), 0.8), (bar(48.0), 0.6)]),
            Stem::new("bass", -24.0, 0.0, 0.05, vec![pulse]),
            Stem::new("wood", -34.0, 0.35, 0.3, vec![tick]),
            Stem::new("taiko", -24.0, 0.0, 0.3, vec![taiko]),
            Stem::new("snare", -31.0, -0.1, 0.25, vec![snare, roll]),
            Stem::new("swell", -31.0, 0.0, 0.3, vec![swells]).eq(400.0, 0.0),
            Stem::new("crash", -32.0, 0.2, 0.3, vec![crash]).eq(300.0, 0.0),
        ],
    }
}

/// Crisis and war: the same four notes, with the fifth broken into a tritone.
fn crisis() -> Song {
    let bar = |b: f64| b * B;
    let a = "Cm:32 Db/C:32 Cm:32 Bdim7/C:32";
    let c = "Fm:16 Db:16 Abm:16 G7b9:16 Cm/Eb:16 Dbmaj7:16 Dm7b5:16 G7b9:16";
    let harm = cat(&[chords(a, 0.0, 0), chords(a, bar(8.0), 0), chords(c, bar(16.0), 0), chords(c, bar(24.0), 0), chords(a, bar(32.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let drone = vec![vec![note(0.0, bar(16.0), "C2", 0.8), note(bar(16.0), 63.5, "F1", 0.7), note(bar(20.0), 63.5, "Eb2", 0.7), note(bar(24.0), 63.5, "F1", 0.8), note(bar(28.0), 63.5, "Eb2", 0.8), note(bar(32.0), bar(8.0), "C2", 0.8)], vec![note(0.0, bar(16.0), "G2", 0.6), note(bar(32.0), bar(8.0), "G2", 0.6)]];
    let cello = join(&[
        // C G F G becomes C F# F F#.
        up(&mel("r:32 | C4:6 F#4:6 F4:4 F#4:16 | r:32 | C4:6 F#4:6 F4:4 Ab4:12 G4:4", 0.0, 0.6, 32.0), -12),
        up(&mel("C4:6 G4:6 F4:4 G4:12 Ab4:4 | Db5:6 C5:6 Ab4:4 F4:16 | C4:6 G4:6 F4:4 Eb5:12 D5:4 | D5:6 B4:6 Ab4:4 F4:16", bar(8.0), 0.72, 32.0), -12),
    ]);
    let ost = join(&[stac(&pattern(&from(8.0, 16.0), 3, 48, 63, 36, "0..0..0. 0.0.1...", 1.0, 0.6), 0.6), stac(&pattern(&from(16.0, 32.0), 3, 48, 63, 36, "0.00.01. 0.00.021", 1.0, 0.75), 0.6), stac(&pattern(&from(32.0, 40.0), 3, 48, 63, 36, "0..0..0. ........", 1.0, 0.55), 0.6)]);
    let tbn = join(&[mel("F2:12 r:4 | Db3:12 r:4 | Ab2:12 r:4 | G2:12 r:4 | Eb3:12 r:4 | Db3:12 r:4 | D3:12 r:4 | G2:8 B2:8", bar(16.0), 0.7, B), mel("F2:12 r:4 | Db3:12 r:4 | Ab2:12 r:4 | G2:12 r:4 | Eb3:12 r:4 | Db3:12 r:4 | D3:12 r:4 | G2:8 B2:8", bar(24.0), 0.85, B), mel("C2:14 r:2 | r:16 | Db3:6 C3:6 r:4 | r:16", bar(32.0), 0.7, B)]);
    let tbn2 = join(&[mel("C3:12 r:4 | F3:12 r:4 | Eb3:12 r:4 | F3:12 r:4 | G3:12 r:4 | F3:12 r:4 | Ab3:12 r:4 | F3:16", bar(16.0), 0.65, B), mel("C3:12 r:4 | F3:12 r:4 | Eb3:12 r:4 | F3:12 r:4 | G3:12 r:4 | F3:12 r:4 | Ab3:12 r:4 | F3:16", bar(24.0), 0.8, B)]);
    let horns = mel("C4:3 G4:3 F4:2 G4:8 | Ab4:3 G4:3 F4:2 Db4:8 | Eb4:3 B4:3 Ab4:2 B4:8 | D5:3 B4:3 Ab4:2 F4:8 | C4:3 G4:3 F4:2 G4:8 | C5:3 Ab4:3 F4:2 Ab4:8 | D5:3 C5:3 Ab4:2 F4:8 | D5:8 B4:8", bar(24.0), 0.85, B);
    let vln = join(&[mel("r:32 | Ab5:32 | G5:32 | F#5:32", 0.0, 0.35, 32.0), mel("G5:32 | Ab5:32 | G5:16 Eb5:16 | D5:32", bar(8.0), 0.45, 32.0),
        mel("C6:16 | Ab5:16 | B5:16 | Ab5:16 | G5:16 | F5:16 | Ab5:16 | F5:8 D5:8", bar(16.0), 0.65, B), up(&mel("C4:3 G4:3 F4:2 G4:8 | Ab4:3 G4:3 F4:2 Db4:8 | Eb4:3 B4:3 Ab4:2 B4:8 | D5:3 B4:3 Ab4:2 F4:8 | C4:3 G4:3 F4:2 G4:8 | C5:3 Ab4:3 F4:2 Ab4:8 | D5:3 C5:3 Ab4:2 F4:8 | D5:8 B4:8", bar(24.0), 0.85, B), 12), mel("G5:32 | Ab5:32 | G5:32 | F#5:32", bar(32.0), 0.35, 32.0)]);
    let pads = lines(&harm, 4, 48, 68, 0.6);
    let piano = hits(&[(0.0, 24.0, 0.7), (bar(4.0), 24.0, 0.7), (bar(8.0), 24.0, 0.8), (bar(12.0), 24.0, 0.8), (bar(32.0), 24.0, 0.9), (bar(36.0), 24.0, 0.7)], 30.0);
    let far = join(&[mel("r:16 C5:3 F#5:3 F5:2 F#5:8 | r:32 | r:16 C5:3 F#5:3 F5:2 F#5:8 | r:32", 0.0, 0.3, 32.0), mel("r:32 | r:16 C5:3 F#5:3 F5:2 F#5:8 | r:32 | r:16 B4:3 F5:3 D5:2 Ab4:8", bar(32.0), 0.32, 32.0)]);
    let taiko = join(&[grid(bar(4.0), bar(4.0), "X...............", 33.0, 0.6), grid(bar(8.0), bar(8.0), "X..x............ x..x......x.x...", 33.0, 0.7), grid(bar(16.0), bar(8.0), "X..x..x...X.x... ", 33.0, 0.85), grid(bar(24.0), bar(8.0), "X..x..xxX..x.xxx", 33.0, 1.0), grid(bar(32.0), bar(8.0), "X..x............ ................", 33.0, 0.7)]);
    let high = join(&[grid(bar(16.0), bar(16.0), "....x..x......xx", 45.0, 0.6), grid(bar(24.0), bar(8.0), "..o...o.o.o.o...", 45.0, 0.6)]);
    let snare = grid(bar(24.0), bar(8.0), "x.oox.oox.ooxoxo", 60.0, 0.6);
    let swells = [(7.0, 0.6), (15.0, 0.8), (23.0, 0.9), (31.0, 1.0)].iter().map(|(b, v)| Note { t: bar(*b), d: 16.0, n: 60.0, v: *v }).collect();
    let crash = hits(&[(bar(16.0), 60.0, 0.7), (bar(24.0), 60.0, 0.9), (bar(32.0), 60.0, 0.9)], 8.0);
    Song {
        tempo: vec![(0.0, 88.0)], swing: STRAIGHT, len: bar(40.0), loops: true, hall: (3.2, 3800.0, 1.2), lufs: -17.0,
        stems: vec![
            Stem::new("drone", -24.0, 0.0, 0.3, drone).swell(&[(0.0, 0.7), (bar(16.0), 0.8), (bar(24.0), 1.0), (bar(32.0), 0.9), (bar(40.0), 0.7)]),
            Stem::new("cello", -21.5, -0.1, 0.45, vec![cello]),
            Stem::new("spiccato", -22.5, 0.2, 0.3, vec![ost]).eq(80.0, 0.0).swell(&[(bar(8.0), 0.5), (bar(16.0), 0.75), (bar(24.0), 1.0), (bar(32.0), 0.7), (bar(40.0), 0.4)]),
            Stem::new("trombones", -22.5, 0.25, 0.4, vec![tbn, tbn2]).eq(45.0, 0.0),
            Stem::new("horns", -21.0, -0.2, 0.45, vec![horns]).eq(90.0, 0.0),
            Stem::new("violins", -23.5, -0.3, 0.5, vec![vln]).eq(220.0, 0.0),
            Stem::new("violas", -27.0, 0.1, 0.55, pads).eq(120.0, 0.0).swell(&[(0.0, 0.4), (bar(8.0), 0.5), (bar(16.0), 0.8), (bar(24.0), 1.0), (bar(31.0), 1.0), (bar(33.0), 0.5), (bar(40.0), 0.4)]),
            Stem::new("piano", -25.0, 0.0, 0.5, vec![piano]),
            Stem::new("celesta", -31.0, 0.4, 0.8, vec![far]),
            Stem::new("taiko", -22.0, 0.0, 0.35, vec![taiko]),
            Stem::new("taiko", -28.0, 0.4, 0.35, vec![high]),
            Stem::new("snare", -31.0, -0.2, 0.3, vec![snare]),
            Stem::new("swell", -30.0, 0.0, 0.4, vec![swells]).eq(400.0, 0.0),
            Stem::new("crash", -32.0, 0.2, 0.3, vec![crash]).eq(300.0, 0.0),
        ],
    }
}

/// Lobby, dossiers and betrayal: a bossa with the lights off.
fn backstage() -> Song {
    let bar = |b: f64| b * B;
    let a = "B4:6 F#4:2 G4:3 A4:3 A#4:2 | B4:6 E5:2 D5:3 B4:3 F#4:2 | A4:6 C5:2 E5:3 D5:3 C5:2 | B4:3 A4:3 F#4:2 D#4:8 |
        G4:6 B4:2 F#5:8 | E5:3 C#5:3 G4:2 F#4:8 | B4:3 C5:3 E5:2 B4:8 | B4:3 F#4:3 D4:2 C5:2 A4:2 F#4:2 D#4:2";
    let a_ch = "Em9:16 Cmaj7#11:16 F#m7b5:16 B7b9:16 Em9:16 A13:16 Am9:8 D13:8 Gmaj7:8 B7b9:8";
    let b = "E4:3 B4:3 A4:2 B4:8 | D5:3 B4:3 A4:2 G4:4 A4:4 | A4:3 E5:3 D5:2 E5:6 F#5:2 | G5:3 F#5:3 D#5:2 B4:8 | E5:6 D5:2 B4:8 | C5:3 E5:3 G5:2 F#5:8 | E5:3 D5:3 C5:2 B4:3 A4:3 G4:2 | F#4:8 D#4:8";
    let b_ch = "Em9:16 Cmaj7:16 Am9:16 B7:16 Em7/D:16 Cmaj7#11:16 Am7:8 Em/G:8 F#m7b5:8 B7b9:8";
    let harm = cat(&[chords("Em9:16 Cmaj7#11:16 F#m7b5:16 B7b9:16", 0.0, 0), chords(a_ch, bar(4.0), 0), chords(a_ch, bar(12.0), 0), chords(b_ch, bar(20.0), 0), chords(a_ch, bar(28.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let rhodes = pattern(&harm, 4, 54, 72, 40, "x.....x....x.... ..x...x....x....", 5.0, 0.45);
    let guitar = pattern(&from(4.0, 36.0), 3, 55, 69, 40, "..x..x....x..x.. ..x...x...x..x..", 1.7, 0.45);
    let muted = join(&[mel(a, bar(4.0), 0.62, B), mel(a, bar(28.0), 0.66, B)]);
    let vib = join(&[
        mel("r:8 G5:3 F#5:3 D5:2 | r:8 F#5:4 E5:4 | r:8 C6:3 A5:3 E5:2 | r:8 C5:2 D#5:2 F#5:4 | r:8 D5:4 B4:4 | r:8 G5:3 F#5:3 C#5:2 | r:8 E5:4 B5:4 | r:8 A5:4 F#5:4", bar(12.0), 0.5, B),
        mel("r:16 | r:16 | r:16 | r:8 F#5:4 D#5:4 | r:16 | r:8 B4:4 F#5:4 | r:16 | r:8 E4:3 B4:3 A4:2", bar(28.0), 0.4, B),
        mel("r:16 | r:16 | r:8 E4:3 B4:3 A4:2 | B4:16", 0.0, 0.4, B)]);
    let clar = up(&mel(a, bar(12.0), 0.55, B), -12);
    let cello = up(&mel(b, bar(20.0), 0.75, B), -12);
    let pads = lines(&from(20.0, 28.0), 4, 55, 74, 0.5);
    let bass = walk(&harm, 28, "x.....x.5.....n.", 0.68);
    let rim = grid(bar(2.0), bar(34.0), "x..x..x...x..x..", 60.0, 0.55);
    let brush = join(&[grid(0.0, bar(36.0), "x.o.x.o.x.o.x.oo", 60.0, 0.45)]);
    let shaker = grid(bar(12.0), bar(24.0), "ooxoooxoooxoooxo", 60.0, 0.45);
    let kick = grid(bar(2.0), bar(34.0), "x.....xo.....ox.", 36.0, 0.32);
    Song {
        tempo: vec![(0.0, 72.0)], swing: [0.0, 1.10, 2.0, 3.05], len: bar(36.0), loops: true, hall: (1.8, 4200.0, 0.85), lufs: -18.5,
        stems: vec![
            Stem::new("rhodes", -23.0, 0.0, 0.2, vec![rhodes]).eq(90.0, 0.0),
            Stem::new("nylon", -27.0, -0.4, 0.14, vec![guitar]).eq(110.0, 0.0),
            Stem::new("muted", -22.5, 0.12, 0.35, vec![muted]).eq(200.0, 0.0),
            Stem::new("vibes", -25.0, 0.4, 0.35, vec![vib]),
            Stem::new("clarinet", -23.0, -0.2, 0.3, vec![clar]).eq(80.0, 0.0),
            Stem::new("cello", -21.0, 0.0, 0.35, vec![cello]),
            Stem::new("violas", -28.0, 0.2, 0.5, pads).eq(140.0, 0.0),
            Stem::new("bass", -21.5, 0.0, 0.05, vec![bass]),
            Stem::new("rim", -33.0, 0.3, 0.2, vec![rim]),
            Stem::new("brush", -34.0, -0.15, 0.12, vec![brush]),
            Stem::new("shaker", -39.0, 0.5, 0.12, vec![shaker]),
            Stem::new("zabumba", -30.0, 0.0, 0.05, vec![kick]).eq(0.0, 900.0),
        ],
    }
}

/// The oath. The theme, at last, in the major.
fn inauguration() -> Song {
    let bar = |b: f64| b * B;
    let harm = cat(&[chords("Dsus4:16 D:16", 0.0, 0), chords(JOY_CH, bar(2.0), 0), chords(HOPE_CH, bar(10.0), -3), chords(JOY_CH, bar(18.0), 0), chords("Bbmaj7:16 C:16 D:32", bar(26.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    // The hope of the main theme, three semitones lower, turned towards home.
    let hope = "F#4:6 A4:2 D5:8 | C#5:3 B4:3 A4:2 E4:8 | D4:6 F#4:2 B4:8 | A4:3 G4:3 F#4:2 D4:8 | G4:6 B4:2 E5!:8 | D5:3 C#5:3 B4:2 C#5:8 | D5:3 C#5:3 B4:2 A4:3 G4:3 F#4:2 | B4:8 C#5:8";
    let mut harm2 = from(0.0, 17.0);
    harm2.extend(chords("Em7:8 A7:8", bar(17.0), 0));
    harm2.extend(from(18.0, 40.0));
    let from = |a: f64, b: f64| -> Vec<Chord> { harm2.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let end = "D5:3 F5:3 A5:2 Bb5:8 | C6:3 G5:3 E5:2 G5:8 | A5:3 F#5:3 D5:2 A5:8 | F#5:16";
    let tpt = join(&[mel("r:8 D4:3 A4:3 G4:2 | A4:16", 0.0, 0.7, B), mel(JOY, bar(18.0), 0.85, B), up(&mel(end, bar(26.0), 0.85, B), -12)]);
    let horns = join(&[mel(JOY, bar(2.0), 0.68, B), up(&mel("A4:16 | A4:8 C#5:8 | B4:16 | A4:16 | B4:8 G4:8 | A#4:16 | B4:8 B4:8 | G4:8 A4:8", bar(10.0), 0.6, B), -12), up(&mel("F#4:16 | G4:8 B4:8 | B4:16 | A4:8 C#5:8 | A4:16 | C#5:8 A4:8 | B4:8 G4:8 | A4:16", bar(18.0), 0.75, B), 0)]);
    let vln = join(&[up(&mel(hope, bar(10.0), 0.8, B), 12), up(&mel(JOY, bar(18.0), 0.92, B), 12), mel(end, bar(26.0), 0.9, B)]);
    let brass = lines(&harm2, 3, 48, 64, 0.65);
    let pads = lines(&harm2, 4, 55, 74, 0.7);
    let choir = lines(&from(10.0, 40.0), 4, 57, 78, 0.75);
    let low = walk(&harm2, 28, "x.......x.......", 0.8);
    let harp = pattern(&from(10.0, 28.0), 4, 57, 74, 38, "b.0123456...3.1.", 8.0, 0.5);
    let bells = join(&[mel("r:16 | r:16 | r:16 | r:16 | r:16 | r:16 | r:16 | r:16 | D5:3 A5:3 G5:2 A5:8 | r:16 | D6:16 | r:16", bar(18.0), 0.5, B), mel("D5:8 r:8 | r:16", bar(28.0), 0.5, B)]);
    let timp = hits(&[(bar(1.0) + 8.0, 45.0, 0.4), (bar(1.0) + 12.0, 45.0, 0.55), (bar(1.0) + 14.0, 45.0, 0.6), (bar(2.0), 38.0, 0.8), (bar(5.0), 45.0, 0.6), (bar(6.0), 42.0, 0.5), (bar(9.0), 45.0, 0.7), (bar(9.0) + 8.0, 38.0, 0.8), (bar(10.0), 38.0, 0.7), (bar(14.0), 40.0, 0.7),
        (bar(17.0), 40.0, 0.6), (bar(17.0) + 8.0, 45.0, 0.7), (bar(17.0) + 12.0, 45.0, 0.85), (bar(17.0) + 14.0, 45.0, 0.95), (bar(18.0), 38.0, 1.0), (bar(20.0), 40.0, 0.8), (bar(21.0), 45.0, 0.85), (bar(22.0), 42.0, 0.8), (bar(25.0), 45.0, 0.9), (bar(26.0), 46.0, 1.0), (bar(27.0), 36.0, 0.95), (bar(28.0), 38.0, 1.0),
        (bar(28.0) + 6.0, 45.0, 0.6), (bar(28.0) + 8.0, 38.0, 0.8), (bar(29.0), 38.0, 1.0)], 8.0);
    let roll = vec![Note { t: bar(1.0), d: 16.0, n: 60.0, v: 0.5 }, Note { t: bar(17.0), d: 16.0, n: 60.0, v: 0.8 }, Note { t: bar(27.0), d: 16.0, n: 60.0, v: 0.8 }];
    let snare = grid(bar(18.0), bar(8.0), "x...o.oox...o.oo", 60.0, 0.6);
    let surdo = grid(bar(10.0), bar(18.0), "x.......X.....o.", 34.0, 0.7);
    let crash = hits(&[(bar(10.0), 60.0, 0.5), (bar(18.0), 60.0, 0.9), (bar(26.0), 60.0, 0.8), (bar(28.0), 60.0, 0.9)], 16.0);
    let swells = vec![Note { t: bar(9.0), d: 16.0, n: 60.0, v: 0.6 }, Note { t: bar(17.0), d: 16.0, n: 60.0, v: 1.0 }];
    Song {
        tempo: vec![(0.0, 78.0), (bar(17.0), 80.0), (bar(18.0), 82.0), (bar(26.0), 80.0), (bar(28.0), 70.0), (bar(29.0), 62.0)], swing: STRAIGHT, len: bar(30.0), loops: false, hall: (3.0, 5400.0, 1.15), lufs: -15.5,
        stems: vec![
            Stem::new("trumpets", -21.5, 0.15, 0.4, vec![tpt]).eq(150.0, 0.0),
            Stem::new("horns", -21.0, -0.25, 0.45, vec![horns]).eq(90.0, 0.0),
            Stem::new("violins", -20.5, -0.3, 0.42, vec![vln]).eq(200.0, 0.0),
            Stem::new("trombones", -25.0, 0.3, 0.42, brass).eq(70.0, 0.0).swell(&[(0.0, 0.7), (bar(10.0), 0.6), (bar(18.0), 1.0)]),
            Stem::new("violas", -26.0, 0.15, 0.45, pads).eq(140.0, 0.0).swell(&[(0.0, 0.3), (bar(2.0), 0.6), (bar(10.0), 0.6), (bar(17.0), 0.8), (bar(18.0), 1.0)]),
            Stem::new("choir", -24.0, 0.0, 0.6, choir).eq(180.0, 0.0).swell(&[(bar(10.0), 0.6), (bar(18.0), 1.0)]),
            Stem::new("basses", -24.0, 0.2, 0.25, vec![low]),
            Stem::new("harp", -28.0, -0.45, 0.4, vec![harp]),
            Stem::new("glock", -32.0, 0.35, 0.5, vec![bells]),
            Stem::new("timpani", -23.0, 0.0, 0.35, vec![timp]),
            Stem::new("snare", -31.0, 0.1, 0.3, vec![roll, snare]),
            Stem::new("surdo", -27.0, 0.0, 0.25, vec![surdo]),
            Stem::new("crash", -30.0, -0.1, 0.3, vec![crash]).eq(300.0, 0.0),
            Stem::new("swell", -31.0, 0.0, 0.3, vec![swells]).eq(400.0, 0.0),
        ],
    }
}

/// The end of a life in politics, and what stays: a waltz for a piano in an empty room.
fn legacy() -> Song {
    const W: f64 = 12.0;
    let bar = |b: f64| b * W;
    let ask = "D4:6 A4:4 G4:2 | A4:12 | C5:6 A4:4 G4:2 | F4:8 G4:4 | G4:6 D5:4 C5:2 | D5:8 E5:4 | F5:6 E5:4 C#5:2 | A4:12 |
        D4:6 A4:4 G4:2 | A4:12 | C5:6 E5:4 D5:2 | C5:12 | D5:4 C5:4 Bb4:4 | A4:4 G4:4 F4:4 | E4:6 G4:2 C#4:4 | D4:12";
    let ask_ch = "Dm9:24 Bbmaj7:24 Gm9:24 A7:12 A7/C#:12 Dm9:24 Fmaj7:24 Bbmaj7:12 Gm7:12 A7:12 Dm:12";
    let hope = "A4:8 C5:4 | F5:12 | E5:6 D5:4 C5:2 | G4:12 | F4:8 A4:4 | D5:12 | C5:6 Bb4:4 A4:2 | F4:12 |
        Bb4:8 D5:4 | G5:12 | F5:6 E5:4 D5:2 | E5:12 | F5:4 E5:4 D5:4 | C5:4 Bb4:4 A4:4 | D5:12 | C#5:12";
    let hope_ch = "Fmaj9:24 C/E:24 Dm9:24 Bbmaj9:24 Gm9:24 A7/C#:24 Bbmaj7:12 Gm6:12 A7sus4:12 A7:12";
    let coda = "Bbmaj9:24 Gm9:12 A7sus4:12 Dadd9:36";
    let harm = cat(&[chords("Dm9:24 Bbmaj9:24", 0.0, 0), chords(ask_ch, bar(4.0), 0), chords(hope_ch, bar(20.0), 0), chords(ask_ch, bar(36.0), 0), chords(coda, bar(52.0), 0)]);
    let from = |a: f64, b: f64| -> Vec<Chord> { harm.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect() };
    let left = |a: f64, b: f64, v: f32| pattern(&from(a, b), 3, 50, 65, 38, "b...0.1.2.1.", 11.0, v);
    let right = join(&[up(&mel(ask, bar(4.0), 0.56, W), 12), up(&mel(ask, bar(36.0), 0.6, W), 12), mel("D5:6 A5:4 G5:2 | A5:12 | D5:6 A5:4 G5:2 | A5:12 | F#6:12 | r:12 | r:12", bar(52.0), 0.4, W)]);
    let inner = pattern(&from(20.0, 36.0), 4, 62, 79, 38, "....3...2...", 8.0, 0.3);
    let lefts = join(&[left(0.0, 4.0, 0.36), left(4.0, 20.0, 0.36), left(20.0, 36.0, 0.42), left(36.0, 52.0, 0.42), pattern(&from(52.0, 59.0)[..3], 3, 50, 65, 38, "b...0.1.2.1.", 12.0, 0.32), vec![note(bar(56.0), 36.0, "D2", 0.4), note(bar(56.0) + 0.5, 36.0, "A2", 0.3), note(bar(56.0) + 1.0, 36.0, "F#3", 0.3), note(bar(56.0) + 1.5, 36.0, "E4", 0.28)]]);
    let cello = join(&[up(&mel(hope, bar(20.0), 0.75, W), -12), up(&mel("A4:24 | D5:24 | Bb4:24 | C#5:12 E5:12 | F5:24 | E5:12 C5:12 | D5:12 Bb4:12 | A4:12 F4:12", bar(36.0), 0.55, 24.0), -12), up(&mel("D4:6 A4:4 G4:2 | A4:12 | G4:12 | E4:12", bar(52.0), 0.5, W), -12), vec![note(bar(56.0), 36.0, "F#3", 0.5)]]);
    let mut pads = lines(&from(20.0, 36.0), 4, 53, 72, 0.45);
    for (p, l) in pads.iter_mut().zip(lines(&from(36.0, 59.0), 4, 53, 74, 0.55)) { p.extend(l) }
    // A hand that breathes: every phrase of four bars leans forward and waits at the end.
    let mut tempo = vec![(0.0, 84.0)];
    for p in 1..14 {
        let t = bar(p as f64 * 4.0);
        tempo.push((t - 18.0, 92.0 + if (5..9).contains(&p) { 6.0 } else { 0.0 }));
        tempo.push((t - 3.0, 78.0));
        tempo.push((t + 3.0, 86.0));
    }
    tempo.push((bar(55.0), 72.0));
    tempo.push((bar(56.0), 60.0));
    Song {
        tempo, swing: STRAIGHT, len: bar(59.0), loops: false, hall: (3.0, 4200.0, 1.05), lufs: -19.0,
        stems: vec![
            Stem::new("felt", -20.5, 0.08, 0.28, vec![right, inner]).eq(60.0, 0.0),
            Stem::new("felt", -24.0, -0.08, 0.24, vec![lefts]).eq(45.0, 0.0),
            Stem::new("cello", -22.0, -0.1, 0.42, vec![cello]).swell(&[(bar(20.0), 0.55), (bar(24.0), 0.8), (bar(32.0), 1.0), (bar(36.0), 0.75), (bar(52.0), 0.75), (bar(56.0), 0.7), (bar(59.0), 0.05)]),
            Stem::new("violas", -28.0, 0.1, 0.6, pads).eq(150.0, 6000.0)
                .swell(&[(bar(20.0), 0.05), (bar(24.0), 0.5), (bar(32.0), 1.0), (bar(37.0), 0.6), (bar(48.0), 0.8), (bar(56.0), 0.6), (bar(59.0), 0.05)]),
        ],
    }
}
