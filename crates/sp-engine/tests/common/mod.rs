//! What the tests of a life share: a small world where Marina Couto, from Campos dos Goytacazes, lives.

use std::sync::{Arc, LazyLock};

use sp_core::codec::Fingerprint;
use sp_core::{EventKind, MunicipalityId, Seed};
use sp_engine::World;
use sp_geo::{Geography, package};
use sp_people::{NewPlayer, Sex};

pub static FEW: LazyLock<(Arc<Geography>, Fingerprint)> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    let (geography, _, print) = package::read(&bytes).unwrap();
    (Arc::new(geography.keep(&["BR", "US", "PT"])), print)
});

pub fn played(seed: u64, office: Option<&str>, age: i32) -> World {
    let (geography, print) = &*FEW;
    let day = "2026-01-01".parse().unwrap();
    let home = geography.municipalities.names.iter().position(|name| name == "Campos dos Goytacazes").unwrap();
    let mut other = World::new(geography.clone(), *print, Seed::new(9), day, None);
    other.advance();
    let head = other.state().offices.holders().next().unwrap();
    let mut traits = other.state().people.traits(geography, Seed::new(9), head);
    (traits.skills, traits.profession, traits.degree) = ([80, 78, 70, 82, 70, 70], 2, 2);
    let player = NewPlayer {
        given: "Marina".into(),
        family: "Couto".into(),
        sex: Sex::Female,
        birth: day.plus_years(-age),
        home: MunicipalityId::from_index(home),
        traits,
        mortal: true,
        office: office.map(str::to_owned),
    };
    World::new(geography.clone(), *print, Seed::new(seed), day, Some(player))
}

pub fn live(world: &mut World, days: i32) -> Vec<EventKind> {
    let mut kinds = Vec::new();
    for _ in 0..days {
        world.advance();
        kinds.extend(world.log().iter().map(|(_, event)| event.kind));
        world.forget_events();
    }
    kinds
}
