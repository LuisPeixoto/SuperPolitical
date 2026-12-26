//! Votes that are counted one by one, and somebody who goes from the council of a city to the head of a country.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{EventKind, MunicipalityId, Seed};
use sp_elections::career::FallKind;
use sp_elections::{Seat, Step};
use sp_engine::World;
use sp_geo::{Geography, package};
use sp_government::Refusal;
use sp_people::{NewPlayer, Sex};

/// The career needs only its country and somebody to trade with.
static SMALL: LazyLock<Arc<Geography>> = LazyLock::new(|| Arc::new(DATA.0.keep(&["BR", "US"])));
static DATA: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (Arc::new(geography.keep(&["BR", "US", "DE", "GB", "FR"])), print)
});

fn world(seed: u64, office: Option<&str>) -> World {
    world_of(&DATA.0, seed, office)
}

fn world_of(geography: &Arc<Geography>, seed: u64, office: Option<&str>) -> World {
    let day = "2026-01-01".parse().unwrap();
    let home = geography.municipalities.names.iter().position(|name| name == "Campos dos Goytacazes").unwrap();
    let mut other = World::new(geography.clone(), DATA.1, Seed::new(9), day, None);
    other.advance();
    let head = other.state().offices.holders().next().unwrap();
    let mut traits = other.state().people.traits(geography, Seed::new(9), head);
    (traits.skills, traits.beliefs) = ([92, 80, 60, 60, 80, 85], [50, 50, 55, 55]);
    let player = NewPlayer {
        given: "Marina".into(),
        family: "Couto".into(),
        sex: Sex::Female,
        birth: "1986-05-04".parse().unwrap(),
        home: MunicipalityId::from_index(home),
        traits,
        mortal: false,
        office: office.map(str::to_owned),
    };
    World::new(geography.clone(), DATA.1, Seed::new(seed), day, Some(player))
}

fn live(world: &mut World, days: i32) -> BTreeMap<EventKind, usize> {
    let mut kinds = BTreeMap::new();
    for _ in 0..days {
        world.advance();
        for (_, event) in world.log().iter() {
            *kinds.entry(event.kind).or_default() += 1;
        }
        world.forget_events();
    }
    kinds
}

#[test]
fn every_country_votes_by_its_own_rules() {
    let mut world = world(3, None);
    let kinds = live(&mut world, 365 * 4 + 200);
    let of = |kind: EventKind| kinds.get(&kind).copied().unwrap_or(0);
    assert!(of(EventKind::RaceDecided) >= 7 && of(EventKind::RunoffCalled) >= 1, "{kinds:?}");
    assert_eq!(world.verify(), Vec::<String>::new());
    let geography = world.geography().clone();
    for code in ["BR", "US", "DE", "GB", "FR"] {
        let country = geography.country_by_code(code).unwrap();
        let race = world
            .state()
            .elections
            .races
            .iter()
            .rev()
            .find(|race| race.country == country && race.seat() == Seat::Head && race.winner.is_some())
            .unwrap_or_else(|| panic!("{code} did not vote"));
        let round = &race.rounds[0];
        let voted: u64 = round.votes.iter().sum::<u64>() + round.blank;
        let turnout = voted * 100 / (voted + round.absent);
        assert!((40..98).contains(&turnout), "{code}: {turnout}%");
        assert_eq!(round.regions.len(), geography.regions_of(country).len());
        let share = race.share(race.winner.unwrap());
        assert!((150_000..900_000).contains(&share), "{code}: {share}");
        // Two rounds end with more than half.
        assert!(race.rounds.len() == 1 || share > 500_000, "{code}: {share}");
        let parliament = &world.state().governments.nations[country.index()].parliament;
        assert!(
            parliament.seats[0].iter().filter(|&&seats| seats > 0).count() >= 2,
            "{code}: {:?}",
            parliament.seats[0]
        );
        assert_eq!(parliament.seats[0].iter().sum::<u16>(), parliament.members(0));
    }
    let copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.state().elections, world.state().elections);
}

/// Runs for an office and does what a good candidate does, until the vote.
fn run(world: &mut World, office: &str) -> Result<bool, Refusal> {
    world.step(&Step::Run { office: office.into() })?;
    for at in 0..4 {
        let _ = world.step(&Step::Promise { at, on: true });
    }
    for role in 0..4 {
        world.step(&Step::Names { role })?;
        let person = world.state().elections.career.as_ref().unwrap().campaign.as_ref().unwrap().names[0].person.0;
        let _ = world.step(&Step::Hire { role, person });
    }
    let number = world.state().elections.career.as_ref().unwrap().campaign.as_ref().unwrap().race;
    let _ = world.step(&Step::Slogan { text: "Quem mora decide".into() });
    while world.state().elections.career.as_ref().unwrap().campaign.is_some() {
        live(world, 1);
        let Some(campaign) = world.state().elections.career.as_ref().unwrap().campaign.clone() else { break };
        for offer in &campaign.offers {
            world.step(&Step::Donation { offer: offer.number, yes: offer.legal }).unwrap();
        }
        if campaign.debates.iter().any(|debate| debate.day == world.today() && !debate.done) {
            for _ in 0..5 {
                world.step(&Step::Debate { choice: 0 }).unwrap();
            }
        }
    }
    Ok(world.state().elections.race(number).unwrap().won_by_you())
}

/// The career of the first playable version: council, city hall, state and country, losing on the way.
#[test]
fn somebody_goes_from_the_council_to_the_head_of_the_country() {
    let mut world = world_of(&SMALL, 11, None);
    let party = world.with_elections(|elections, governments, scene| {
        let person = elections.career.as_ref().unwrap().person;
        let country = elections.career.as_ref().unwrap().country(scene.geography);
        governments.nations[country.index()].parliament.natural(scene.seed, person, &scene.traits(person)).unwrap()
    });
    assert_eq!(world.step(&Step::Run { office: "head".into() }).unwrap_err(), Refusal::NoParty);
    world.step(&Step::Join { party: party as u8 }).unwrap();
    assert_eq!(world.step(&Step::Run { office: "head".into() }).unwrap_err(), Refusal::NotWanted);
    let mut won = Vec::new();
    let mut lost = 0;
    for _ in 0..52 * 30 {
        live(&mut world, 7);
        let serving = world.state().governments.me.as_ref().map(|me| me.office.clone());
        // Something to be known for, between votes.
        if let Some(number) = world.state().elections.movements.iter().max_by_key(|one| one.bond).map(|one| one.number)
        {
            let _ = world.step(&Step::Movement { number, how: 0 });
        }
        let _ = world.step(&Step::Press);
        for _ in 0..5 {
            let _ = world.step(&Step::Reply { choice: 0 });
        }
        // Nobody leaves an office for a smaller one.
        let ladder = ["head", "governor", "mayor", "councillor"];
        let now = ladder.iter().position(|&office| serving.as_deref() == Some(office)).unwrap_or(4);
        // The first one is small.
        let from = if won.is_empty() { 3 } else { 0 };
        for &office in &ladder[from..now.min(3) + 1] {
            match run(&mut world, office) {
                Ok(true) => won.push(office),
                Ok(false) => lost += 1,
                Err(_) => continue,
            }
            break;
        }
        if won.contains(&"head") && world.state().governments.me.as_ref().is_some_and(|me| me.office == "head") {
            break;
        }
    }
    let career = world.state().elections.career.clone().unwrap();
    println!("{won:?} lost {lost} on {}: {:?}", world.today(), career.held);
    assert!(won.contains(&"councillor") && won.contains(&"head"), "{won:?}, lost {lost}");
    assert!(career.held.len() >= 3);
    assert_eq!(world.verify(), Vec::<String>::new());
    let copy = World::restore(SMALL.clone(), DATA.1, &world.snapshot()).unwrap();
    assert_eq!(copy.state().elections, world.state().elections);
}

#[test]
fn the_largest_parliament_fits_in_a_copy() {
    // China elects almost three thousand members, and the ones who won wait some days for their first one.
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = sp_geo::package::read(&bytes).unwrap();
    let geography = Arc::new(geography.keep(&["CN"]));
    let country = geography.country_by_code("CN").unwrap();
    let mut world = World::new(geography.clone(), print, Seed::new(2), "2027-06-01".parse().unwrap(), None);
    let mut waited = 0;
    for _ in 0..400 {
        world.advance();
        world.forget_events();
        if world.state().governments.nations[country.index()].elected.is_some() {
            waited += 1;
            if waited == 1 {
                assert!(World::restore(geography.clone(), print, &world.snapshot()).is_ok());
            }
        }
    }
    assert!(waited > 0, "nobody was elected");
}

#[test]
fn an_office_that_ends_leaves_a_life_after_it() {
    let mut world = world(5, Some("head"));
    let me = world.state().people.player().unwrap().person;
    live(&mut world, 500);
    let elections = &world.state().elections;
    let career = elections.career.as_ref().unwrap();
    assert!(world.state().governments.me.is_none(), "nobody ran for her");
    let fall = career.falls.last().unwrap();
    assert_eq!((fall.kind, fall.seen), (FallKind::Ended as u8, false));
    assert!(career.held.iter().any(|held| held.seat == Seat::Head as u8 && held.to.is_some()));
    assert!(elections.races.iter().any(|race| race.candidates.iter().all(|one| one.person != me)));
    // The same steps on the same days give the same world.
    world.step(&Step::Seen).unwrap();
    assert!(world.state().elections.career.as_ref().unwrap().falls.iter().all(|fall| fall.seen));
}

#[test]
fn a_party_is_founded_with_names_and_money() {
    let mut world = world(7, Some("mayor"));
    let found = Step::Found {
        name: "Cidade Viva".into(),
        short: "cv".into(),
        motto: "Quem mora decide".into(),
        symbol: 0,
        color: 0,
        economy: 38,
        customs: 35,
        flags: vec![0, 5],
        monthly: 100_000,
    };
    assert_eq!(world.step(&found).unwrap_err(), Refusal::NoMoney);
    world.with_elections(|elections, _, _| elections.career.as_mut().unwrap().savings = 400_000_000_000);
    world.step(&found).unwrap();
    world.step(&Step::Street { monthly: 60_000_000 }).unwrap();
    live(&mut world, 900);
    let career = world.state().elections.career.as_ref().unwrap();
    assert!(career.founding.is_none() && career.leads, "{:?}", career.founding);
    let country = world.geography().country_by_code("BR").unwrap();
    let parliament = &world.state().governments.nations[country.index()].parliament;
    assert_eq!(parliament.parties.last().unwrap().kind, 99);
    assert!(World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).is_ok());
}
