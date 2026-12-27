//! Everything the game knows about a place, and where each value came from (DAD-06).

use sp_core::{Date, Event, EventKind, Money, MunicipalityId, Place, RegionId};
use sp_engine::World;
use sp_geo::geography::Found;
use sp_geo::{Confidence, Country, Field, RuleOrigin, Standing};
use sp_people::{AGES, Group, Sex};
use sp_save::Game;

pub fn show(world: &World, game: Option<&Game>, path: &str) -> Result<(), String> {
    let geography = world.geography();
    let found = geography.find(path)?;
    let (place, towns) = match found {
        Found::Country(id) => (Place::Country(id), geography.municipalities_of(id)),
        Found::Region(id) => (Place::Region(id), geography.municipalities_of_region(id)),
        Found::Municipality(id) => (Place::Municipality(id), id.index()..id.index() + 1),
    };
    title(world, found);
    println!("\nOn {}", world.today());
    let state = world.state();
    println!("  {:<38} {:>22}", "people", number(state.population.of_towns(towns.clone()) as i64));
    match state.offices.holder(geography, place) {
        Some((person, since, terms)) => {
            let sex = if state.people.sex(person) == Sex::Female { "woman" } else { "man" };
            let age = state.people.age(person, world.today());
            println!(
                "  governed by {} ({sex}, {age} years old) since {since}, term {}",
                state.people.name(geography, person),
                terms.max(1)
            );
        }
        None => println!("  nobody lives here, so nobody governs"),
    }
    ages(world, towns.clone());

    println!("\nAt the start, with the origin of each value");
    for &field in Field::ALL {
        println!(
            "  {:<38} {:>22}  {}",
            field.label(),
            value(field, geography.total(towns.clone(), field)),
            field.unit().trim_start_matches("cents of ")
        );
        origin(world, towns.clone(), field);
    }
    if let Found::Municipality(id) = found {
        localities(world, id);
    }
    if let Some(game) = game {
        println!("\nLatest events");
        for (id, event) in game.events_until(place, world.today(), 30).map_err(|why| why.to_string())? {
            println!("  {}", describe(world, &event));
            for cause in &event.causes {
                if let Some(cause) = game.event(*cause).map_err(|why| why.to_string())? {
                    println!("      event {} because of: {}", id.0, describe(world, &cause));
                }
            }
        }
    }
    Ok(())
}

fn title(world: &World, found: Found) {
    let geography = world.geography();
    let country = match found {
        Found::Country(id) => id,
        Found::Region(id) => geography.regions[id.index()].country,
        Found::Municipality(id) => geography.country_of(id),
    };
    let country = geography.country(country);
    match found {
        Found::Country(id) => {
            let standing = match country.standing {
                Standing::Sovereign => "sovereign",
                Standing::Dependent => "dependent territory",
                Standing::Disputed => "disputed",
            };
            println!("{} ({}, {}), {standing}", country.name, country.name_pt, country.code);
            let (regions, towns) = (geography.regions_of(id).len(), geography.municipalities_of(id).len());
            println!("  {regions} × {}, {towns} × {}", country.region_word, country.municipality_word);
            if let Some(capital) = country.capital {
                println!("  capital {}", geography.localities.names[capital.index()]);
            }
            calendar(country, world.today());
        }
        Found::Region(id) => {
            println!("{}, {} of {}", geography.regions[id.index()].name, country.region_word, country.name)
        }
        Found::Municipality(id) => {
            let region = &geography.regions[geography.municipalities.regions[id.index()].index()];
            println!(
                "{}, {} of {}, {}",
                geography.municipalities.names[id.index()],
                country.municipality_word,
                region.name,
                country.name
            );
            println!("  code {}", geography.municipalities.codes[id.index()]);
        }
    }
}

fn known(origin: &RuleOrigin) {
    let how = match origin.confidence {
        Confidence::Official => "confirmed in",
        Confidence::Estimated => "not confirmed, from",
        Confidence::Generated => "nothing known, from the",
    };
    println!("        {how} {}", origin.source);
    if !origin.note.is_empty() {
        println!("        {}", origin.note);
    }
}

/// When the country votes for each office, and how that is known.
fn calendar(country: &Country, today: Date) {
    let offices = &country.offices;
    let rules = [offices.head, offices.legislature, offices.region, offices.municipality];
    println!("  calendar");
    for ((name, rule), origin) in
        ["head", "parliament", "regions", "municipalities"].iter().zip(rules).zip(&offices.origins)
    {
        let when = rule.vote.map_or("no vote".into(), |vote| {
            let limit =
                if rule.limit == 0 { "no limit of terms".into() } else { format!("{} in a row at most", rule.limit) };
            format!("every {} years, next {}, {limit}", vote.every, vote.after(today))
        });
        println!("    {name:<15} {when}");
        known(origin);
    }
    let (_, month, day) = offices.fiscal.in_year(today.year()).parts();
    println!("    {:<15} begins on {day:02}/{month:02} (day/month)", "fiscal year");
    offices.origins.last().iter().for_each(|origin| known(origin));
}

fn ages(world: &World, towns: std::ops::Range<usize>) {
    let mut ages = [0_u64; AGES];
    for town in towns {
        for (index, &count) in world.state().population.groups_of(MunicipalityId::from_index(town)).iter().enumerate() {
            ages[Group::at(index).age] += u64::from(count);
        }
    }
    let names = ["0–14", "15–24", "25–44", "45–64", "65+"];
    let parts: Vec<String> =
        names.iter().zip(ages).map(|(name, count)| format!("{name}: {}", number(count as i64))).collect();
    println!("  ages {}", parts.join("  "));
}

/// The ways a value was obtained in these municipalities. A country can have more than one.
fn origin(world: &World, towns: std::ops::Range<usize>, field: Field) {
    let geography = world.geography();
    let mut ids: Vec<u16> = towns.map(|town| geography.facts.get(town, field).method.0).collect();
    ids.sort_unstable();
    ids.dedup();
    for method in ids.into_iter().map(|id| &geography.methods[usize::from(id)]) {
        println!("      {}: {}, {}; {}", method.confidence.label(), method.source, method.period, method.how);
        debug_assert!(method.confidence >= Confidence::Official);
    }
}

fn localities(world: &World, town: MunicipalityId) {
    let places = world.locality_populations(town);
    println!("\nPlaces ({})", places.len());
    for (place, people) in places.iter().take(12) {
        println!("  {:<38} {:>22}", world.geography().localities.names[place.index()], number(*people as i64));
    }
}

fn describe(world: &World, event: &Event) -> String {
    let geography = world.geography();
    let place = match event.place {
        Place::World => "the world".into(),
        Place::Country(id) => geography.country(id).name.clone(),
        Place::Region(RegionId(id)) => geography.regions[id as usize].name.clone(),
        Place::Municipality(id) => geography.municipalities.names[id.index()].clone(),
        Place::Locality(id) => geography.localities.names[id.index()].clone(),
    };
    let who =
        event.people.first().map_or_else(|| "somebody".into(), |&person| world.state().people.name(geography, person));
    let tier = || {
        let tier = event
            .effects
            .iter()
            .find(|effect| effect.what == sp_core::EffectKind::Tier)
            .map_or(0, |effect| effect.amount);
        ["the head of the country", "the parliament", "the regions", "the municipalities"]
            .get(tier as usize)
            .copied()
            .unwrap_or("somebody")
    };
    let day: Date = event.day;
    match event.kind {
        EventKind::WorldBegan => format!("{day} the game began"),
        EventKind::ElectionHeld => format!("{day} {place} voted for {}", tier()),
        EventKind::TookOffice => format!("{day} {who} took office in {place}"),
        EventKind::PersonDied => format!("{day} {who} died"),
        EventKind::FiscalYearBegan => format!("{day} a fiscal year began in {place}"),
        EventKind::LegislatureBegan => format!("{day} a new parliament began its work in {place}"),
        other => format!("{day} {place}: {}", words(other)),
    }
}

/// `RecessionBegan` as “recession began”.
fn words(kind: EventKind) -> String {
    let mut text = String::new();
    for letter in format!("{kind:?}").chars() {
        if letter.is_uppercase() && !text.is_empty() {
            text.push(' ');
        }
        text.extend(letter.to_lowercase());
    }
    text
}

fn value(field: Field, value: i64) -> String {
    match field.unit() {
        unit if unit.starts_with("cents") => format!("{}.{:02}", number(value / 100), Money(value).0 % 100),
        _ => number(value),
    }
}

/// 1234567 as 1,234,567.
fn number(value: i64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
