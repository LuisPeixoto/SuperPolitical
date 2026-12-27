//! The program as a person or a script uses it, and what happens when it is killed.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::Duration;

const PROGRAM: &str = env!("CARGO_BIN_EXE_superpolitical-cli");

fn run(arguments: &[&str]) -> Output {
    Command::new(PROGRAM).args(arguments).output().unwrap()
}

fn text(output: &Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn new_game(path: &Path) -> String {
    let path = path.to_str().unwrap().to_string();
    text(&run(&["world", "new", &path, "--seed", "test", "--only", "PT,UY,AR"]));
    path
}

/// The `2031-04-01` at the start of the last line.
fn last_day(output: &str) -> String {
    output.lines().last().unwrap_or_default().chars().take(10).collect()
}

/// Months since the year zero.
fn month(day: &str) -> i32 {
    day[..4].parse::<i32>().unwrap() * 12 + day[5..7].parse::<i32>().unwrap()
}

/// NF-07: a crash loses at most one simulated month and never the game. It is killed at a different moment each time.
#[test]
fn killed_a_hundred_times_the_game_always_opens_and_loses_at_most_one_month() {
    let folder = tempfile::tempdir().unwrap();
    let game = new_game(&folder.path().join("a.world"));
    let mut saved = String::from("2026-01-01");
    for round in 0..100_u64 {
        let mut child = Command::new(PROGRAM)
            .args(["run", &game, "--years", "400", "--progress"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        // It goes on from the last save it announced, or from the next one when it was killed between saving and saying so.
        let first = lines.next().unwrap().unwrap();
        assert!(
            [1, 2].contains(&(month(&first) - month(&saved))),
            "round {round}: it had saved {saved} and went on to {first}"
        );
        saved = first;
        // Up to 20 ms more, which is a few saves.
        std::thread::sleep(Duration::from_micros(round * 7919 % 20_000));
        child.kill().unwrap();
        child.wait().unwrap();
        for line in lines.map_while(Result::ok).filter(|line| line.len() == 10) {
            saved = line;
        }
    }
    assert!(text(&run(&["verify", &game])).contains("every total closed"));

    // The one that was killed is the same as one that never was.
    let days = last_day(&text(&run(&["run", &game])));
    let whole = new_game(&folder.path().join("b.world"));
    let fingerprint = |output: &str| output.split("Fingerprint ").nth(1).unwrap().to_string();
    let calm = text(&run(&["run", &whole, "--until", &days]));
    assert_eq!(fingerprint(&calm), fingerprint(&text(&run(&["run", &game]))));
}

#[test]
fn a_place_is_shown_with_the_origin_of_each_value() {
    let shown = text(&run(&["inspect", "Brazil/Rio de Janeiro/Campos dos Goytacazes"]));
    for expected in ["code 3301009", "483,540", "official: IBGE, Censo Demográfico, 2022", "governed by", "Places (1)"]
    {
        assert!(shown.contains(expected), "{expected} is missing from:\n{shown}");
    }
    assert!(text(&run(&["world", "sources"])).contains("CC BY 4.0"));
}

#[test]
fn a_game_shows_a_past_day_and_why_things_happened() {
    let folder = tempfile::tempdir().unwrap();
    let game = new_game(&folder.path().join("a.world"));
    text(&run(&["run", &game, "--until", "2027-12-11"]));
    let shown = text(&run(&["inspect", "Argentina", "--game", &game]));
    assert!(
        shown.contains("took office in Argentina")
            && shown.contains("because of: 2027-10-24 Argentina voted for the head of the country"),
        "{shown}"
    );
    let past = text(&run(&["inspect", "Uruguay", "--game", &game, "--day", "2026-02-17"]));
    assert!(past.contains("On 2026-02-17"), "{past}");
}

#[test]
fn mistakes_are_explained() {
    let folder = tempfile::tempdir().unwrap();
    let game = new_game(&folder.path().join("a.world"));
    for (arguments, expected) in [
        (vec!["run", "nowhere.world", "--years", "1"], "There is no game in nowhere.world."),
        (vec!["world", "new", &game], "There is already a file"),
        (vec!["world", "new", "x.world", "--only", "ZZ"], "There is no country with the code ZZ."),
        (vec!["inspect", "Atlantis"], "There is no country called “Atlantis”."),
        (vec!["inspect", "Brazil", "--game", &game], "There is no country called “Brazil”."),
        (vec!["run", &game, "--years", "-1"], "error"),
        (vec!["inspect", "Uruguay", "--game", &game, "--day", "1999-01-01"], "This game has no 1999-01-01."),
    ] {
        let output = run(&arguments);
        let said = String::from_utf8_lossy(&output.stderr).to_string();
        assert!(!output.status.success() && said.contains(expected), "{arguments:?} said {said}");
    }
}
