//! The engine without an interface: creates worlds, lives years, explains places, checks games and measures speed.

mod economy;
mod inspect;
mod seeds;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use clap::{Parser, Subcommand};
use sp_core::codec::Fingerprint;
use sp_core::{Cadence, Date, Seed};
use sp_engine::World;
use sp_geo::{Geography, Provenance, package};
use sp_save::{Game, Rules};

/// The real world the program comes with.
static PACKAGE: &[u8] = include_bytes!("../../../data/world.pack");

#[derive(Parser)]
#[command(name = "superpolitical-cli", version, about = "Superpolitical without an interface")]
struct Arguments {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Creates worlds and tells what they are made of
    #[command(subcommand)]
    World(WorldCommand),
    /// Lives some time in a game, saving on the first day of each month
    Run {
        game: PathBuf,
        #[arg(long, default_value_t = 0)]
        years: i32,
        #[arg(long, default_value_t = 0)]
        days: i32,
        /// Lives until this day, such as 2030-01-01
        #[arg(long, conflicts_with_all = ["years", "days"])]
        until: Option<Date>,
        /// Writes a line after each save
        #[arg(long)]
        progress: bool,
    },
    /// Shows a place, such as “Brazil/Rio de Janeiro/Campos dos Goytacazes”, with the origin of each value
    Inspect {
        /// A game. Without one, shows a new world
        #[arg(long)]
        game: Option<PathBuf>,
        /// The day to look at, such as 2030-01-01. The default is the last one
        #[arg(long, requires = "game")]
        day: Option<Date>,
        place: String,
    },
    /// Checks everything that must be true in a game
    Verify { game: PathBuf },
    /// Lives years in a new world and shows the numbers of some countries, year by year
    Economy {
        /// Codes of the countries, such as BR,US
        countries: String,
        #[arg(long, default_value_t = 10)]
        years: i32,
        #[command(flatten)]
        options: NewWorld,
    },
    /// Lives many worlds and refuses the ones with impossible values, open accounts or years that look like no real ones
    Seeds {
        /// How many
        #[arg(long, default_value_t = 1)]
        count: u32,
        /// The number of the first one
        #[arg(long, default_value_t = 1)]
        first: u32,
        #[arg(long, default_value_t = 30)]
        years: i32,
        #[command(flatten)]
        options: NewWorld,
    },
    /// Lives in a new world without saving and measures each day
    Bench {
        #[arg(long, default_value_t = 1)]
        years: i32,
        #[command(flatten)]
        options: NewWorld,
    },
}

#[derive(Subcommand)]
enum WorldCommand {
    /// Creates a game
    New {
        game: PathBuf,
        #[command(flatten)]
        options: NewWorld,
    },
    /// Lists the sources of the data, with their licences
    Sources,
}

#[derive(clap::Args)]
struct NewWorld {
    /// Any words, or the 16 digits of another world
    #[arg(long, default_value = "superpolitical")]
    seed: String,
    #[arg(long, default_value = "2026-01-01")]
    start: Date,
    /// Only these countries, for quick tests, such as BR,AR,UY
    #[arg(long)]
    only: Option<String>,
}

type Outcome = Result<(), String>;

fn main() -> ExitCode {
    match run(Arguments::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Outcome {
    match command {
        Command::World(WorldCommand::New { game, options }) => create(&game, &options),
        Command::World(WorldCommand::Sources) => sources(),
        Command::Run { game, years, days, until, progress } => live(&game, years, days, until, progress),
        Command::Inspect { game: None, place, .. } => {
            let options = NewWorld {
                seed: "superpolitical".into(),
                start: Date::new(2026, 1, 1).ok_or("the first day is wrong")?,
                only: None,
            };
            inspect::show(&new_world(&options)?.0, None, &place)
        }
        Command::Inspect { game: Some(path), day, place } => {
            let (game, mut world) = open(&path)?;
            if let Some(day) = day {
                world = game.at(day).map_err(|why| why.to_string())?;
            }
            inspect::show(&world, Some(&game), &place)
        }
        Command::Verify { game } => verify(&game),
        Command::Economy { countries, years, options } => {
            let (mut world, ..) = new_world(&options)?;
            economy::show(&mut world, &countries, years)
        }
        Command::Seeds { count, first, years, options } => many(count, first, years, options),
        Command::Bench { years, options } => bench(years, &options),
    }
}

fn load(only: Option<&str>) -> Result<(Arc<Geography>, Provenance, Fingerprint), String> {
    let (mut geography, provenance, fingerprint) = package::read(PACKAGE).map_err(|why| why.to_string())?;
    if let Some(only) = only {
        let codes: Vec<String> = only.split(',').map(|code| code.trim().to_uppercase()).collect();
        if let Some(unknown) = codes.iter().find(|code| geography.country_by_code(code).is_none()) {
            return Err(format!("There is no country with the code {unknown}."));
        }
        geography = geography.keep(&codes.iter().map(String::as_str).collect::<Vec<_>>());
    }
    Ok((Arc::new(geography), provenance, fingerprint))
}

fn new_world(options: &NewWorld) -> Result<(World, Arc<Geography>, Fingerprint), String> {
    if !(1950..=2100).contains(&options.start.year()) {
        return Err("A world begins between 1950 and 2100.".into());
    }
    let (geography, _, package) = load(options.only.as_deref())?;
    let seed: Seed = options.seed.parse().unwrap_or_else(|never| match never {});
    Ok((World::new(geography.clone(), package, seed, options.start, None), geography, package))
}

fn open(path: &Path) -> Result<(Game, World), String> {
    if !path.exists() {
        return Err(format!("There is no game in {}.", path.display()));
    }
    let mut problem = None;
    let opened = Game::open(path, |countries| match load(countries) {
        Ok((geography, _, package)) => (geography, package),
        Err(why) => {
            problem = Some(why);
            load(None)
                .map(|(geography, _, package)| (geography, package))
                .expect("the package that comes with the program is right")
        }
    });
    problem.map_or(opened.map_err(|why| why.to_string()), Err)
}

fn create(path: &Path, options: &NewWorld) -> Outcome {
    let (mut world, geography, package) = new_world(options)?;
    Game::create(
        path,
        &mut world,
        geography,
        package,
        Rules { countries: options.only.as_deref(), forward: false },
        "",
    )
    .map_err(|why| why.to_string())?;
    println!("{} created. Seed {}, first day {}.", path.display(), world.seed(), world.today());
    Ok(())
}

fn live(path: &Path, years: i32, days: i32, until: Option<Date>, progress: bool) -> Outcome {
    if years < 0 || days < 0 || years > 500 || days > 200_000 {
        return Err("Say how long to live, such as --years 30.".into());
    }
    let (mut game, mut world) = open(path)?;
    let until = until.unwrap_or_else(|| world.today().plus_years(years).plus_days(days));
    let begin = Instant::now();
    while world.today() < until {
        world.advance();
        if world.today().is_due(Cadence::Monthly) || world.today() == until {
            game.write(&world.take_unsaved(), "").map_err(|why| why.to_string())?;
            if progress {
                println!("{}", world.today());
            }
        }
    }
    println!("{} in {:.1} s. Fingerprint {}.", world.today(), begin.elapsed().as_secs_f64(), world.fingerprint());
    Ok(())
}

fn verify(path: &Path) -> Outcome {
    let (game, world) = open(path)?;
    let mut faults = world.verify();
    faults.extend(game.verify().map_err(|why| why.to_string())?);
    if faults.is_empty() {
        println!(
            "{}: {} is right. {} events, every total closed.",
            path.display(),
            world.today(),
            game.count_events().map_err(|why| why.to_string())?
        );
        return Ok(());
    }
    faults.iter().for_each(|fault| println!("{fault}"));
    Err(format!("{} faults.", faults.len()))
}

fn sources() -> Outcome {
    let (_, provenance, _) = load(None)?;
    println!("Data of {}", provenance.version);
    for source in provenance.sources {
        println!("{}\n  {}\n  {}\n  {}", source.name, source.credit, source.licence, source.address);
    }
    Ok(())
}

fn many(count: u32, first: u32, years: i32, mut options: NewWorld) -> Outcome {
    if !(2..=200).contains(&years) {
        return Err("Say between 2 and 200 years.".into());
    }
    let mut wrong = 0;
    for number in first..first.saturating_add(count) {
        options.seed = format!("seed {number}");
        match seeds::live(new_world(&options)?.0, years) {
            Ok(line) => println!("ok seed {number}: {line}"),
            Err(why) => {
                wrong += 1;
                println!("FAIL seed {number}: {why}");
            }
        }
    }
    if wrong == 0 { Ok(()) } else { Err(format!("{wrong} of {count} worlds are wrong.")) }
}

fn bench(years: i32, options: &NewWorld) -> Outcome {
    let begin = Instant::now();
    let (mut world, ..) = new_world(options)?;
    println!("World ready in {:.2} s", begin.elapsed().as_secs_f64());
    let until = world.today().plus_years(years.clamp(1, 500));
    while world.today() < until {
        world.advance();
        world.forget_events();
    }
    let spent = world.spent();
    let each = |total: std::time::Duration| total.as_secs_f64() * 1000.0 / f64::from(spent.days.max(1));
    let all = spent.population + spent.people + spent.offices + spent.economy + spent.society + spent.government;
    println!(
        "{} days, {:.1} ms each, slowest {:.1} ms",
        spent.days,
        each(all),
        spent.slowest_day.as_secs_f64() * 1000.0
    );
    println!(
        "  population {:.1} ms, people {:.1} ms, offices {:.1} ms, economy {:.1} ms, society {:.1} ms, governments {:.1} ms",
        each(spent.population),
        each(spent.people),
        each(spent.offices),
        each(spent.economy),
        each(spent.society),
        each(spent.government)
    );
    println!("  {} people with a name, {} alive", world.state().people.count(), world.state().people.living());
    println!("  {} threads", std::thread::available_parallelism().map_or(1, usize::from));
    let faults = world.verify();
    println!("Fingerprint {} on {}", world.fingerprint(), world.today());
    if faults.is_empty() { Ok(()) } else { Err(faults.join("\n")) }
}
