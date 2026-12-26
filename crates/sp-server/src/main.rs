//! A shared world without a window: `superpolitical-server --new "Terça do poder" --code floresta-azul`.

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use serde_json::{Value, json};
use sp_server::{Host, Opening, secret};
use sp_session::Session;

/// Keeps one world open for several people.
#[derive(Parser)]
#[command(version, about = "One Superpolitical world for several people, that keeps going when everyone leaves")]
struct Arguments {
    /// The folder of the games.
    #[arg(long, default_value = "superpolitical-games")]
    games: PathBuf,
    /// A game of that folder that already exists, by the name of its file.
    #[arg(long, conflicts_with = "new")]
    game: Option<String>,
    /// Makes a new world with this name.
    #[arg(long, required_unless_present = "game")]
    new: Option<String>,
    /// The word that lets people in, with at least six letters.
    #[arg(long, env = "SUPERPOLITICAL_CODE")]
    code: String,
    /// For a new world: the same seed gives the same world.
    #[arg(long, default_value = "PLENARIO")]
    seed: String,
    /// For a new world: 1945, 1964, 1989 or 2008. Without it, the world begins in 2026.
    #[arg(long)]
    base: Option<String>,
    /// For a new world: the name of a scenario in the folder `scenarios` of the games.
    #[arg(long, conflicts_with = "base")]
    scenario: Option<String>,
    /// Where it listens. The default is only this computer: put a tunnel in front of it, or say 0.0.0.0 inside of a network you trust.
    #[arg(long, default_value = "127.0.0.1:7788")]
    listen: String,
    /// How many people fit.
    #[arg(long, default_value_t = 20)]
    most: usize,
}

fn main() {
    if let Err(why) = run(Arguments::parse()) {
        eprintln!("{why}");
        std::process::exit(1);
    }
}

fn run(arguments: Arguments) -> Result<(), String> {
    std::fs::create_dir_all(&arguments.games).map_err(|why| format!("The folder of the games is not there: {why}."))?;
    let session = Arc::new(Session::new(arguments.games.clone()));
    let ask = |name: &str, question: Value| -> Result<Value, String> {
        serde_json::from_slice(&session.ask(name, question)?.into_bytes()).map_err(|why| why.to_string())
    };
    let first = |day: &str| day.parse::<sp_core::Date>().map(sp_core::Date::days).unwrap_or_default();
    let pulse = match &arguments.game {
        Some(id) => ask("open", json!({ "id": id }))?,
        None => ask(
            "create",
            json!({ "seed": arguments.seed, "start": first("2026-01-01"), "player": null, "base": arguments.base, "scenario": arguments.scenario }),
        )?,
    };
    let id = pulse["id"].as_str().unwrap_or_default().to_owned();
    let admin = secret()?;
    let name = arguments.new.unwrap_or_else(|| id.clone());
    let file = arguments.games.join(format!("{id}.room.json"));
    let opening =
        Opening { name, code: arguments.code, admin: admin.clone(), most: arguments.most, host: "host".into() };
    let host = Host::new(session.clone(), file, opening)?;
    let listener =
        TcpListener::bind(&arguments.listen).map_err(|why| format!("{} cannot be used: {why}.", arguments.listen))?;
    let address = host.serve(listener)?;
    println!("The game is {id}, and it listens on {address}.");
    println!("The secret of whoever runs this world, only until it stops: {admin}");
    // The threads of the host do everything. Each month is saved, so stopping this program loses less than one.
    loop {
        std::thread::park();
    }
}
