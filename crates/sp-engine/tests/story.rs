//! The days of who plays, lived by somebody who answers everything.

#[allow(dead_code)]
mod common;

use std::collections::BTreeMap;

use sp_core::{Because, EventKind, News, Random, Seed};
use sp_engine::World;
use sp_government::Refusal;
use sp_story::book::{SETS, book};
use sp_story::{Story, Tale};

use common::{FEW as DATA, played};

fn story(world: &World) -> &Story {
    world.state().story.as_ref().expect("who plays has a story")
}

/// Lives the parts of a day, choosing by a number of its own. Returns the scenes that were lived.
fn play_day(world: &mut World, random: &mut Random) -> Vec<String> {
    let mut lived = Vec::new();
    loop {
        let now = story(world);
        let open: Vec<usize> = (0..now.cards.len()).filter(|&at| now.cards[at].state == 0).collect();
        let Some(&card) = random.pick(&open) else { return lived };
        // One in eight is let go.
        if random.chance(1, 8) {
            if world.live_scene(&Tale::Pass).is_err() {
                return lived;
            }
            continue;
        }
        lived.push(story(world).cards[card].scene.clone());
        world.live_scene(&Tale::Enter { card }).unwrap();
        let mut steps = 0;
        while let Some((scene, beat, _)) = story(world).now() {
            let (scene, choices) = (scene.id.clone(), beat.choices.len());
            let at = random.below(choices as u32) as usize;
            let answered = world.live_scene(&Tale::Answer { choice: at });
            assert!(matches!(answered, Ok(_) | Err(Refusal::NotNow)), "{scene}: {answered:?}");
            steps += 1;
            assert!(steps < 60, "{scene} never ends");
        }
    }
}

#[test]
fn a_life_of_scenes_never_stops_and_is_the_same_when_lived_again() {
    for (office, luck) in [(Some("councillor"), 1_u64), (Some("head"), 2), (None, 3)] {
        let mut world = played(20 + luck, office, 41);
        let start = world.snapshot();
        let mut random = Random::new(Seed::new(luck), 900, 1, world.today());
        let mut times: BTreeMap<String, u32> = BTreeMap::new();
        let mut busy = 0;
        for day in 0..420 {
            let mut today: Vec<&str> = story(&world).cards.iter().map(|card| card.scene.as_str()).collect();
            let many = today.len();
            today.sort_unstable();
            today.dedup();
            assert_eq!(today.len(), many, "the same thing does not happen twice in a day: {today:?}");
            let lived = play_day(&mut world, &mut random);
            busy += u32::from(!lived.is_empty());
            for one in lived {
                *times.entry(one).or_default() += 1;
            }
            if day % 60 == 0 {
                let copy =
                    World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).expect("a game with a story opens");
                assert_eq!(copy.fingerprint(), world.fingerprint());
            }
            world.advance();
        }
        assert!(world.verify().is_empty());
        let events = world.log().iter().filter(|(_, event)| event.kind == EventKind::SceneLived).count();
        assert!(events > 34, "{office:?}: only {events} answers in fourteen months");
        assert!((24..400).contains(&busy), "{office:?}: {busy} days had something to live");
        assert!(times.len() >= 16, "{office:?}: only {} different scenes: {times:?}", times.len());
        assert!(times.values().all(|&times| times <= 14), "{office:?}: something is repeated: {times:?}");
        // The same answers on the same days give the same life, down to the last person.
        let mut again = World::restore(DATA.0.clone(), DATA.1, &start).unwrap();
        while again.today() < world.today() {
            again.repeat(&world.state().orders);
            again.advance();
        }
        assert_eq!(again.state().story, world.state().story);
        assert_eq!(again.state().people, world.state().people);
    }
}

#[test]
fn nobody_can_be_in_two_places_and_what_is_missed_is_remembered() {
    let mut world = played(31, Some("head"), 44);
    let mut both = 0;
    for _ in 0..200 {
        let now = story(&world).clone();
        assert_eq!(world.live_scene(&Tale::Answer { choice: 0 }), Err(Refusal::Gone), "nothing is open");
        let last = now.cards.len().checked_sub(1);
        if let Some(last) = last.filter(|&last| last > 0) {
            let told = now.told.len();
            world.live_scene(&Tale::Enter { card: last }).unwrap();
            assert!(world.live_scene(&Tale::Enter { card: 0 }).is_err());
            let now = story(&world);
            assert!(now.cards[..last].iter().all(|card| card.state == 2), "what was before went on without the player");
            assert!(now.told.len() >= told);
            both += 1;
        }
        world.advance();
        assert!(story(&world).running.is_none(), "a new day begins with nothing open");
    }
    assert!(both > 5, "{both} days with more than one thing");
    assert!(world.live_scene(&Tale::Enter { card: 40 }).is_err());
}

#[test]
fn an_observer_has_no_story_and_every_picture_is_used_by_somebody() {
    let (geography, print) = &*DATA;
    let mut world = World::new(geography.clone(), *print, Seed::new(5), "2026-01-01".parse().unwrap(), None);
    world.advance();
    assert!(world.state().story.is_none());
    assert_eq!(world.live_scene(&Tale::Pass), Err(Refusal::Gone));
    let used: Vec<&str> = SETS.into_iter().filter(|set| book().all().iter().any(|scene| scene.set == *set)).collect();
    assert!(used.len() >= 13, "{used:?}");
}

#[test]
fn what_shakes_the_country_knocks_on_the_door_of_who_governs_it() {
    for (office, wanted) in [(Some("head"), true), (Some("councillor"), false)] {
        let mut world = played(51, office, 44);
        world.with_story(|story, stage| {
            let story = story.as_mut().unwrap();
            let player = stage.world.people.player().unwrap().person;
            let country = stage.world.people.country(player);
            let cause = stage.world.log.iter().next().unwrap().0;
            let id = stage.world.write(News::of(EventKind::ProtestsBegan, country).because(Because::Event(cause)));
            let event = stage.world.log.iter().find(|(at, _)| *at == id).unwrap().1.clone();
            story.day(stage, &[(id, event)]);
            assert_eq!(story.cards.iter().any(|card| card.scene == "crisis-protest"), wanted, "{office:?}");
        });
    }
}
