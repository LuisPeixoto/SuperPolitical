//! Builds `data/world.pack` and `data/shapes.pack`, the only files of real data the game needs, from the sources in `data/sources.json` (DAD-09).
//!
//!     sp-import <folder of the sources> <folder to write>
//!
//! It runs from the root of the repository. The same sources and rules give the same bytes on every system.

mod decimal;
mod estimates;
mod hierarchy;
mod outlines;
mod rules;
mod sources;

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::process::ExitCode;

use sp_geo::geography::NewCountry;
use sp_geo::{Confidence, Country, Fact, Field, Geography, SpecialArea, package, shapes};

use crate::decimal::decimal;
use crate::estimates::{Methods, Statistics};
use crate::hierarchy::{Divisions, People, divide, use_ibge_codes};
use crate::rules::{Level, Rules};
use crate::sources::{BrazilRow, CountryRow, Files, PlaceRow, Result, Row};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [sources, output] = &arguments[..] else {
        eprintln!("Usage: sp-import <folder of the sources> <folder to write>");
        return ExitCode::from(2);
    };
    match build(Path::new("data"), Path::new(sources), Path::new(output)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn build(data: &Path, sources: &Path, output: &Path) -> Result<()> {
    let files = Files::open(&data.join("sources.json"), sources)?;
    let rules = Rules::read(&data.join("rules"))?;
    let countries = sources::countries(&files)?;
    rules.check(&countries.iter().map(|c| c.code.as_str()).collect::<Vec<_>>())?;
    let areas = sources::natural_earth(&files)?;
    let statistics = Statistics::read(&files, &countries, &areas)?;
    let mut brazil = sources::brazil(&files)?;
    brazil.sort_by(|a, b| a.code.cmp(&b.code));

    let mut places: HashMap<String, Vec<PlaceRow>> = HashMap::new();
    for place in sources::places(&files)? {
        places.entry(place.country.clone()).or_default().push(place);
    }
    let mut divisions = divisions(&files)?;

    let mut new = Vec::new();
    let mut populations = Vec::new();
    for (position, row) in countries.iter().enumerate() {
        let mut places = places.remove(&row.code).unwrap_or_default();
        let mut divisions = divisions
            .remove(&row.code)
            .unwrap_or_else(|| Divisions { regions: BTreeMap::new(), towns: BTreeMap::new() });
        let mut people = People::Total(statistics.population(row).0);
        if row.code == "BR" {
            divisions = use_ibge_codes(&mut places, &brazil);
            people =
                People::Each(brazil.iter().map(|town| (town.code.clone(), town.population.max(0) as u64)).collect());
        }
        let divided = divide(&row.name, places, &divisions, rules.level(&row.code)?, &people);
        report(row, &divided.level, &divided.populations);
        populations.push(divided.populations);
        let name_pt = rules
            .name_pt(&row.code)
            .cloned()
            .or_else(|| natural_name(&areas, &row.code))
            .ok_or_else(|| format!("{} has no name in Portuguese", row.code))?;
        let country = Country::new(
            row.code.clone(),
            row.name.clone(),
            name_pt,
            row.continent.clone(),
            rules.standing(&row.code),
            rules.words(&row.code)?,
            rules.offices(&row.code, position)?,
            statistics.vital(row),
            rules.culture_of(&row.code, &row.continent)?,
        );
        new.push(NewCountry { country, regions: divided.regions });
    }
    if let Some(lost) = places.keys().next() {
        return Err(format!("there are places in {lost}, which is not a country of the list"));
    }

    let mut methods = Methods::default();
    let (currencies, positions) = statistics.currencies(&countries, &mut methods);
    for (position, (new, row)) in new.iter_mut().zip(&countries).enumerate() {
        new.country.currency = positions[position];
        new.country.measures = statistics.measures(row, &mut methods);
    }
    let mut world = Geography::build(new, special_areas(&areas, &countries, &rules), rules.cultures(), currencies);
    for ((country, row), people) in world.country_ids().zip(&countries).zip(populations) {
        let towns = world.municipalities_of(country);
        let (_, (source, period)) = statistics.population(row);
        let method = methods.id(
            &source,
            &period,
            "population of the country shared out by the people of the places GeoNames knows",
            Confidence::Estimated,
        );
        for (town, count) in towns.clone().zip(people) {
            world.facts.set(town, Field::Population, Fact { value: count as i64, method });
        }
        let own = (row.code == "BR").then_some(brazil.as_slice());
        statistics.fill(&mut world, &mut methods, towns, row, own);
    }
    world.methods = methods.list;
    validate(&world, &brazil)?;
    println!(
        "{} countries, {} regions, {} municipalities, {} localities, {} methods",
        world.countries.len(),
        world.regions.len(),
        world.municipalities.names.len(),
        world.localities.names.len(),
        world.methods.len()
    );
    let drawn = outlines::build(&files, &world, &areas)?;
    println!(
        "{} outlines with {} points, {} lines",
        drawn.outline_points.len(),
        drawn.outlines.len() / 2,
        drawn.line_points.len()
    );
    let save = |name: &str, bytes: &[u8]| {
        println!("{name}: {} KB", bytes.len() / 1024);
        std::fs::write(output.join(name), bytes).map_err(|e| format!("{name}: {e}"))
    };
    let packed = package::write(world, files.provenance).map_err(|e| e.to_string())?;
    let (_, _, fingerprint) = package::read(&packed).map_err(|e| e.to_string())?;
    save("world.pack", &packed)?;
    save("shapes.pack", &shapes::write(&drawn, fingerprint).map_err(|e| e.to_string())?)
}

fn report(country: &CountryRow, level: &Level, populations: &[u64]) {
    if std::env::var_os("SP_IMPORT_REPORT").is_some() {
        let total: u64 = populations.iter().sum();
        println!(
            "{}\t{level:?}\t{}\t{}\t{}",
            country.code,
            populations.len(),
            total,
            total / populations.len().max(1) as u64
        );
    }
}

/// The divisions of the source, by country.
fn divisions(files: &Files) -> Result<HashMap<String, Divisions>> {
    let mut all: HashMap<String, Divisions> = HashMap::new();
    for level in [1, 2] {
        for (code, name) in sources::divisions(files, level)? {
            let Some((country, code)) = code.split_once('.') else { continue };
            let country = all
                .entry(country.into())
                .or_insert_with(|| Divisions { regions: BTreeMap::new(), towns: BTreeMap::new() });
            if level == 1 { &mut country.regions } else { &mut country.towns }.insert(code.into(), name);
        }
    }
    for divisions in all.values_mut() {
        // `00` is how the source writes “not known”.
        divisions.regions.remove("00");
    }
    Ok(all)
}

/// The name Natural Earth gives in Portuguese. The row of the country comes before the ones of its far islands.
fn natural_name(areas: &[Row], code: &str) -> Option<String> {
    let rows = || areas.iter().filter(|row| row.get("ISO_A2_EH").is_some_and(|c| c == code));
    let main = rows()
        .find(|row| row.get("TYPE").is_some_and(|t| t != "Dependency") || row.get("ISO_A2").is_some_and(|c| c == code));
    main.or_else(|| rows().next()).and_then(|row| row.get("NAME_PT")).filter(|name| !name.is_empty()).cloned()
}

fn special_areas(areas: &[Row], countries: &[CountryRow], rules: &Rules) -> Vec<SpecialArea> {
    let text = |row: &Row, column: &str| row.get(column).cloned().unwrap_or_default();
    // A country is in the list by its own code. France and Norway have it only in the second column.
    let is_country = |row: &Row| {
        let (code, kind) = (text(row, "ISO_A2_EH"), text(row, "TYPE"));
        countries.iter().any(|c| c.code == code)
            && (text(row, "ISO_A2") == code
                || ["Sovereign country", "Country", "Disputed", "Sovereignty"].contains(&kind.as_str()))
    };
    let mut found: Vec<SpecialArea> = areas
        .iter()
        .filter(|row| !is_country(row))
        .map(|row| {
            let (name, note) = (text(row, "ADMIN"), text(row, "NOTE_BRK"));
            SpecialArea {
                name_pt: rules.area_pt(&name).cloned().unwrap_or_else(|| text(row, "NAME_PT")),
                note: if note.is_empty() { text(row, "TYPE") } else { note },
                latitude: decimal(&text(row, "LABEL_Y"), 5).unwrap_or(0) as i32,
                longitude: decimal(&text(row, "LABEL_X"), 5).unwrap_or(0) as i32,
                name,
            }
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

/// What must be true before a package is written.
fn validate(world: &Geography, brazil: &[BrazilRow]) -> Result<()> {
    world.check().map_err(|what| format!("the world is wrong: {what}"))?;
    let facts = &world.facts;
    for (town, name) in world.municipalities.names.iter().enumerate() {
        let of = |field| facts.get(town, field).value;
        if Field::ALL.iter().any(|&field| of(field) < 0) || name.is_empty() {
            return Err(format!("{name} has a value below zero or no name"));
        }
        if of(Field::Unemployed) > of(Field::LabourForce)
            || of(Field::LabourForce) > of(Field::Population)
            || of(Field::Development) > 1000
        {
            return Err(format!("{name} has more unemployed than workers, or more workers than people"));
        }
    }
    let codes: Vec<&String> = world
        .country_by_code("BR")
        .map(|id| world.municipalities_of(id))
        .into_iter()
        .flatten()
        .map(|m| &world.municipalities.codes[m])
        .collect();
    if !codes.iter().copied().eq(brazil.iter().map(|row| &row.code)) {
        return Err("the municipalities of Brazil are not the ones of IBGE".into());
    }
    Ok(())
}
