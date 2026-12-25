//! The package in the repository, checked against facts anyone can look up.

use std::fs;
use std::sync::LazyLock;

use sp_core::MunicipalityId;
use sp_geo::geography::Found;
use sp_geo::{Confidence, Field, Geography, Measure, PackageError, Provenance, Standing, package};

static BYTES: LazyLock<Vec<u8>> =
    LazyLock::new(|| fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap());
static WORLD: LazyLock<(Geography, Provenance)> = LazyLock::new(|| {
    let (geography, provenance, _) = package::read(&BYTES).unwrap();
    (geography, provenance)
});

fn municipality(path: &str) -> MunicipalityId {
    match WORLD.0.find(path) {
        Ok(Found::Municipality(id)) => id,
        other => panic!("{path}: {other:?}"),
    }
}

#[test]
fn every_country_and_territory_is_there() {
    let world = &WORLD.0;
    let count = |standing| world.countries.iter().filter(|c| c.standing == standing).count();
    assert_eq!(world.countries.len(), 250);
    assert_eq!(count(Standing::Sovereign), 194, "the 193 members of the United Nations and the Vatican");
    assert!(world.country_ids().all(|id| !world.municipalities_of(id).is_empty()), "no country without a municipality");
    let empty: Vec<&str> = world.countries.iter().filter(|c| c.capital.is_none()).map(|c| c.code.as_str()).collect();
    // Where the source does not say which city is the capital, neither does the game.
    assert_eq!(empty, ["AQ", "BV", "EH", "HM", "IL", "IO", "PS", "TK", "UM"]);
    assert!(world.areas.iter().any(|area| area.name == "Siachen Glacier"));
}

#[test]
fn brazil_is_the_one_of_ibge() {
    let world = &WORLD.0;
    let brazil = world.country_by_code("br").unwrap();
    assert_eq!((world.regions_of(brazil).len(), world.municipalities_of(brazil).len()), (27, 5571));
    assert_eq!(world.total(world.municipalities_of(brazil), Field::Population), 203_080_756, "census of 2022");
    let campos = municipality("Brasil/Rio de Janeiro/campos dos goytacazes");
    let population = world.facts.get(campos.index(), Field::Population);
    assert_eq!((world.municipalities.codes[campos.index()].as_str(), population.value), ("3301009", 483_540));
    assert_eq!(world.methods[usize::from(population.method.0)].confidence, Confidence::Official);
    assert_eq!(world.facts.get(campos.index(), Field::Area).value, 403_249);
}

/// Days on which these countries really voted, or have announced that they will.
#[test]
fn countries_vote_on_their_real_days() {
    let world = &WORLD.0;
    let start = "2026-01-01".parse().unwrap();
    for (code, tier, day) in [
        ("BD", "legislature", "2026-02-12"),
        ("BR", "head", "2026-10-04"),
        ("BR", "municipality", "2028-10-01"),
        ("CO", "head", "2026-05-31"),
        ("DZ", "legislature", "2026-07-02"),
        ("ES", "legislature", "2026-11-29"),
        ("ET", "legislature", "2026-06-01"),
        ("FR", "head", "2027-04-11"),
        ("JP", "legislature", "2026-02-08"),
        ("KR", "region", "2026-06-03"),
        ("MX", "legislature", "2027-06-06"),
        ("NG", "head", "2027-01-16"),
        ("NG", "region", "2027-02-06"),
        ("UG", "head", "2026-01-15"),
        ("US", "legislature", "2026-11-03"),
        ("VN", "legislature", "2026-03-15"),
        ("ZA", "municipality", "2026-11-04"),
    ] {
        let offices = &world.country(world.country_by_code(code).unwrap()).offices;
        let rule = match tier {
            "head" => offices.head,
            "legislature" => offices.legislature,
            "region" => offices.region,
            _ => offices.municipality,
        };
        assert_eq!(rule.vote.unwrap().after(start).to_string(), day, "{code}, {tier}");
    }
}

#[test]
fn the_parts_add_up_to_the_whole() {
    let world = &WORLD.0;
    for town in (0..world.municipalities.names.len()).map(MunicipalityId::from_index) {
        let places = world.localities_of(town);
        let sum: i64 = world.localities.populations[places.clone()].iter().map(|&p| i64::from(p)).sum();
        assert!(
            places.is_empty() || sum == world.facts.get(town.index(), Field::Population).value,
            "{}",
            world.municipalities.names[town.index()]
        );
    }
    let people: i64 = world.facts.column(Field::Population).iter().sum();
    assert!((8_000_000_000..8_500_000_000).contains(&people), "{people} people in the world");
}

#[test]
fn a_country_starts_from_what_was_published_about_it() {
    let brazil = WORLD.0.country(WORLD.0.country_by_code("BR").unwrap());
    // World Bank, 2025: 5.0168% of inflation, 17.8207% of the GDP in exports, 5.587286 reais for a dollar.
    assert_eq!(brazil.measure(Measure::Inflation), 50_168);
    assert_eq!(brazil.measure(Measure::Exports), 178_207);
    // The year in the middle of 2015 to 2025.
    assert_eq!(brazil.measure(Measure::NetMigration), -208_581);
    let real = &WORLD.0.currencies[usize::from(brazil.currency)];
    assert_eq!((real.code.as_str(), real.rate.value), ("BRL", 5_587_286));
    let users = |code: &str| {
        WORLD.0.countries.iter().filter(|c| WORLD.0.currencies[usize::from(c.currency)].code == code).count()
    };
    assert!(users("EUR") >= 30 && users("XOF") == 8, "countries that share their money");
    // Nobody publishes the literacy of Germany. The game says that it does not know it.
    let germany = WORLD.0.country(WORLD.0.country_by_code("DE").unwrap());
    let literacy = germany.measures[Measure::Literacy.index()];
    assert_eq!(WORLD.0.methods[usize::from(literacy.method.0)].confidence, Confidence::Generated);
    assert!(literacy.value > 900_000);
}

#[test]
fn every_source_has_its_licence() {
    let sources = &WORLD.1.sources;
    assert!(
        sources.len() > 20
            && sources.iter().all(|s| !s.licence.is_empty() && !s.credit.is_empty() && s.sha256.len() == 64)
    );
}

#[test]
fn a_damaged_package_is_refused() {
    assert_eq!(package::read(b"").unwrap_err(), PackageError::NotAPackage);
    assert_eq!(package::read(b"SPWORLD\n\x09\0\0\0").unwrap_err(), PackageError::OtherVersion(9));
    let half = &BYTES[..BYTES.len() / 2];
    assert!(matches!(package::read(half), Err(PackageError::Damaged(_))));
    let mut changed = BYTES.clone();
    changed[20] ^= 1;
    assert!(matches!(package::read(&changed), Err(PackageError::Damaged(_))));
}

#[test]
fn the_outlines_belong_to_this_world() {
    let shapes = fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/shapes.pack")).unwrap();
    let (geography, _, fingerprint) = package::read(&BYTES).unwrap();
    let drawn = sp_geo::shapes::read(&shapes, &geography, fingerprint).unwrap();
    let brazil = geography.regions_of(geography.country_by_code("BR").unwrap());
    assert!(brazil.clone().all(|region| drawn.region_room[region] > 0), "every state of Brazil has an outline");
    assert_eq!(brazil.filter(|&region| drawn.region_codes[region].len() == 2).count(), 27);
    let other = sp_core::codec::Fingerprint([0; 32]);
    assert!(matches!(sp_geo::shapes::read(&shapes, &geography, other), Err(PackageError::Damaged(_))));
}
