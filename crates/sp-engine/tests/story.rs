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

/// Answers a scene until it ends.
fn finish(world: &mut World, random: &mut Random) {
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
        finish(world, random);
    }
}

/// Begins what can be begun, pushes what stopped and knocks on doors. A refusal is an answer like any other.
fn work_a_little(world: &mut World, random: &mut Random) {
    let now = story(world).clone();
    if let Some(open) = random.pick(&now.openings)
        && random.chance(1, 3)
    {
        let goal = sp_story::matters::goal(&open.goal).unwrap();
        let path = random.pick(&goal.paths).unwrap().id.clone();
        let _ = world.live_scene(&Tale::Begin { goal: open.goal.clone(), path });
    }
    for one in now.matters.iter().filter(|one| one.still > 3) {
        let _ = world.live_scene(&Tale::Push { goal: one.goal.clone(), how: random.below(3) as u8 });
    }
    if random.chance(1, 12) {
        let person = random.pick(&now.circle).unwrap().person.0;
        let _ = world.live_scene(&Tale::Knock { person, way: random.below(7) as u8 });
    }
    if random.chance(1, 20) {
        let _ = world.live_scene(&Tale::Look { person: random.pick(&now.circle).unwrap().person.0 });
    }
    if random.chance(1, 25) {
        let _ = world.live_scene(&Tale::Walk);
    }
    let person = random.pick(&now.circle).unwrap().person.0;
    let scene = ["talk", "meeting", "write-letter"][random.below(3) as usize].to_owned();
    if random.chance(1, 9) && world.live_scene(&Tale::Visit { scene, person }).is_ok() {
        finish(world, random);
    }
    if random.chance(1, 30) {
        let _ = world.live_scene(&Tale::Confront { person });
    }
    if random.chance(1, 20) {
        let _ = world.live_scene(&Tale::Court { how: random.below(3) as u8 });
    }
    if random.chance(1, 15) {
        let with = vec![random.pick(&now.circle).unwrap().person.0, random.pick(&now.circle).unwrap().person.0];
        let _ = world.live_scene(&Tale::Plot { target: person, through: random.below(4) as u8, with });
    }
    if random.chance(1, 12) {
        let [theme, promise, enemy, tone] =
            [random.below(8), random.below(5), random.below(6), random.below(4)].map(|one| one as u8);
        let _ = world.live_scene(&Tale::Speech { theme, promise, enemy, tone });
        let _ = world.live_scene(&Tale::Respond { how: 1 + random.below(4) as u8 });
        let _ = world.live_scene(&Tale::Protect { guard: random.below(3) as u8 });
    }
    if random.chance(1, 40) {
        let _ = world.live_scene(&Tale::Strike { stop: random.chance(1, 4) });
    }
}

#[test]
fn what_is_begun_changes_the_town_and_what_is_left_is_taken_by_somebody_else() {
    let mut world = played(61, Some("mayor"), 44);
    let home = world.state().elections.career.as_ref().unwrap().home.index();
    let before = world.state().society.towns[home].extra;
    let mut begun = 0;
    for _ in 0..900 {
        // Strength is not what is tested here.
        world.with_story(|_, stage| stage.governments.me.as_mut().unwrap().capital = 90_000);
        let now = story(&world).clone();
        if begun < 3
            && let Some(open) = now.openings.first()
        {
            let goal = sp_story::matters::goal(&open.goal).unwrap();
            let path = goal.paths.iter().max_by_key(|path| now.hope(path)).unwrap();
            begun += i32::from(world.live_scene(&Tale::Begin { goal: goal.id.clone(), path: path.id.clone() }).is_ok());
        }
        for one in now.matters.iter().filter(|one| one.state == 0 && one.still > 0) {
            world.live_scene(&Tale::Push { goal: one.goal.clone(), how: 1 }).unwrap();
        }
        world.advance();
        world.forget_events();
    }
    let now = story(&world);
    let of = |state: u8| now.matters.iter().filter(|one| one.state == state).count();
    assert!(of(1) >= 2, "finished: {:?}", now.matters);
    assert!(of(4) >= 1, "nobody took what was left: {:?}", now.matters);
    let after = world.state().society.towns[home].extra;
    assert!(after.iter().zip(before).any(|(after, before)| *after >= before + 5), "{before:?} {after:?}");
}

#[test]
fn a_door_opens_for_who_has_a_name() {
    let mut world = played(62, Some("councillor"), 40);
    world.advance();
    let boss = story(&world).bond("boss").unwrap().person;
    assert_eq!(world.live_scene(&Tale::Knock { person: boss.0, way: 6 }), Err(Refusal::NotNow), "nothing is known yet");
    let head = story(&world).bond("head").unwrap().person;
    world.live_scene(&Tale::Knock { person: head.0, way: 0 }).unwrap();
    assert_eq!(world.live_scene(&Tale::Knock { person: head.0, way: 1 }), Err(Refusal::Already));
    // The same door, for somebody the head already likes.
    let near = |world: &mut World, trust: i16| {
        world.with_story(|story, _| {
            let bond = story.as_mut().unwrap().circle.iter_mut().find(|bond| bond.key == "head").unwrap();
            (bond.trust, bond.respect) = (trust, trust);
        });
    };
    let mut states = Vec::new();
    for trust in [-60, 90] {
        let mut copy = World::restore(DATA.0.clone(), DATA.1, &world.snapshot()).unwrap();
        near(&mut copy, trust);
        for _ in 0..26 {
            copy.advance();
        }
        states.push(story(&copy).knocks[0].state);
    }
    assert_eq!(states, [3, 1]);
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
            work_a_little(&mut world, &mut random);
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
        // Meetings the player asked for are not repeated by the book.
        times.retain(|scene, _| {
            !["audience", "talk", "meeting", "write", "letter"].iter().any(|own| scene.starts_with(own))
        });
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

#[test]
fn others_have_plans_and_a_plot_ends_by_who_was_in_it() {
    let mut world = played(71, Some("councillor"), 40);
    let mut stopped = false;
    for _ in 0..1_500 {
        world.advance();
        world.forget_events();
        let now = story(&world).clone();
        // Whoever reads the clues can stop a plan before it strikes.
        if let Some(plan) =
            now.plans.iter().find(|one| one.state == 0 && one.clue >= 2 && one.against_player()).filter(|_| !stopped)
        {
            world.live_scene(&Tale::Confront { person: plan.who.0 }).unwrap();
            let after = story(&world).plans.iter().find(|one| one.who == plan.who && one.since == plan.since).unwrap();
            assert_eq!(after.state, 2);
            stopped = true;
        }
    }
    let plans = &story(&world).plans;
    assert!(stopped, "nobody left a clue in four years: {plans:?}");
    assert!(plans.iter().filter(|one| one.state == 1).count() >= 3, "{plans:?}");
    assert!(world.verify().is_empty());

    let ends = |trust: i16| {
        let mut world = played(72, Some("head"), 50);
        world.advance();
        let of = |world: &World, key: &str| story(world).bond(key).unwrap().person.0;
        let (rival, chief, aide) = (of(&world, "rival"), of(&world, "chief"), of(&world, "aide"));
        world.with_story(|story, _| {
            for bond in &mut story.as_mut().unwrap().circle {
                if bond.key == "chief" || bond.key == "aide" {
                    (bond.trust, bond.wants, bond.hides) = (trust, 0, 0);
                }
            }
        });
        world.live_scene(&Tale::Plot { target: rival, through: 0, with: vec![chief, aide] }).unwrap();
        for _ in 0..45 {
            world.advance();
        }
        let _ = world.live_scene(&Tale::Strike { stop: false });
        story(&world).plots[0].state
    };
    assert_eq!((ends(95), ends(0)), (1, 2), "good company wins, and strangers do not");
}

#[test]
fn what_was_hidden_comes_up_and_the_answer_decides_how_it_ends() {
    // The same line, crossed by three people who answer in three ways.
    let ends = |how: Option<u8>| {
        let mut world = played(91, Some("head"), 50);
        world.advance();
        world.with_story(|story, stage| {
            let day = stage.world.day.plus_days(-900);
            let story = story.as_mut().unwrap();
            story.since = day;
            story.marks.insert(0, sp_story::Mark { name: "burned-proof".into(), day });
            story.marks.sort_by(|a, b| a.name.cmp(&b.name));
        });
        for _ in 0..1_150 {
            world.advance();
            world.forget_events();
            if let Some(how) = how
                && story(&world).scandals.iter().any(|one| one.step < 4 && one.answer == 0)
            {
                world.live_scene(&Tale::Respond { how }).unwrap();
            }
        }
        assert!(world.verify().is_empty());
        story(&world).scandals.first().map(|one| (one.step, one.end))
    };
    let (truth, lie) = (ends(Some(1)).expect("it came up"), ends(Some(2)).expect("it came up"));
    assert_eq!((truth.0, lie.0), (4, 4), "every scandal ends");
    assert!(truth.1 < lie.1, "the truth costs less: {truth:?} {lie:?}");
}
