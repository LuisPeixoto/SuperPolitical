//! The music, taken from what the game is about.
//!
//! - *The world advances without you*: a low pulse that never stops.
//! - *Cause before event*: `CHAIN`, a bass of eight notes that goes down, each one pulling the next. Every track has it.
//! - *One orange dot among hundreds*: `VOICE`, one line against the mass: a grand piano in octaves, with the violins above it.
//! - *Rise, fall and legacy*: the voice leaps and falls back by half a step. A minor sixth, a major sixth, an octave: each
//!   leap wants more, and the phrase ends lower than it began.
//! - *The State*: `STATE`, a chorale that belongs to nobody.

use crate::mix::{phrase, Song, Stem};
use crate::score::*;

type Make = fn() -> Song;

pub fn all() -> Vec<(&'static str, Make)> {
    vec![
        ("01-tema-principal", main_theme as Make),
        ("02-um-mundo-que-nao-espera", world),
        ("03-primeiro-mandato", first_term),
        ("04-gabinete", cabinet),
        ("05-campanha", campaign),
        ("06-noite-de-apuracao", election),
        ("07-sala-de-crise", crisis),
        ("08-dossie", dossier),
        ("09-posse", inauguration),
        ("10-queda-e-legado", legacy),
        ("11-tema-ao-piano", piano_theme),
        ("12-tema-so-piano", piano_alone),
    ]
}

/// Where to hear each instrument alone: name of the file, track, instrument, first and last bar, loudness.
pub const SOLOS: &[(&str, &str, &str, f64, f64, f32)] = &[
    ("01-piano-de-cauda", "02", "piano", 16.0, 22.0, -19.0),
    ("02-violinos", "01", "violins", 30.0, 36.0, -19.0),
    ("03-violinos-no-tema", "03", "violins", 10.0, 16.0, -19.0),
    ("04-contrabaixos-com-arco", "01", "basses", 24.0, 30.0, -19.0),
    ("05-cordas-curtas", "05", "spiccato", 8.0, 16.0, -19.0),
    ("06-trompas", "01", "horns", 24.0, 30.0, -19.0),
    ("07-trombones", "07", "trombones", 24.0, 30.0, -19.0),
    ("08-trompas-na-posse", "09", "horns", 12.0, 18.0, -19.0),
    ("09-coro", "01", "choir", 32.0, 38.0, -19.0),
    ("10-murmurio", "02", "hum", 0.0, 6.0, -19.0),
    ("11-piano-abafado", "10", "felt", 1.0, 7.0, -19.0),
    ("12-piano-eletrico-rhodes", "08", "rhodes", 0.0, 5.0, -20.0),
    ("13-violao", "03", "nylon", 2.0, 8.0, -19.0),
    ("14-contrabaixo-dedilhado", "08", "bass", 0.0, 5.0, -20.0),
    ("15-timpanos", "01", "timpani", 23.0, 29.0, -21.0),
    ("16-taiko", "05", "taiko", 32.0, 40.0, -21.0),
    ("17-surdo", "05", "surdo", 32.0, 40.0, -21.0),
    ("18-caixa", "09", "snare", 0.0, 5.0, -24.0),
    ("19-sino", "09", "bell", 0.0, 4.0, -21.0),
    ("20-prato-crescendo", "06", "swell", 22.0, 26.0, -23.0),
    ("21-coracao", "01", "heart", 0.0, 5.0, -24.0),
    ("22-relogio", "06", "tick", 0.0, 8.0, -32.0),
    ("23-contrabaixo-pulsando", "06", "bass", 4.0, 20.0, -20.0),
    ("24-nota-de-fundo", "07", "drone", 0.0, 5.0, -21.0),
];

const B: f64 = 16.0;
/// Bars in one turn of the chain.
const TURN: f64 = 8.0;

const CHAIN: &str = "Dm:16 Dm/C:16 G/B:16 Bbmaj7:16 Dm/A:16 Gm:16 Ebmaj7:16 A7:16";
const VOICE: &str = "D4:4 Bb4!:8 A4:4 | F4:12 E4:4 | D4:4 B4!:8 A4:4 | D5:6 C5:2 A4:8 | D4:4 D5!:8 C5:4 | Bb4:12 A4:4 | G4:6 Bb4:6 A4:4 | G4:4 E4:4 C#4:8";
/// What the others sing over the voice, long and high.
const ABOVE: &str = "F5:16 | F5:8 E5:8 | D5:16 | D5:8 F5:8 | A5:16 | G5:16 | G5:8 D5:8 | E5:8 C#5:8";
const STATE_CH: &str = "Bb:16 F/A:16 Gm:16 D/F#:16 Gm:16 Ebmaj7:16 Cm7:16 A7sus4:8 A7:8";
const STATE: &str = "F4:12 G4:4 | A4:8 F4:8 | G4:12 A4:4 | A4:8 F#4:8 | Bb4:12 C5:4 | D5!:8 Bb4:8 | C5:6 Bb4:6 G4:4 | A4:8 C#5:8";

/// Rhythms. The old 3 + 3 + 2 of the country is still there, but under the floor.
const LOW: &str = "0..0..0.0..0..0.";
const DRIVE: &str = "0.00.00.0.00.01.";

fn chords(t: &str, start: f64, semis: i32) -> Vec<Chord> {
    let mut c = prog(t, start);
    for x in &mut c {
        x.bass = (x.bass + semis).rem_euclid(12);
        x.tones.iter_mut().for_each(|p| *p = (*p + semis).rem_euclid(12));
    }
    c
}

fn bar(b: f64) -> f64 {
    b * B
}

/// One turn of the piece: the chain (`c`) or the State (`s`), some semitones away from home.
fn turns(plan: &[(char, i32)], start: f64) -> Vec<Chord> {
    let mut out = vec![];
    for (i, (k, semis)) in plan.iter().enumerate() {
        out.extend(chords(if *k == 'c' { CHAIN } else { STATE_CH }, start + bar(TURN) * i as f64, *semis));
    }
    out
}

fn cut(h: &[Chord], a: f64, b: f64) -> Vec<Chord> {
    h.iter().filter(|c| c.t >= bar(a) && c.t < bar(b)).cloned().collect()
}

fn note(t: f64, d: f64, n: &str, v: f32) -> Note {
    Note { t, d, n: pitch(n) as f32, v }
}

fn hits(list: &[(f64, &str, f32)], d: f64) -> Part {
    list.iter().map(|(b, n, v)| note(bar(*b), d, n, *v)).collect()
}

fn voice_at(b: f64, semis: i32, v: f32) -> Part {
    up(&mel(VOICE, bar(b), v, B), semis)
}
fn above_at(b: f64, semis: i32, v: f32) -> Part {
    up(&mel(ABOVE, bar(b), v, B), semis)
}
fn state_at(b: f64, semis: i32, v: f32) -> Part {
    up(&mel(STATE, bar(b), v, B), semis)
}

/// The chain itself, one long note for each link.
fn ground(ch: &[Chord], lo: i32, v: f32) -> Part {
    ch.iter().map(|c| Note { t: c.t, d: c.d, n: bass_of(c, lo) as f32, v }).collect()
}

/// The same bass, repeated with a rhythm: the pulse under the floor.
fn throb(ch: &[Chord], lo: i32, pat: &str, d: f64, v: f32) -> Part {
    pattern(ch, 1, lo, lo + 23, lo, &pat.replace('x', "b"), d, v)
}

/// The voice on a grand piano: in octaves, with the pedal down, so that it stands alone against an orchestra.
fn grand(p: &Part) -> Part {
    let sung: Part = phrase(p).iter().map(|n| Note { d: n.d + 2.0, ..*n }).collect();
    let other = sung.iter().map(|n| Note { n: if n.n < 57.0 { n.n + 12.0 } else { n.n - 12.0 }, v: n.v * 0.8, ..*n }).collect();
    join(&[sung, other])
}

/// The voice on the violins, an octave up where it goes under their lowest string: everywhere but in the bars `from` to `to`.
fn lift(p: &Part, from: f64, to: f64) -> Part {
    p.iter().map(|n| Note { n: if (bar(from)..bar(to)).contains(&n.t) { n.n } else { n.n + 12.0 }, ..*n }).collect()
}

/// The voice sung by a choir: women above, men an octave below.
fn chorus(low: &Part) -> Vec<Part> {
    let men = phrase(low);
    vec![up(&men, 12), vel(&men, 0.85)]
}

/// Low, short bows.
fn bows(ch: &[Chord], lo: i32, hi: i32, pat: &str, v: f32) -> Part {
    stac(&pattern(ch, 3, lo, hi, lo, pat, 1.0, v), 0.7)
}

/// Two beats of a heart, once in each bar.
fn heart(a: f64, b: f64, v: f32) -> Part {
    grid(bar(a), bar(b - a), "x..o............", 33.0, v)
}

/// The day that passes.
fn clock(a: f64, b: f64, pat: &str, v: f32) -> Part {
    grid(bar(a), bar(b - a), pat, 60.0, v)
}

fn grow(b: f64, bars: f64, v: f32) -> Note {
    Note { t: bar(b), d: bar(bars), n: 60.0, v }
}

/// The entrance of the theme, at 0:33 of the first track, played by different hands over the same quiet floor. For choosing
/// an instrument before the ten tracks change.
pub fn sketches() -> Vec<(&'static str, Song)> {
    let h = turns(&[('c', 0)], 0.0);
    let theme = voice_at(0.0, 0, 0.8);
    let low = voice_at(0.0, -12, 0.8);
    // A plucked melody in octaves, the thumb softer than the finger.
    let octaves = |v: f32| -> Vec<Part> {
        let sung: Part = phrase(&theme).iter().map(|n| Note { d: n.d + 2.0, v: n.v * v, ..*n }).collect();
        vec![sung.clone(), up(&vel(&sung, 0.6), -12)]
    };
    // What the hand does while the melody waits.
    let fill = |v: f32| pattern(&h, 3, 50, 64, 40, "......0...1...2.", 7.0, v);
    // One finger, eight times in each beat, so that a plucked note can be held.
    let tremolo: Part = phrase(&theme)
        .iter()
        .flat_map(|n| {
            (0..(n.d * 2.0) as usize).map(|i| {
                let x = i as f32 / (n.d * 2.0) as f32;
                Note { t: n.t + i as f64 * 0.5, d: 0.9, n: n.n, v: n.v * (0.55 + 0.25 * (std::f32::consts::PI * x).sin()) * if i == 0 { 1.3 } else { 1.0 } }
            })
        })
        .collect();
    let thumb = pattern(&h, 3, 50, 62, 38, "b...0...1...2...", 9.0, 0.5);
    let sing = |inst, level, hall, p: &Part| Stem::new(inst, level, 0.0, hall, vec![p.clone()]);
    let options: Vec<(&'static str, Vec<Stem>)> = vec![
        ("1-violao", vec![Stem::new("nylon", -19.5, 0.0, 0.32, [octaves(1.0), vec![fill(0.34)]].concat()).eq(60.0, 0.0)]),
        ("2-violao-tremolo", vec![Stem::new("nylon", -20.5, 0.08, 0.36, vec![tremolo]).eq(120.0, 0.0), Stem::new("nylon", -24.0, -0.2, 0.32, vec![thumb]).eq(60.0, 0.0)]),
        ("3-violao-e-piano-de-cauda", vec![Stem::new("nylon", -21.0, -0.2, 0.32, octaves(1.0)).eq(60.0, 0.0), Stem::new("piano", -22.5, 0.15, 0.4, vec![grand(&low)])]),
        ("4-violao-e-murmurio", vec![Stem::new("nylon", -20.0, 0.0, 0.32, octaves(1.0)).eq(60.0, 0.0), Stem::new("hum", -25.5, 0.0, 0.7, lines(&h, 4, 50, 69, 0.6)).eq(110.0, 3000.0)]),
        ("5-viola-de-aco", vec![Stem::new("steel", -20.0, 0.0, 0.36, [octaves(0.8), vec![fill(0.3)]].concat()).eq(60.0, 5500.0)]),
        ("6-piano-de-cauda", vec![sing("piano", -19.5, 0.42, &grand(&low))]),
        ("7-piano-abafado", vec![sing("felt", -19.5, 0.42, &grand(&low))]),
        ("8-harpa", vec![Stem::new("harp", -19.5, 0.0, 0.42, [octaves(1.0), vec![fill(0.4)]].concat())]),
        ("9-trompas", vec![sing("horns", -20.5, 0.6, &low).eq(80.0, 2500.0)]),
        ("10-murmurio-e-piano", vec![sing("hum", -21.5, 0.6, &theme).eq(120.0, 3500.0), sing("piano", -22.5, 0.42, &grand(&low))]),
        ("11-murmurio-e-violino-solo", vec![sing("violin", -20.5, 0.5, &theme).eq(180.0, 5000.0), Stem::new("hum", -23.0, 0.0, 0.7, lines(&h, 4, 50, 69, 0.6)).eq(110.0, 3000.0)]),
        ("12-murmurio-e-violinos", vec![sing("violins", -21.0, 0.55, &theme).eq(180.0, 5000.0), Stem::new("hum", -23.0, 0.0, 0.7, lines(&h, 4, 50, 69, 0.6)).eq(110.0, 3000.0)]),
        ("13-trompas-com-murmurio", vec![sing("horns", -20.5, 0.6, &low).eq(80.0, 2500.0), Stem::new("hum", -23.0, 0.0, 0.7, lines(&h, 4, 53, 72, 0.6)).eq(110.0, 3000.0)]),
        ("14-murmurio-com-trompas", vec![sing("hum", -20.5, 0.6, &theme).eq(120.0, 3500.0), Stem::new("horns", -24.5, 0.0, 0.65, lines(&h, 3, 45, 60, 0.5)).eq(80.0, 1800.0)]),
        ("15-coral-murmurio-e-trompas", vec![sing("hum", -22.0, 0.6, &theme).eq(120.0, 3500.0), Stem::new("choir", -21.0, 0.0, 0.65, chorus(&low)).eq(90.0, 4500.0), Stem::new("horns", -24.5, 0.0, 0.65, lines(&h, 3, 45, 60, 0.5)).eq(80.0, 1800.0)]),
    ];
    options
        .into_iter()
        .map(|(name, mut stems)| {
            stems.push(Stem::new("heart", -27.0, 0.0, 0.25, vec![heart(0.0, TURN, 0.7)]));
            stems.push(Stem::new("felt", -26.0, 0.0, 0.5, vec![ground(&h, 26, 0.45)]));
            stems.push(Stem::new("bass", -26.0, 0.0, 0.12, vec![ground(&h, 28, 0.55)]));
            let song = Song { tempo: vec![(0.0, 61.0), (bar(6.0), 62.0), (bar(8.0), 56.0)], swing: STRAIGHT, len: bar(TURN), loops: false, hall: (3.4, 3800.0, 1.2), lufs: -18.0, stems };
            (name, song)
        })
        .collect()
}

/// Main menu. The chain alone in the dark, one voice over it, then everybody, then the voice alone again.
fn main_theme() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 0), ('s', 0), ('c', 0)], 0.0);
    let end = bar(48.0);
    let piano = join(&[
        ground(&cut(&h, 0.0, 16.0), 26, 0.52), ground(&cut(&h, 0.0, 8.0), 38, 0.34),
        mel("r:4 D5:4 Bb5:8 | A5:16 | r:4 D5:4 B5:8 | A5:16 | r:16 | r:16 | r:16 | r:16", 0.0, 0.34, B),
        ground(&cut(&h, 40.0, 48.0), 26, 0.45),
        mel("D5:4 Bb5:8 A5:4 | F5:12 E5:4 | D5:4 B5:8 A5:4 | A5:16 | D5:4 D6:8 C6:4 | Bb5:12 A5:4 | r:16 | r:16", bar(40.0), 0.38, B),
        vec![note(end, 32.0, "D1", 0.5), note(end, 32.0, "D2", 0.4), note(end + 2.0, 30.0, "A2", 0.26)],
    ]);
    let lead = join(&[voice_at(8.0, -12, 0.85), voice_at(24.0, -12, 0.85), state_at(32.0, -12, 0.8),
        mel("r:16 | r:16 | r:16 | r:16 | r:16 | r:16 | G3:6 Bb3:6 A3:4 | G3:4 E3:4 C#3:8", bar(40.0), 0.7, B), vec![note(end, 28.0, "D3", 0.6)]]);
    let violins = join(&[above_at(24.0, 0, 0.8), state_at(32.0, 12, 0.95)]);
    let horns = join(&[state_at(16.0, -12, 0.62), voice_at(24.0, -12, 0.85), state_at(32.0, 0, 0.9)]);
    let pads = lines(&cut(&h, 16.0, 48.0), 4, 50, 69, 0.7);
    let choir = lines(&cut(&h, 24.0, 40.0), 4, 53, 72, 0.7);
    let brass = lines(&cut(&h, 32.0, 40.0), 3, 43, 60, 0.75);
    let low = ground(&cut(&h, 16.0, 48.0), 28, 0.8);
    let ost = join(&[bows(&cut(&h, 16.0, 24.0), 38, 55, LOW, 0.55), bows(&cut(&h, 24.0, 40.0), 38, 55, DRIVE, 0.8)]);
    let surdo = join(&[grid(bar(16.0), bar(8.0), "x...............", 33.0, 0.5), grid(bar(24.0), bar(16.0), "X.....x.x.....x.", 33.0, 0.85)]);
    let timp = hits(&[(23.0, "A2", 0.4), (23.5, "A2", 0.6), (23.75, "A2", 0.8), (24.0, "D2", 1.0), (28.0, "A2", 0.8), (31.0, "A2", 0.8), (31.5, "A2", 0.9), (31.75, "A2", 0.95),
        (32.0, "Bb2", 1.0), (34.0, "G2", 0.8), (36.0, "G2", 0.9), (39.0, "A2", 0.95), (39.5, "A2", 0.8), (40.0, "D2", 0.9)], 12.0);
    Song {
        tempo: vec![(0.0, 60.0), (bar(16.0), 63.0), (bar(23.0), 63.0), (bar(24.0), 66.0), (bar(38.0), 66.0), (bar(40.0), 58.0), (bar(46.0), 54.0), (end, 48.0)],
        swing: STRAIGHT, len: bar(50.0), loops: false, hall: (3.4, 3800.0, 1.2), lufs: -17.0,
        stems: vec![
            Stem::new("heart", -25.0, 0.0, 0.25, vec![heart(0.0, 24.0, 0.7), heart(40.0, 50.0, 0.6)]),
            Stem::new("felt", -23.0, 0.0, 0.5, vec![piano]),
            Stem::new("drone", -31.0, 0.0, 0.4, vec![vec![note(0.0, bar(8.0), "D2", 0.7)]]),
            Stem::new("choir", -20.0, 0.0, 0.6, chorus(&lead)).eq(90.0, 4500.0).swell(&[(bar(8.0), 0.6), (bar(12.0), 0.85), (bar(24.0), 1.0), (end, 0.8), (bar(49.7), 0.05)]),
            Stem::new("hum", -21.5, 0.0, 0.6, vec![up(&lead, 12)]).eq(120.0, 3500.0).swell(&[(bar(8.0), 0.6), (bar(12.0), 0.85), (bar(24.0), 1.0), (end, 0.8), (bar(49.7), 0.05)]),
            Stem::new("horns", -24.5, 0.0, 0.65, lines(&cut(&h, 8.0, 16.0), 3, 45, 60, 0.5)).eq(80.0, 1800.0),
            Stem::new("bass", -26.0, 0.0, 0.12, vec![ground(&cut(&h, 8.0, 16.0), 28, 0.55)]),
            Stem::new("violins", -23.0, -0.3, 0.5, vec![violins]).eq(200.0, 7000.0),
            Stem::new("hum", -26.5, 0.0, 0.7, pads).eq(110.0, 3000.0)
                .swell(&[(bar(16.0), 0.5), (bar(23.0), 0.8), (bar(24.0), 1.0), (bar(39.0), 1.0), (bar(41.0), 0.4), (bar(48.0), 0.15)]),
            Stem::new("horns", -21.5, 0.25, 0.55, vec![horns]).eq(80.0, 0.0),
            Stem::new("trombones", -24.0, 0.2, 0.45, brass).eq(60.0, 0.0),
            Stem::new("choir", -26.0, 0.0, 0.7, choir).eq(180.0, 5000.0).swell(&[(bar(24.0), 0.4), (bar(31.0), 0.8), (bar(32.0), 1.0), (bar(40.0), 0.9)]),
            Stem::new("basses", -23.0, 0.0, 0.3, vec![low]).swell(&[(bar(8.0), 0.4), (bar(16.0), 0.7), (bar(24.0), 1.0), (bar(39.0), 1.0), (bar(41.0), 0.5), (bar(48.0), 0.3)]),
            Stem::new("spiccato", -25.0, -0.15, 0.3, vec![ost]).eq(60.0, 5000.0),
            Stem::new("surdo", -24.5, 0.0, 0.3, vec![surdo]),
            Stem::new("timpani", -24.0, 0.1, 0.45, vec![timp]),
            Stem::new("swell", -31.0, 0.0, 0.4, vec![vec![grow(22.0, 2.0, 0.8), grow(31.0, 1.0, 1.0)]]).eq(300.0, 7000.0),
        ],
    }
}

const LOOP: &str = "Dm:16 Bbmaj7:16 F:16 C/E:16 Gm:16 Dm/F:16 Ebmaj7:16 A7sus4:8 A7:8";
/// The leap that falls, four times over four chords: a melody a child could sing back.
const WISH: &str = "D5:4 Bb5!:4 A5:8 | F5:6 E5:2 D5:8 | C5:4 A5!:4 G5:8 | E5:6 D5:2 C5:8 | D5:4 Bb5!:4 A5:4 G5:4 | A5:4 D6!:8 C6:4 | Bb5:6 A5:2 G5:8 | G5:4 E5:4 F5:4 E5:4";

/// Another main theme, for a piano. A small figure that never stops turning, one melody, and a whole country that joins it
/// little by little, until only the first three notes are left.
fn piano_theme() -> Song {
    let h = [
        prog("Dm:64", 0.0), prog(LOOP, bar(4.0)), prog(LOOP, bar(12.0)), chords(CHAIN, bar(20.0), 0), chords(CHAIN, bar(28.0), 0), prog(LOOP, bar(36.0)), prog(LOOP, bar(44.0)),
        prog("Bbmaj7:16 Dm:32", bar(52.0)),
    ]
    .concat();
    let end = bar(55.0);
    // Inside each bar the figure rises and falls like a breath; the top of the wave is never the first note.
    let breathe = |p: Part| -> Part {
        p.iter()
            .map(|n| {
                let x = (n.t % B) / B;
                let wave = 0.80 + 0.26 * (std::f32::consts::PI * (x as f32 * 0.9 + 0.12)).sin();
                Note { v: n.v * if x == 0.0 { 1.0 } else { wave * 0.92 }, ..*n }
            })
            .collect()
    };
    let figure = |a: f64, b: f64, lo: i32, pat: &str, v: f32| breathe(pattern(&cut(&h, a, b), 4, lo, lo + 17, 33, pat, 16.0, v));
    // The melody comes a hair before the hand that follows it, as pianists do.
    let song = |p: &Part, v: f32| -> Part { phrase(p).iter().map(|n| Note { t: (n.t - 0.07).max(0.0), d: n.d + 3.0, v: n.v * v, ..*n }).collect() };
    let wish = |b: f64| mel(WISH, bar(b), 0.8, B);
    // Where the hand stops, the pedal does not.
    let held = |p: Part| -> Part { p.iter().map(|n| Note { d: n.d + 18.0, ..*n }).collect() };
    let left = join(&[
        vec![note(0.0, 34.0, "D2", 0.52), note(0.0, 34.0, "D1", 0.34), note(12.0, 22.0, "A2", 0.30), note(20.0, 14.0, "D3", 0.26), note(24.0, 10.0, "F3", 0.24),
            note(bar(2.0), 32.5, "D2", 0.48), note(bar(2.0) + 6.0, 26.5, "A2", 0.32), note(bar(2.0) + 12.0, 20.5, "D3", 0.28), note(bar(2.0) + 16.0, 16.5, "F3", 0.28), note(bar(2.0) + 20.0, 12.5, "A3", 0.26), note(bar(2.0) + 24.0, 8.5, "E3", 0.24)],
        figure(4.0, 12.0, 50, "b...1.2.3...2.1.", 0.40), figure(12.0, 20.0, 50, "b.12 3.21 2.32 1.21", 0.42),
        figure(20.0, 24.0, 57, "321 321 32 210 210 21", 0.36), figure(24.0, 28.0, 57, "432 432 43 321 321 32", 0.44),
        figure(28.0, 36.0, 50, "b124 5421 2454 2121", 0.58), figure(36.0, 44.0, 50, "b124 5642 4565 4242", 0.64),
        figure(44.0, 48.0, 50, "b...1.2.3...2.1.", 0.38), figure(48.0, 52.0, 50, "b...1...2...1...", 0.38),
        vec![note(bar(52.0), 20.0, "Bb1", 0.36), note(bar(52.0) + 4.0, 14.0, "F2", 0.26), note(bar(52.0) + 8.0, 10.0, "D3", 0.24)],
        vec![note(bar(53.0), 40.0, "D2", 0.36), note(bar(53.0) + 6.0, 34.0, "A2", 0.22)],
    ]);
    let deep = join(&[ground(&cut(&h, 20.0, 28.0), 33, 0.40), ground(&cut(&h, 28.0, 44.0), 26, 0.62), ground(&cut(&h, 28.0, 44.0), 38, 0.40)]);
    let right = join(&[
        held(song(&mel("D5:4 Bb5:12 | A5:16 | D5:4 Bb5:4 A5:8 | r:16", 0.0, 0.62, B), 0.9)),
        song(&wish(4.0), 0.82), song(&wish(12.0), 0.92), song(&up(&wish(12.0), -12), 0.5),
        song(&mel("D5:4 Bb5:4 A5:8 | F5:6 E5:2 D5:8 | C5:4 A5:4 G5:8 | r:16", bar(44.0), 0.66, B), 0.85), held(song(&mel("D5:4 Bb5:4 A5:8 | r:16 | Bb5:6 A5:2 G5:8 | G5:4 E5:4 C#5:8", bar(48.0), 0.62, B), 0.85)),
        held(song(&mel("D5:4 A5:12 | r:16 | r:16", bar(52.0), 0.5, B), 0.8)), vec![note(bar(53.0) + 12.0, 28.0, "D5", 0.26)],
    ]);
    let bright = join(&[song(&voice_at(28.0, 12, 0.9), 1.0), song(&voice_at(28.0, 0, 0.9), 0.7), song(&wish(36.0), 1.12), song(&up(&wish(36.0), -12), 0.85), song(&up(&wish(36.0), 12), 0.45)]);
    let choir = up(&wish(36.0), -24);
    let voices = join(&[voice_at(28.0, -12, 0.75), choir]);
    let horns = join(&[voice_at(20.0, -12, 0.6), voice_at(28.0, -12, 0.7), up(&mel("A5:16 | F5:8 D5:8 | A5:16 | G5:16 | Bb5:16 | A5:8 D6:8 | G5:8 Bb5:8 | A5:8 C#6:8", bar(36.0), 0.85, B), -12)]);
    let violins = join(&[above_at(28.0, 0, 0.6), mel("A5:16 | D6:16 | C6:16 | G5:8 C6:8 | D6:16 | F6:16 | D6:16 | D6:8 C#6:8", bar(36.0), 0.85, B)]);
    let hums = lines(&cut(&h, 12.0, 52.0), 4, 50, 69, 0.6);
    let drum = join(&[grid(bar(24.0), bar(4.0), "x...............", 33.0, 0.5), grid(bar(28.0), bar(8.0), "X.....x.x.......", 33.0, 0.75), grid(bar(36.0), bar(8.0), "X..x..x.X..x..x.", 33.0, 0.85)]);
    let timp = hits(&[(27.0, "A2", 0.35), (27.5, "A2", 0.5), (27.75, "A2", 0.65), (28.0, "D2", 0.8), (35.0, "A2", 0.6), (35.5, "A2", 0.8), (35.75, "A2", 0.9), (36.0, "D2", 1.0), (40.0, "G2", 0.8), (43.0, "A2", 0.8), (44.0, "D2", 0.5)], 12.0);
    // Every four bars lean forward and wait. The wait before the last wave is the longest.
    let mut tempo = vec![(0.0, 54.0), (bar(3.0), 50.0), (bar(4.0), 60.0)];
    for (b, fast, wait) in [(8.0, 66.0, 60.0), (12.0, 66.0, 56.0), (16.0, 70.0, 66.0), (20.0, 70.0, 62.0), (24.0, 70.0, 68.0), (28.0, 74.0, 64.0), (32.0, 75.0, 73.0), (36.0, 75.0, 60.0), (40.0, 78.0, 76.0), (44.0, 77.0, 58.0), (48.0, 62.0, 54.0), (52.0, 56.0, 44.0)] {
        tempo.push((bar(b) - 26.0, fast));
        tempo.push((bar(b) - 3.0, wait));
        tempo.push((bar(b) + 4.0, fast));
    }
    tempo.push((bar(53.0), 44.0));
    Song {
        tempo, swing: STRAIGHT, len: end, loops: false, hall: (3.2, 4200.0, 1.1), lufs: -18.0,
        stems: vec![
            Stem::new("close", -20.0, 0.10, 0.34, vec![right]),
            Stem::new("close", -22.0, -0.10, 0.30, vec![left]).eq(40.0, 0.0),
            Stem::new("close", -24.5, 0.0, 0.30, vec![deep]),
            Stem::new("piano", -19.0, 0.05, 0.38, vec![bright]).eq(70.0, 0.0),
            Stem::new("hum", -25.0, 0.0, 0.7, hums).eq(110.0, 3000.0)
                .swell(&[(bar(12.0), 0.05), (bar(16.0), 0.5), (bar(20.0), 0.6), (bar(27.0), 0.9), (bar(36.0), 1.0), (bar(43.0), 1.0), (bar(45.0), 0.4), (bar(52.0), 0.02)]),
            Stem::new("horns", -23.0, 0.2, 0.6, vec![horns]).eq(80.0, 3000.0).swell(&[(bar(20.0), 0.55), (bar(28.0), 0.75), (bar(36.0), 1.0)]),
            Stem::new("choir", -21.0, 0.0, 0.65, chorus(&voices)).eq(100.0, 4500.0).swell(&[(bar(28.0), 0.5), (bar(35.0), 0.8), (bar(36.0), 1.0)]),
            Stem::new("violins", -25.5, -0.25, 0.6, vec![violins]).eq(250.0, 6000.0).swell(&[(bar(28.0), 0.5), (bar(36.0), 1.0), (bar(43.0), 1.0), (bar(44.0), 0.6)]),
            Stem::new("basses", -25.0, 0.0, 0.3, vec![ground(&cut(&h, 28.0, 44.0), 28, 0.8)]).swell(&[(bar(28.0), 0.6), (bar(36.0), 1.0)]),
            Stem::new("heart", -28.0, 0.0, 0.25, vec![heart(12.0, 28.0, 0.7), heart(44.0, 53.0, 0.5)]),
            Stem::new("surdo", -25.0, 0.0, 0.3, vec![drum]),
            Stem::new("timpani", -25.0, 0.1, 0.45, vec![timp]),
            Stem::new("swell", -31.0, 0.0, 0.4, vec![vec![grow(26.0, 2.0, 0.6), grow(34.0, 2.0, 1.0)]]).eq(300.0, 7000.0),
        ],
    }
}

/// The same, with nobody else in the room.
fn piano_alone() -> Song {
    let mut s = piano_theme();
    s.stems.retain(|x| matches!(x.inst, "close" | "piano"));
    s.lufs = -20.0;
    s
}

/// The map. Night over the planet; every link of the chain takes two bars, and the days pass.
fn world() -> Song {
    let slow = |s: f64| -> Vec<Chord> {
        prog("Dm9:32 Dm/C:32 G/B:32 Bbmaj7:32 Dm/A:32 Gm9:32 Ebmaj7:32 A7sus4:16 A7:16", s)
    };
    let h = [slow(0.0), slow(bar(16.0))].concat();
    let len = bar(32.0);
    let hum = lines(&h, 4, 50, 69, 0.6);
    let air = lines(&h, 2, 72, 84, 0.45);
    let piano = join(&[
        mel("r:8 D4:8 Bb4:16 | A4:32 | r:8 D4:8 B4:16 | A4:32 | r:8 A4:8 F5:16 | D5:32 | r:8 G4:8 D5:16 | r:32", 0.0, 0.42, 32.0),
        mel("r:32 | r:16 F5:8 E5:8 | r:32 | r:16 C5:8 A4:8 | r:32 | r:16 Bb4:8 A4:8 | r:32 | r:32", bar(16.0), 0.34, 32.0),
        ground(&h, 26, 0.36),
    ]);
    let horn = up(&mel("r:32 | F4:24 E4:8 | r:32 | D4:16 C4:16 | r:32 | Bb4:24 A4:8 | r:32 | r:32", 0.0, 0.5, 32.0), -12);
    // The voice, twice as slow, as if from orbit.
    let lead = up(&mel("D4:8 Bb4:16 A4:8 | F4:24 E4:8 | D4:8 B4:16 A4:8 | D5:12 C5:4 A4:16 | D4:8 D5:16 C5:8 | Bb4:24 A4:8 | G4:12 Bb4:12 A4:8 | G4:16 E4:16", bar(16.0), 0.7, 32.0), -12);
    Song {
        tempo: vec![(0.0, 66.0)], swing: STRAIGHT, len, loops: true, hall: (4.6, 3200.0, 1.35), lufs: -20.0,
        stems: vec![
            Stem::new("hum", -24.0, 0.0, 0.8, hum).eq(110.0, 3500.0).swell(&[(0.0, 0.7), (bar(8.0), 0.9), (bar(16.0), 0.7), (bar(26.0), 1.0), (len, 0.7)]),
            Stem::new("violins", -33.0, 0.0, 0.9, air).eq(300.0, 5000.0),
            Stem::new("drone", -27.0, 0.0, 0.4, vec![ground(&h, 33, 0.7)]),
            Stem::new("felt", -23.0, 0.05, 0.65, vec![piano]),
            Stem::new("horns", -27.0, 0.3, 0.8, vec![horn]).eq(80.0, 2500.0),
            Stem::new("piano", -23.0, 0.0, 0.6, vec![grand(&lead)]),
            Stem::new("violins", -24.0, -0.2, 0.6, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0),
            Stem::new("bass", -24.5, 0.0, 0.1, vec![throb(&h, 28, "x.......x.......", 5.0, 0.5)]),
            Stem::new("heart", -28.0, 0.0, 0.3, vec![heart(0.0, 32.0, 0.6)]),
            Stem::new("tick", -42.0, 0.3, 0.5, vec![clock(0.0, 32.0, "x.......o.......", 0.5)]),
        ],
    }
}

/// A councillor in a small city: a guitar, a piano, a cello. Small means, long wish.
fn first_term() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 0)], bar(2.0));
    let guitar = join(&[
        vec![note(0.0, 16.0, "D2", 0.6), note(4.0, 12.0, "A2", 0.42), note(8.0, 10.0, "F3", 0.42), note(16.0, 16.0, "D2", 0.5), note(20.0, 12.0, "A2", 0.4), note(24.0, 10.0, "E3", 0.4)],
        pattern(&cut(&h, 2.0, 26.0), 3, 50, 65, 40, "b...0...1.2.1...", 11.0, 0.52),
        pattern(&cut(&h, 26.0, 34.0), 3, 50, 65, 40, "b.......1...2...", 13.0, 0.44),
    ]);
    let piano = join(&[voice_at(2.0, 12, 0.42), ground(&cut(&h, 18.0, 34.0), 26, 0.34), mel("r:16 | r:8 E5:8 | r:16 | r:8 A5:8 | r:16 | r:8 A5:8 | r:16 | r:16", bar(10.0), 0.3, B),
        mel("D5:4 Bb5:8 A5:4 | F5:12 E5:4 | D5:4 B5:8 A5:4 | r:16 | r:16 | r:16 | r:16 | r:16", bar(26.0), 0.36, B), vec![note(bar(34.0), 30.0, "D2", 0.4), note(bar(34.0) + 1.0, 30.0, "A2", 0.3)]]);
    let lead = join(&[voice_at(10.0, -12, 0.8), state_at(18.0, -12, 0.75),
        mel("r:16 | r:16 | r:16 | D4:6 C4:2 A3:8 | D3:4 D4:8 C4:4 | Bb3:12 A3:4 | G3:6 Bb3:6 A3:4 | G3:4 E3:4 C#3:8", bar(26.0), 0.7, B), vec![note(bar(34.0), 26.0, "D3", 0.55)]]);
    let pads = lines(&cut(&h, 10.0, 34.0), 4, 55, 75, 0.55);
    let end = bar(34.0);
    Song {
        tempo: vec![(0.0, 60.0), (bar(2.0), 64.0), (bar(9.0), 62.0), (bar(10.0), 66.0), (bar(24.0), 68.0), (bar(26.0), 60.0), (bar(33.0), 54.0), (end, 48.0)],
        swing: STRAIGHT, len: bar(36.0), loops: false, hall: (2.4, 3800.0, 0.95), lufs: -19.0,
        stems: vec![
            Stem::new("nylon", -23.0, -0.25, 0.3, vec![guitar]).eq(60.0, 5000.0),
            Stem::new("felt", -21.5, 0.15, 0.4, vec![piano]),
            Stem::new("piano", -21.5, 0.0, 0.42, vec![grand(&lead)]).swell(&[(bar(10.0), 0.7), (bar(18.0), 0.9), (bar(24.0), 1.0), (bar(29.0), 0.8), (end, 0.7), (bar(35.6), 0.05)]),
            Stem::new("violins", -23.0, -0.2, 0.42, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0).swell(&[(bar(10.0), 0.7), (bar(18.0), 0.9), (bar(24.0), 1.0), (bar(29.0), 0.8), (end, 0.7), (bar(35.6), 0.05)]),
            Stem::new("violins", -28.0, 0.1, 0.6, pads).eq(180.0, 3000.0).swell(&[(bar(10.0), 0.1), (bar(14.0), 0.5), (bar(18.0), 0.8), (bar(25.0), 1.0), (bar(27.0), 0.5), (bar(34.0), 0.1)]),
            Stem::new("basses", -27.0, 0.0, 0.3, vec![ground(&cut(&h, 18.0, 34.0), 28, 0.7)]).swell(&[(bar(18.0), 0.6), (bar(25.0), 1.0), (bar(34.0), 0.4)]),
            Stem::new("heart", -29.0, 0.0, 0.3, vec![heart(10.0, 34.0, 0.55)]),
        ],
    }
}

/// Government at work: who to trust, how many votes, how many days. Nobody raises their voice.
fn cabinet() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 0), ('c', 0)], 0.0);
    let len = bar(40.0);
    let ost = join(&[bows(&cut(&h, 0.0, 8.0), 38, 53, "0..0..0.....0...", 0.5), bows(&cut(&h, 8.0, 16.0), 38, 53, "0..0..0.0..0..1.", 0.6), bows(&cut(&h, 16.0, 32.0), 38, 53, "0.00..0.0.00..1.", 0.68), bows(&cut(&h, 32.0, 40.0), 38, 53, "0..0..0.....0...", 0.5)]);
    let piano = join(&[
        // Two notes that do not agree, and a silence to see who speaks first.
        mel("r:6 A3:10 | r:6 E4:2 F4:8 | r:6 B3:10 | r:6 C4:2 A3:8 | r:6 F4:10 | r:6 D4:2 Bb3:8 | r:6 G3:10 | r:6 E4:2 C#4:8", 0.0, 0.42, B),
        mel("r:16 | r:12 E5:2 F5:2 | r:16 | r:12 A4:2 C5:2 | r:16 | r:12 A4:2 Bb4:2 | r:16 | r:12 C#5:2 E5:2", bar(8.0), 0.36, B),
        mel("r:6 A3:10 | r:6 E4:2 F4:8 | r:6 B3:10 | r:6 C4:2 A3:8 | r:6 F4:10 | r:6 D4:2 Bb3:8 | r:6 G3:10 | r:6 E4:2 C#4:8", bar(32.0), 0.42, B),
        ground(&h, 26, 0.42),
    ]);
    let lead = join(&[up(&mel("r:16 | A4:12 G4:4 | r:16 | F4:12 E4:4 | r:16 | D4:12 C4:4 | Bb3:8 D4:8 | C#4:16", bar(8.0), 0.6, B), -12), voice_at(24.0, -12, 0.75)]);
    let horns = state_at(16.0, -12, 0.55);
    let violins = join(&[mel("r:16 | r:16 | r:16 | A5:16 | r:16 | Bb5:16 | r:16 | A5:8 G5:8", bar(16.0), 0.4, B), above_at(24.0, 0, 0.55)]);
    let pads = lines(&cut(&h, 8.0, 40.0), 4, 55, 74, 0.6);
    Song {
        tempo: vec![(0.0, 80.0)], swing: STRAIGHT, len, loops: true, hall: (2.0, 3400.0, 0.9), lufs: -19.5,
        stems: vec![
            Stem::new("spiccato", -23.0, -0.15, 0.25, vec![ost]).eq(60.0, 3800.0),
            Stem::new("felt", -22.5, 0.12, 0.4, vec![piano]),
            Stem::new("piano", -22.5, 0.0, 0.4, vec![grand(&lead)]),
            Stem::new("violins", -24.0, -0.2, 0.4, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0),
            Stem::new("horns", -24.5, 0.25, 0.5, vec![horns]).eq(80.0, 2500.0),
            Stem::new("violins", -28.0, -0.3, 0.6, vec![violins]).eq(250.0, 5000.0),
            Stem::new("violins", -28.5, 0.15, 0.55, pads).eq(180.0, 2800.0).swell(&[(bar(8.0), 0.15), (bar(12.0), 0.6), (bar(24.0), 1.0), (bar(32.0), 0.8), (bar(39.5), 0.05)]),
            Stem::new("bass", -22.5, 0.0, 0.1, vec![throb(&h, 28, "x.....x.........", 3.0, 0.6)]),
            Stem::new("tick", -37.0, 0.35, 0.3, vec![clock(0.0, 40.0, "x...o...x...o...", 0.6)]),
            Stem::new("heart", -28.0, 0.0, 0.2, vec![heart(8.0, 40.0, 0.6)]),
        ],
    }
}

/// Sixty-two days to the vote: conviction, not a party. The country's rhythm, on low drums.
fn campaign() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 0), ('c', 0), ('s', 0)], 0.0);
    let len = bar(48.0);
    let ost = join(&[bows(&cut(&h, 0.0, 8.0), 38, 55, LOW, 0.6), bows(&cut(&h, 8.0, 24.0), 38, 55, DRIVE, 0.75), bows(&cut(&h, 24.0, 32.0), 38, 55, LOW, 0.5), bows(&cut(&h, 32.0, 48.0), 38, 55, DRIVE, 0.9)]);
    let high = join(&[bows(&cut(&h, 16.0, 24.0), 57, 72, "..1..2..1..2..1.", 0.5), bows(&cut(&h, 32.0, 48.0), 57, 72, "0.1.2.1.0.1.2.1.", 0.6)]);
    let horns = join(&[voice_at(8.0, -12, 0.72), voice_at(32.0, -12, 0.92), state_at(40.0, 0, 0.95)]);
    let violins = join(&[state_at(16.0, 0, 0.75), above_at(32.0, 0, 0.85), state_at(40.0, 12, 0.95)]);
    let lead = join(&[state_at(16.0, -12, 0.7), voice_at(24.0, -12, 0.8), voice_at(32.0, 0, 0.85)]);
    let brass = lines(&cut(&h, 40.0, 48.0), 3, 43, 60, 0.8);
    let pads = lines(&h, 4, 55, 74, 0.65);
    let choir = lines(&cut(&h, 40.0, 48.0), 4, 53, 72, 0.75);
    let surdo = join(&[grid(0.0, bar(8.0), "x.....x.X.....x.", 33.0, 0.7), grid(bar(8.0), bar(16.0), "x..x..x.X..x..x.", 33.0, 0.8), grid(bar(24.0), bar(8.0), "x...............", 33.0, 0.6), grid(bar(32.0), bar(16.0), "X..x..x.X..x..x.", 33.0, 0.95)]);
    let taiko = join(&[grid(bar(16.0), bar(8.0), "X.....x...x.....", 38.0, 0.65), grid(bar(30.0), bar(2.0), "x...x...x.x.xxxx", 38.0, 0.6), grid(bar(32.0), bar(16.0), "X..x..x...x.x...", 38.0, 0.9)]);
    let snare = grid(bar(32.0), bar(16.0), "o..o..o.o..o.oo.", 60.0, 0.5);
    let timp = hits(&[(15.5, "A2", 0.6), (15.75, "A2", 0.7), (16.0, "Bb2", 0.8), (23.0, "A2", 0.7), (31.5, "A2", 0.7), (31.75, "A2", 0.9), (32.0, "D2", 1.0), (36.0, "A2", 0.8), (39.0, "A2", 0.9), (40.0, "Bb2", 1.0), (42.0, "G2", 0.8), (44.0, "G2", 0.9), (47.0, "A2", 0.9), (47.5, "A2", 1.0)], 10.0);
    Song {
        tempo: vec![(0.0, 96.0)], swing: STRAIGHT, len, loops: true, hall: (2.2, 4000.0, 1.0), lufs: -17.0,
        stems: vec![
            Stem::new("spiccato", -21.5, -0.15, 0.25, vec![ost]).eq(60.0, 5000.0),
            Stem::new("spiccato", -28.0, 0.35, 0.35, vec![high]).eq(180.0, 5500.0),
            Stem::new("horns", -20.5, 0.25, 0.5, vec![horns]).eq(80.0, 0.0),
            Stem::new("violins", -22.0, -0.3, 0.45, vec![violins]).eq(180.0, 7000.0),
            Stem::new("piano", -22.5, 0.0, 0.4, vec![grand(&lead)]),
            Stem::new("violins", -22.5, -0.2, 0.38, vec![lift(&lead, 32.0, 40.0)]).eq(200.0, 6000.0),
            Stem::new("trombones", -24.0, 0.2, 0.4, brass).eq(60.0, 0.0),
            Stem::new("choir", -26.0, 0.0, 0.65, choir).eq(180.0, 5000.0),
            Stem::new("violins", -27.5, 0.1, 0.5, pads).eq(180.0, 3500.0).swell(&[(0.0, 0.4), (bar(8.0), 0.6), (bar(23.0), 0.9), (bar(25.0), 0.5), (bar(32.0), 1.0), (bar(47.0), 1.0), (len, 0.5)]),
            Stem::new("basses", -24.0, 0.0, 0.25, vec![ground(&h, 28, 0.8)]).swell(&[(0.0, 0.6), (bar(16.0), 0.9), (bar(25.0), 0.5), (bar(32.0), 1.0), (len, 0.8)]),
            Stem::new("surdo", -22.0, 0.0, 0.2, vec![surdo]),
            Stem::new("taiko", -24.0, 0.0, 0.3, vec![taiko]),
            Stem::new("snare", -34.0, -0.1, 0.35, vec![snare]).eq(150.0, 4500.0),
            Stem::new("timpani", -25.0, 0.1, 0.4, vec![timp]),
            Stem::new("swell", -32.0, 0.0, 0.4, vec![vec![grow(15.0, 1.0, 0.6), grow(30.0, 2.0, 1.0), grow(39.0, 1.0, 0.8)]]).eq(300.0, 7000.0),
        ],
    }
}

/// The count. A clock, a pulse, and a chain that climbs each time it comes back. It never says who won.
fn election() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 2), ('s', 2)], 0.0);
    let h = [h, prog("Dm/A:16 Gm/A:16 Dm/A:16 A7b9:16 Dm/A:16 Gm/A:16 A7sus4:16 A7b9:16", bar(40.0))].concat();
    let len = bar(48.0);
    let ost = join(&[bows(&cut(&h, 0.0, 8.0), 38, 55, "0...0...0...0...", 0.45), bows(&cut(&h, 8.0, 16.0), 38, 55, "0.0.0.0.0.0.0.1.", 0.55), bows(&cut(&h, 16.0, 24.0), 38, 55, "0.00.01.0.00.01.", 0.68), bows(&cut(&h, 24.0, 40.0), 38, 55, "0001000100010012", 0.85), bows(&cut(&h, 40.0, 48.0), 38, 55, "0...0...0...0...", 0.5)]);
    let piano = join(&[
        mel("r:8 D5:2 r:6 | r:8 E5:2 r:6 | r:8 D5:2 r:6 | r:8 F5:2 r:6 | r:8 F5:2 r:6 | r:8 D5:2 r:6 | r:8 Bb4:2 r:6 | r:8 C#5:2 r:6", 0.0, 0.4, B),
        mel("r:8 D5:2 r:2 A5:4 | r:8 E5:2 r:2 F5:4 | r:8 D5:2 r:2 B5:4 | r:8 F5:2 r:2 A5:4 | r:8 F5:2 r:2 D6:4 | r:8 D5:2 r:2 Bb5:4 | r:8 Bb4:2 r:2 G5:4 | r:8 C#5:2 r:2 E5:4", bar(8.0), 0.42, B),
        mel("r:8 D5:2 r:6 | r:16 | r:8 D5:2 r:6 | r:16 | r:8 D5:2 r:6 | r:16 | r:8 D5:2 r:6 | r:16", bar(40.0), 0.4, B),
        ground(&h, 26, 0.5),
    ]);
    let lead = join(&[voice_at(8.0, -12, 0.65), state_at(16.0, -12, 0.7), voice_at(24.0, 2, 0.85), mel("D3:4 Bb3:8 A3:4 | r:16 | r:16 | r:16 | D3:4 Bb3:8 A3:4 | r:16 | r:16 | r:16", bar(40.0), 0.6, B)]);
    let horns = join(&[state_at(16.0, -12, 0.6), voice_at(24.0, -10, 0.85), state_at(32.0, 2, 0.95)]);
    let violins = join(&[mel("A5:16 | A5:16 | G5:16 | A5:16 | A5:16 | Bb5:16 | Bb5:16 | A5:16", bar(16.0), 0.5, B), above_at(24.0, 2, 0.85), state_at(32.0, 14, 0.95), mel("A5:16 | Bb5:16 | A5:16 | Bb5:16 | A5:16 | Bb5:16 | D6:16 | C#6:16", bar(40.0), 0.42, B)]);
    let pads = lines(&h, 4, 55, 74, 0.65);
    let brass = lines(&cut(&h, 32.0, 40.0), 3, 43, 60, 0.85);
    let taiko = join(&[grid(bar(16.0), bar(8.0), "X...............", 33.0, 0.7), grid(bar(24.0), bar(8.0), "X.......x.......", 33.0, 0.85), grid(bar(32.0), bar(8.0), "X..x..x.X..x..xx", 33.0, 0.95), hits(&[(40.0, "A1", 0.9)], 16.0)]);
    let timp = hits(&[(23.0, "A2", 0.6), (23.5, "A2", 0.75), (23.75, "A2", 0.85), (24.0, "E2", 1.0), (31.0, "B2", 0.8), (31.5, "B2", 0.9), (32.0, "C3", 1.0), (36.0, "A2", 0.9), (39.0, "B2", 0.9), (39.5, "B2", 1.0)], 10.0);
    Song {
        tempo: vec![(0.0, 104.0)], swing: STRAIGHT, len, loops: true, hall: (2.4, 3800.0, 1.0), lufs: -17.5,
        stems: vec![
            Stem::new("tick", -34.0, 0.3, 0.35, vec![clock(0.0, 48.0, "X...x...x...x...", 0.7)]),
            Stem::new("bass", -22.0, 0.0, 0.1, vec![throb(&cut(&h, 0.0, 16.0), 28, "x...x...x...x...", 2.0, 0.5), throb(&cut(&h, 16.0, 40.0), 28, "x.x.x.x.x.x.x.x.", 1.5, 0.62), throb(&cut(&h, 40.0, 48.0), 28, "x...x...x...x...", 2.0, 0.5)]),
            Stem::new("spiccato", -22.0, -0.15, 0.28, vec![ost]).eq(60.0, 5000.0).swell(&[(0.0, 0.6), (bar(16.0), 0.75), (bar(32.0), 1.0), (bar(40.0), 0.7), (len, 0.6)]),
            Stem::new("felt", -23.5, 0.15, 0.45, vec![piano]),
            Stem::new("piano", -22.0, 0.0, 0.42, vec![grand(&lead)]),
            Stem::new("violins", -23.0, -0.2, 0.42, vec![lift(&lead, 24.0, 32.0)]).eq(200.0, 6000.0),
            Stem::new("horns", -21.0, 0.25, 0.5, vec![horns]).eq(80.0, 0.0),
            Stem::new("violins", -23.0, -0.3, 0.5, vec![violins]).eq(220.0, 6500.0),
            Stem::new("violins", -27.0, 0.1, 0.5, pads).eq(180.0, 3500.0).swell(&[(0.0, 0.3), (bar(16.0), 0.6), (bar(32.0), 1.0), (bar(40.0), 0.9), (bar(42.0), 0.5), (len, 0.3)]),
            Stem::new("trombones", -23.5, 0.2, 0.42, brass).eq(60.0, 0.0),
            Stem::new("basses", -24.0, 0.0, 0.25, vec![ground(&h, 28, 0.8)]).swell(&[(0.0, 0.4), (bar(16.0), 0.7), (bar(32.0), 1.0), (bar(42.0), 0.6), (len, 0.4)]),
            Stem::new("taiko", -24.0, 0.0, 0.35, vec![taiko]),
            Stem::new("timpani", -25.0, 0.1, 0.4, vec![timp]),
            Stem::new("swell", -31.0, 0.0, 0.4, vec![vec![grow(22.0, 2.0, 0.7), grow(31.0, 1.0, 0.9), grow(38.0, 2.0, 1.0)]]).eq(300.0, 7000.0),
        ],
    }
}

/// The cabinet is gathered and the port is closed. The chain breaks: its links are now a tritone apart.
fn crisis() -> Song {
    let still = "Cm:32 Db/C:32 Cm:32 Bdim7/C:32";
    let war = "Fm:16 Db:16 Abm:16 G7b9:16 Cm/Eb:16 Dbmaj7:16 Dm7b5:16 G7b9:16";
    let h = [prog(still, 0.0), prog(still, bar(8.0)), prog(war, bar(16.0)), prog(war, bar(24.0)), prog(still, bar(32.0))].concat();
    let len = bar(40.0);
    let cry = "C4:4 Ab4!:8 G4:4 | F4:12 Eb4:4 | Eb4:4 B4!:8 Bb4:4 | Ab4:8 F4:8 | C4:4 C5!:8 Bb4:4 | Ab4:12 F4:4 | D4:4 Ab4:8 F4:4 | D4:8 B3:8";
    let drone = vec![note(0.0, bar(16.0), "C2", 0.8), note(bar(16.0), bar(16.0), "F1", 0.8), note(bar(32.0), bar(8.0), "C2", 0.8)];
    let lead = join(&[up(&mel("r:32 | C4:8 Ab4:16 G4:8 | r:32 | C4:8 Ab4:16 F#4:8", 0.0, 0.6, 32.0), -12), up(&mel("C4:8 Ab4:16 G4:8 | F4:24 E4:8 | Eb4:8 C5:16 B4:8 | Ab4:16 F4:16", bar(8.0), 0.75, 32.0), -12), mel(cry, bar(16.0), 0.8, B), up(&mel("r:32 | r:32 | C4:8 Ab4:16 G4:8 | r:32", bar(32.0), 0.55, 32.0), -12)]);
    let horns = mel(cry, bar(24.0), 0.95, B);
    let violins = join(&[mel("r:32 | Db6:32 | C6:32 | B5:32", 0.0, 0.35, 32.0), mel("C6:32 | Db6:32 | Eb6:32 | D6:32", bar(8.0), 0.45, 32.0), mel("Ab5:16 | Ab5:16 | B5:16 | Ab5:16 | G5:16 | F5:16 | Ab5:16 | F5:8 D5:8", bar(16.0), 0.7, B), up(&mel(cry, bar(24.0), 0.95, B), 12), mel("C6:32 | Db6:32 | C6:32 | B5:32", bar(32.0), 0.35, 32.0)]);
    let step = "F2:12 r:4 | Db2:12 r:4 | Ab2:12 r:4 | G2:12 r:4 | Eb2:12 r:4 | Db2:12 r:4 | D2:12 r:4 | G2:8 B2:8";
    let step2 = "C3:12 r:4 | F3:12 r:4 | Eb3:12 r:4 | F3:12 r:4 | G3:12 r:4 | F3:12 r:4 | Ab3:12 r:4 | F3:16";
    let bones = vec![join(&[mel(step, bar(16.0), 0.7, B), mel(step, bar(24.0), 0.95, B)]), join(&[mel(step2, bar(16.0), 0.65, B), mel(step2, bar(24.0), 0.9, B)])];
    let ost = join(&[bows(&cut(&h, 8.0, 16.0), 36, 51, "0..0..0.........", 0.55), bows(&cut(&h, 16.0, 24.0), 36, 51, "0.00.00.0.00.01.", 0.75), bows(&cut(&h, 24.0, 32.0), 36, 51, "0001000100010012", 0.92), bows(&cut(&h, 32.0, 40.0), 36, 51, "0..0..0.........", 0.5)]);
    let piano = join(&[hits(&[(0.0, "C1", 0.75), (4.0, "C1", 0.65), (8.0, "C1", 0.8), (12.0, "C1", 0.75), (16.0, "F1", 0.9), (24.0, "F1", 1.0), (32.0, "C1", 0.9), (36.0, "C1", 0.7)], 40.0),
        mel("r:16 Eb5:4 D5:12 | r:32 | r:16 Eb5:4 D5:12 | r:32", 0.0, 0.32, 32.0), mel("r:16 Eb5:4 D5:12 | r:32 | r:32 | r:16 F5:4 D5:12", bar(32.0), 0.32, 32.0)]);
    let taiko = join(&[hits(&[(0.0, "A1", 0.6), (4.0, "A1", 0.6)], 8.0), grid(bar(8.0), bar(8.0), "X..x............ ................", 33.0, 0.7), grid(bar(16.0), bar(8.0), "X..x..x...x.....", 33.0, 0.85), grid(bar(24.0), bar(8.0), "X..x..x.X..x.xxx", 33.0, 1.0), grid(bar(32.0), bar(8.0), "X............... ................", 33.0, 0.7)]);
    Song {
        tempo: vec![(0.0, 76.0)], swing: STRAIGHT, len, loops: true, hall: (3.6, 3200.0, 1.3), lufs: -18.0,
        stems: vec![
            Stem::new("tick", -35.0, 0.3, 0.4, vec![clock(0.0, 40.0, "x...x...x...x...", 0.6)]),
            Stem::new("drone", -24.0, 0.0, 0.35, vec![drone]),
            Stem::new("piano", -21.5, 0.0, 0.48, vec![grand(&lead)]),
            Stem::new("violins", -22.5, -0.2, 0.48, vec![lift(&lead, 16.0, 24.0)]).eq(200.0, 6000.0),
            Stem::new("spiccato", -22.0, 0.15, 0.3, vec![ost]).eq(50.0, 5000.0),
            Stem::new("trombones", -21.5, 0.2, 0.42, bones).eq(40.0, 0.0),
            Stem::new("horns", -20.5, -0.2, 0.5, vec![horns]).eq(80.0, 0.0),
            Stem::new("violins", -25.0, -0.25, 0.6, vec![violins]).eq(220.0, 6500.0).swell(&[(0.0, 0.5), (bar(8.0), 0.6), (bar(16.0), 0.8), (bar(24.0), 1.0), (bar(31.9), 1.0), (bar(33.0), 0.5), (len, 0.5)]),
            Stem::new("violins", -27.5, 0.1, 0.6, lines(&h, 4, 55, 74, 0.65)).eq(180.0, 3000.0).swell(&[(0.0, 0.4), (bar(8.0), 0.5), (bar(16.0), 0.8), (bar(24.0), 1.0), (bar(31.0), 1.0), (bar(33.0), 0.5), (len, 0.4)]),
            Stem::new("felt", -23.0, 0.0, 0.7, vec![piano]),
            Stem::new("taiko", -22.0, 0.0, 0.4, vec![taiko]),
            Stem::new("swell", -30.0, 0.0, 0.4, vec![vec![grow(6.0, 2.0, 0.5), grow(14.0, 2.0, 0.8), grow(23.0, 1.0, 0.9)]]).eq(300.0, 7000.0),
        ],
    }
}

/// What we know about them, and how sure we are. A room with one lamp.
fn dossier() -> Song {
    let h = turns(&[('c', -3), ('c', -3), ('s', -3), ('c', -3)], 0.0);
    let len = bar(32.0);
    let piano = join(&[
        // The voice again, but it stops before the end, like a witness.
        up(&mel("D4:4 Bb4:12 | r:16 | D4:4 B4:12 | r:16 | D4:4 D5:12 | r:16 | G4:6 Bb4:10 | r:16", 0.0, 0.46, B), -3),
        up(&mel("r:16 | r:8 F5:2 E5:6 | r:16 | r:8 C5:2 A4:6 | r:16 | r:8 Bb4:2 A4:6 | r:16 | r:8 E4:2 C#4:6", bar(8.0), 0.36, B), -3),
        up(&mel("D4:4 Bb4:12 | r:16 | D4:4 B4:12 | r:16 | D4:4 D5:12 | r:16 | G4:6 Bb4:10 | r:16", bar(24.0), 0.44, B), -3),
        ground(&h, 23, 0.4),
    ]);
    let keys = pattern(&h, 4, 45, 62, 35, "X............... ......x.........", 14.0, 0.4);
    let lead = join(&[voice_at(8.0, -15, 0.7), up(&mel("r:16 | F4:12 E4:4 | r:16 | D4:6 C4:2 A3:8 | r:16 | Bb3:12 A3:4 | r:16 | G3:4 E3:4 C#3:8", bar(24.0), 0.6, B), -3)]);
    let horn = state_at(16.0, -15, 0.5);
    let violins = join(&[up(&mel("r:16 | r:16 | r:16 | A5:16 | r:16 | D6:16 | C6:16 | A5:16", bar(16.0), 0.4, B), -3), above_at(24.0, -3, 0.4)]);
    let bass = join(&[throb(&h, 28, "x.........x..x..", 5.0, 0.6)]);
    Song {
        tempo: vec![(0.0, 60.0)], swing: STRAIGHT, len, loops: true, hall: (2.8, 2800.0, 1.0), lufs: -20.0,
        stems: vec![
            Stem::new("felt", -21.5, 0.1, 0.5, vec![piano]),
            Stem::new("rhodes", -26.0, -0.05, 0.35, vec![keys]).eq(70.0, 1800.0),
            Stem::new("piano", -21.5, 0.0, 0.42, vec![grand(&lead)]),
            Stem::new("violins", -23.5, -0.2, 0.42, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0),
            Stem::new("horns", -25.0, 0.25, 0.65, vec![horn]).eq(70.0, 2000.0),
            Stem::new("violins", -31.0, -0.25, 0.8, vec![violins]).eq(250.0, 4500.0),
            Stem::new("violins", -29.5, 0.1, 0.6, lines(&cut(&h, 8.0, 32.0), 4, 55, 74, 0.6)).eq(180.0, 2400.0).swell(&[(bar(8.0), 0.1), (bar(12.0), 0.6), (bar(23.0), 1.0), (bar(26.0), 0.7), (bar(31.6), 0.05)]),
            Stem::new("bass", -23.0, 0.0, 0.12, vec![bass]),
            Stem::new("tick", -40.0, 0.35, 0.4, vec![clock(0.0, 32.0, "x...o...x...o...", 0.5)]),
            Stem::new("heart", -28.0, 0.0, 0.25, vec![heart(8.0, 32.0, 0.6)]),
        ],
    }
}

/// The oath. Grave, not glad: the State sings, and the last word is of the one who now carries it.
fn inauguration() -> Song {
    let h = [chords("D5:32 D5:32", 0.0, 0), turns(&[('s', 0), ('c', 0), ('s', 0)], bar(4.0))].concat();
    let end = bar(28.0);
    let horns = join(&[state_at(4.0, -12, 0.7), voice_at(12.0, 0, 0.75), state_at(20.0, 0, 0.95)]);
    let bones = lines(&cut(&h, 4.0, 28.0), 3, 43, 60, 0.7);
    let violins = join(&[above_at(12.0, 0, 0.45), state_at(20.0, 12, 0.95)]);
    let lead = state_at(20.0, -12, 0.85);
    let word = mel("D3:4 Bb3:8 A3:4 | F3:12 E3:4 | D3:16 | r:16", end, 0.62, B);
    let choir = lines(&cut(&h, 12.0, 28.0), 4, 53, 72, 0.75);
    let snare = join(&[grid(0.0, bar(12.0), "x..o..o.x..ooooo", 60.0, 0.5), grid(bar(20.0), bar(8.0), "x..o..o.x..ooooo", 60.0, 0.65)]);
    let timp = hits(&[(0.0, "D2", 0.7), (2.0, "D2", 0.7), (3.5, "A2", 0.6), (4.0, "Bb2", 0.8), (6.0, "G2", 0.6), (8.0, "G2", 0.7), (11.0, "A2", 0.7), (12.0, "D2", 0.7), (16.0, "A2", 0.6), (19.0, "A2", 0.7), (19.5, "A2", 0.85), (19.75, "A2", 0.95), (20.0, "Bb2", 1.0),
        (22.0, "G2", 0.8), (23.0, "F#2", 0.85), (24.0, "G2", 0.9), (27.0, "A2", 0.95), (27.5, "A2", 1.0), (28.0, "D2", 0.9), (30.0, "D2", 0.5)], 12.0);
    let bells = hits(&[(0.0, "D3", 0.7), (2.0, "D3", 0.6), (12.0, "D3", 0.5), (20.0, "Bb2", 0.8), (28.0, "D3", 0.8), (30.0, "D3", 0.5)], 32.0);
    let last = vec![note(end, 60.0, "D2", 0.8)];
    let fifth = vec![vec![note(0.0, bar(4.0), "D2", 0.7)], vec![note(0.0, bar(4.0), "A2", 0.6)]];
    Song {
        tempo: vec![(0.0, 58.0), (bar(19.0), 60.0), (bar(20.0), 62.0), (bar(26.0), 62.0), (end, 52.0), (bar(31.0), 46.0)],
        swing: STRAIGHT, len: bar(32.0), loops: false, hall: (4.0, 3800.0, 1.35), lufs: -17.0,
        stems: vec![
            Stem::new("horns", -20.5, -0.2, 0.55, vec![horns]).eq(80.0, 0.0),
            Stem::new("trombones", -22.5, 0.2, 0.5, bones).eq(50.0, 0.0).swell(&[(bar(4.0), 0.65), (bar(12.0), 0.45), (bar(19.0), 0.6), (bar(20.0), 1.0)]),
            Stem::new("trombones", -26.0, 0.0, 0.5, fifth),
            Stem::new("violins", -21.0, -0.3, 0.5, vec![violins]).eq(200.0, 7000.0),
            Stem::new("piano", -21.0, 0.0, 0.55, vec![grand(&lead), grand(&word)]),
            Stem::new("violins", -22.0, -0.2, 0.45, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0),
            Stem::new("choir", -24.0, 0.0, 0.7, choir).eq(150.0, 5000.0).swell(&[(bar(12.0), 0.4), (bar(19.0), 0.7), (bar(20.0), 1.0)]),
            Stem::new("basses", -23.0, 0.0, 0.3, vec![join(&[ground(&cut(&h, 4.0, 28.0), 28, 0.8), last])]).swell(&[(bar(4.0), 0.6), (bar(12.0), 0.6), (bar(20.0), 1.0), (bar(28.0), 0.8), (bar(31.6), 0.05)]),
            Stem::new("snare", -32.0, 0.1, 0.6, vec![snare]).eq(120.0, 3500.0),
            Stem::new("timpani", -23.0, 0.0, 0.45, vec![timp]),
            Stem::new("bell", -29.0, -0.1, 0.8, vec![bells]),
            Stem::new("swell", -31.0, 0.0, 0.4, vec![vec![grow(18.0, 2.0, 0.9)]]).eq(300.0, 6000.0),
        ],
    }
}

/// "The Senate approved your impeachment", and, many years later, how history remembers you.
fn legacy() -> Song {
    let h = turns(&[('c', 0), ('c', 0), ('s', 0), ('c', 0)], bar(1.0));
    let end = bar(33.0);
    let piano = join(&[
        vec![note(0.0, 16.0, "D2", 0.45)],
        voice_at(1.0, 12, 0.5),
        pattern(&cut(&h, 1.0, 9.0), 2, 50, 62, 26, "b.......0...1...", 13.0, 0.36),
        pattern(&cut(&h, 9.0, 25.0), 3, 50, 65, 26, "b...0...1...2...", 13.0, 0.36),
        mel("r:16 | r:8 E5:8 | r:16 | r:16 | r:8 A5:8 | r:16 | r:8 F5:8 | r:16", bar(9.0), 0.32, B),
        state_at(17.0, 12, 0.4),
        // The chain comes back, and each time a link is missing.
        ground(&cut(&h, 25.0, 33.0), 26, 0.4),
        mel("D5:4 Bb5:8 A5:4 | F5:16 | D5:4 B5:8 A5:4 | r:16 | D5:4 D6:12 | r:16 | r:16 | r:16", bar(25.0), 0.4, B),
        vec![note(end, 30.0, "D2", 0.4), note(end + 8.0, 24.0, "D4", 0.3), note(end + 16.0, 20.0, "D5", 0.24)],
    ]);
    let lead = join(&[voice_at(9.0, -12, 0.8), state_at(17.0, -12, 0.8), mel("r:16 | r:16 | r:16 | D4:6 C4:2 A3:8 | r:16 | Bb3:12 A3:4 | G3:6 Bb3:6 A3:4 | G3:4 E3:4 C#3:8", bar(25.0), 0.62, B), vec![note(end, 22.0, "D3", 0.5)]]);
    let pads = lines(&cut(&h, 9.0, 33.0), 4, 55, 74, 0.55);
    // A hand that breathes: every phrase leans forward and waits at its end.
    let mut tempo = vec![(0.0, 54.0)];
    for p in 1..9 {
        let t = bar(1.0 + p as f64 * 4.0);
        tempo.push((t - 28.0, if p == 5 || p == 6 { 64.0 } else { 60.0 }));
        tempo.push((t - 3.0, 50.0));
        tempo.push((t + 3.0, 57.0));
    }
    tempo.push((bar(34.0), 46.0));
    Song {
        tempo, swing: STRAIGHT, len: bar(35.0), loops: false, hall: (3.6, 3200.0, 1.15), lufs: -20.0,
        stems: vec![
            Stem::new("felt", -20.5, 0.0, 0.42, vec![piano]),
            Stem::new("piano", -21.0, 0.0, 0.48, vec![grand(&lead)]).swell(&[(bar(9.0), 0.6), (bar(17.0), 0.9), (bar(23.0), 1.0), (bar(28.0), 0.75), (end, 0.6), (bar(34.4), 0.05)]),
            Stem::new("violins", -23.0, -0.2, 0.48, vec![lift(&lead, 0.0, 0.0)]).eq(200.0, 6000.0).swell(&[(bar(9.0), 0.6), (bar(17.0), 0.9), (bar(23.0), 1.0), (bar(28.0), 0.75), (end, 0.6), (bar(34.4), 0.05)]),
            Stem::new("violins", -27.5, 0.1, 0.65, pads).eq(180.0, 2800.0).swell(&[(bar(9.0), 0.05), (bar(13.0), 0.5), (bar(17.0), 0.7), (bar(23.0), 1.0), (bar(26.0), 0.5), (end, 0.05)]),
            Stem::new("basses", -26.0, 0.0, 0.35, vec![ground(&cut(&h, 17.0, 25.0), 28, 0.7)]).swell(&[(bar(17.0), 0.5), (bar(23.0), 1.0), (bar(25.0), 0.4)]),
            Stem::new("hum", -28.0, 0.0, 0.8, lines(&cut(&h, 17.0, 25.0), 3, 53, 69, 0.6)).eq(120.0, 3000.0).swell(&[(bar(17.0), 0.2), (bar(22.0), 1.0), (bar(25.0), 0.3)]),
        ],
    }
}
