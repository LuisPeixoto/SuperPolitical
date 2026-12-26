//! The original soundtrack of Superpolitical: composed as code, played by instruments that are code.
//!
//! `cargo run --release -- <folder> [track...]` renders the tracks, one WAV for listening and one that loops. `list` reads the
//! scores without playing them, `solos` lets each instrument be heard alone and `probe` writes one note of each instrument.

mod dsp;
mod mix;
mod score;
mod synth;
mod tracks;

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "out".into()));
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir)?;
    if only == ["probe"] {
        return probe(&dir);
    }
    let all = tracks::all();
    if only == ["list"] {
        // Reads every score, which checks its bars, and plays nothing.
        for (name, make) in all {
            println!("{name}: {:.0} s", make().seconds());
        }
        return Ok(());
    }
    // solo <track> <instruments joined by +> <first bar> <last bar> <file name>
    if let ["solo", track, inst, from, to, name] = only.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        let (_, make) = all.iter().find(|(n, _)| n.starts_with(track)).expect("a track of the list");
        let bar = |b: &str| b.parse::<f64>().expect("a bar") * 16.0;
        let song = make();
        let lufs = song.lufs;
        return dsp::write_wav(&dir.join(format!("{name}.wav")), &song.solo(inst, bar(from), bar(to), lufs).render().0);
    }
    if only == ["sketches"] {
        for (name, song) in tracks::sketches() {
            let path = dir.join(format!("{name}.wav"));
            if !path.exists() {
                dsp::write_wav(&path, &song.render().0)?;
                println!("{name}");
            }
        }
        return Ok(());
    }
    if only == ["solos"] {
        for (name, track, inst, from, to, lufs) in tracks::SOLOS {
            let path = dir.join(format!("{name}.wav"));
            if path.exists() {
                continue;
            }
            let (_, make) = all.iter().find(|(n, _)| n.starts_with(track)).expect("a track of the list");
            let song = make().solo(inst, from * 16.0, to * 16.0, *lufs);
            assert!(song.stems.iter().any(|s| s.parts.iter().any(|p| !p.is_empty())), "{inst} does not play there");
            dsp::write_wav(&path, &song.render().0)?;
            println!("{name}");
        }
        return Ok(());
    }
    if let Some(o) = only.iter().find(|o| !all.iter().any(|(n, _)| n.starts_with(o.as_str()))) {
        eprintln!("no such track: {o}");
        std::process::exit(2);
    }
    for (name, make) in all {
        if !only.is_empty() && !only.iter().any(|o| name.starts_with(o.as_str())) {
            continue;
        }
        let t = std::time::Instant::now();
        let song = make();
        let (full, looped) = song.render();
        dsp::write_wav(&dir.join(format!("{name}.wav")), &full)?;
        if let Some(l) = looped {
            dsp::write_wav(&dir.join(format!("{name}.loop.wav")), &l)?;
        }
        println!("{name}: {:.1} s of music in {:.1} s", full.len() as f32 / dsp::SR, t.elapsed().as_secs_f32());
    }
    Ok(())
}

/// One note of each instrument, dry, and the answer of the hall to a click: what the checks measure.
fn probe(dir: &std::path::Path) -> std::io::Result<()> {
    use score::{Clock, Note, STRAIGHT};
    let clock = Clock::new(&[(0.0, 60.0)], STRAIGHT, 64.0);
    let len = 4 * dsp::SR as usize;
    for (inst, n) in [
        ("cello", 50), ("violins", 74), ("violas", 60), ("basses", 36), ("spiccato", 50), ("horns", 57), ("trumpets", 69), ("muted", 71),
        ("trombones", 50), ("clarinet", 62), ("flute", 81), ("bassoon", 50), ("accordion", 74), ("choir", 65), ("hum", 62), ("drone", 36),
    ] {
        let notes = [Note { t: 1.0, d: 8.0, n: n as f32, v: 0.7 }];
        let s = synth::line(&synth::reed(inst), &notes, &clock, &|_| 1.0, len, 1);
        dsp::write_wav(&dir.join(format!("{inst}_{n}.wav")), &s)?;
    }
    for (inst, n) in [
        ("piano", 38), ("piano", 62), ("piano", 81), ("felt", 62), ("felt", 74), ("close", 45), ("close", 62), ("close", 74), ("close", 82), ("nylon", 45), ("nylon", 62), ("steel", 62), ("cavaco", 71), ("harp", 62),
        ("bass", 31), ("pizz", 55), ("marimba", 60), ("vibes", 71), ("celesta", 78), ("glock", 86), ("rhodes", 60), ("timpani", 45),
    ] {
        let mut s = synth::struck(inst, n as f32, 3.0, 0.6, &mut dsp::Rng::new(1));
        s.l.resize(len, 0.0);
        s.r.resize(len, 0.0);
        dsp::write_wav(&dir.join(format!("{inst}_{n}.wav")), &s)?;
    }
    let mut click = dsp::Stereo::new(len);
    click.l[0] = 1.0;
    click.r[0] = 1.0;
    let mut h = dsp::hall(&click, 2.6, 5200.0, 1.0);
    h.gain(1.0 / h.peak());
    dsp::write_wav(&dir.join("hall_0.wav"), &h)
}
