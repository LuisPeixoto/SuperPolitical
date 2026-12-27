//! What the screens of people and of processes show. What the player does not know is never sent: neither the number, nor that it exists.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{PersonId, Random, Seed};
use sp_engine::World;
use sp_story::access::way;
use sp_story::book::{Effect, GROUPS, Texts, book};
use sp_story::circle::{SECRETS, WANTS};
use sp_story::matters::{Goal, goal};
use sp_story::{Bond, Story, access};

use crate::people::card;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct OfPerson {
    id: u32,
}

#[derive(Default, Deserialize)]
pub struct Exact {
    /// The player asked to see every number.
    #[serde(default)]
    exact: bool,
}

#[derive(Deserialize)]
pub struct OfCountry {
    country: u32,
}

#[derive(Deserialize)]
pub struct Speech {
    theme: u8,
    promise: u8,
    enemy: u8,
    tone: u8,
}

fn words(texts: &Texts) -> Value {
    json!({ "pt": texts.pt, "en": texts.en })
}

/// What somebody lets be seen of what they feel. Who is used to it smiles while lying, until the player knows them better.
fn seen(world: &World, bond: &Bond) -> i64 {
    // Whoever is afraid says that everything is fine. The higher the player is, the more people do.
    if bond.fear > 25 && bond.known < 3 {
        return i64::from(bond.trust.max(30));
    }
    let honest = world.state().people.traits(world.geography(), world.seed(), bond.person).nature[1];
    let trust = i64::from(bond.trust);
    if bond.known < 2 && honest < 50 && trust < 0 { 18 - trust / 6 } else { trust }
}

/// A person of the circle, with what is known of them and nothing else.
pub(crate) fn bond_json(world: &World, story: &Story, bond: &Bond, exact: bool) -> Value {
    let shown = seen(world, bond);
    // A better look is a narrower guess: the middle moves with who is looking, and never with the truth alone.
    let wide = [0, 34, 16, 6][usize::from(bond.known.min(3))];
    let mut random = Random::new(Seed::new(u64::from(bond.person.0)), 7, u32::from(bond.known), bond.seen);
    let off = if wide == 0 { 0 } else { i64::from(random.below(wide)) - i64::from(wide) / 2 };
    let band = (bond.known >= 2 || exact).then(|| {
        let (middle, half) =
            if exact { (i64::from(bond.trust), 0) } else { (i64::from(bond.trust) + off, i64::from(wide) / 2) };
        [(middle - half).clamp(-100, 100), (middle + half).clamp(-100, 100)]
    });
    let ties: Vec<Value> = story
        .ties
        .iter()
        .filter(|tie| tie.a == bond.person || tie.b == bond.person)
        .filter(|tie| tie.hidden == 0 || bond.known >= 2)
        .map(|tie| {
            let other = if tie.a == bond.person { tie.b } else { tie.a };
            json!({ "with": other.0, "close": tie.close, "hidden": tie.hidden > 0 })
        })
        .collect();
    json!({
        "person": card(world, bond.person), "key": bond.key, "known": bond.known,
        "title": bond.title.as_ref().map(|(pt, en)| json!({ "pt": pt, "en": en })),
        // Five steps, from who would hurt the player to who would take a bullet for them.
        "warmth": match shown { ..-45 => 0, -45..-12 => 1, -12..18 => 2, 18..52 => 3, _ => 4 },
        "band": band,
        "respect": (bond.known >= 1 || exact).then_some(bond.respect / 34),
        "afraid": bond.known >= 1 && bond.fear > 30,
        "owed": bond.owed,
        "says": (bond.known >= 1).then(|| WANTS[usize::from(bond.says)]),
        "wants": (bond.known >= 2).then(|| WANTS[usize::from(bond.wants)]),
        "hides": (bond.known >= 3).then(|| SECRETS[usize::from(bond.hides)]),
        "since": bond.since.days(), "seen": bond.seen.days(), "ties": ties,
        "lived": story.lived.iter().filter(|one| one.cast.iter().any(|(_, who)| *who == bond.person)).count(),
    })
}

impl Session {
    /// Everybody around the player.
    pub(crate) fn circle(&self, of: Exact) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(story) = world.state().story.as_ref() else { return Value::Null };
            let alive = |bond: &&Bond| world.state().people.is_alive(bond.person);
            json!({
                "people": story.circle.iter().filter(alive).map(|bond| bond_json(world, story, bond, of.exact)).collect::<Vec<_>>(),
                "groups": GROUPS.iter().zip(&story.groups).map(|(name, by)| json!({
                    // What a crowd thinks is heard on the street, in five steps.
                    "id": name, "mood": match by { ..-40 => 0, -40..-4 => 1, -4..=4 => 2, 5..=40 => 3, _ => 4 },
                    "value": of.exact.then_some(by),
                })).collect::<Vec<_>>(),
                "stances": story.stances.iter().map(|one| json!({ "topic": one.topic, "side": one.side, "day": one.day.days(), "turned": one.turned })).collect::<Vec<_>>(),
                "promises": story.promises.iter().rev().take(40).map(|one| json!({
                    "to": card(world, one.to), "text": { "pt": one.pt, "en": one.en }, "made": one.made.days(), "due": one.due.days(), "state": one.state,
                })).collect::<Vec<_>>(),
            })
        })
    }

    /// One person, with everything that was lived with them.
    pub(crate) fn bond(&self, of: OfPerson) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(story) = world.state().story.as_ref() else { return Value::Null };
            let Some(bond) = story.bond_of(PersonId(of.id)) else { return Value::Null };
            let mut told = bond_json(world, story, bond, false);
            let with = |one: &&sp_story::Lived| one.cast.iter().any(|(_, who)| *who == bond.person);
            told["scenes"] = story.lived.iter().rev().filter(with).take(24).map(|one| crate::story::lived(world, one)).collect();
            told["promises"] = story
                .promises
                .iter()
                .filter(|one| one.to == bond.person)
                .map(|one| json!({ "text": { "pt": one.pt, "en": one.en }, "made": one.made.days(), "due": one.due.days(), "state": one.state }))
                .collect();
            told
        })
    }

    /// Who is behind each door, how to be received and what each way costs.
    pub(crate) fn doors(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let (Some(story), Some(career)) = (state.story.as_ref(), state.elections.career.as_ref()) else { return Value::Null };
            let sight = world.sight();
            let doors = Story::doors(&sight, &state.offices, career.home);
            let mut far: Vec<(PersonId, u8)> = doors.iter().map(|door| (door.person, door.rank)).collect();
            for (key, rank) in [("boss", 2), ("donor", 2)] {
                far.extend(story.bond(key).filter(|bond| state.people.is_alive(bond.person)).map(|bond| (bond.person, rank)));
            }
            let strength = state.governments.me.as_ref().map_or(career.strength, |me| me.capital) / 1_000;
            json!({
                "rank": access::rank(state.governments.me.as_ref().map(|me| me.office.as_str())), "strength": strength,
                "doors": far.iter().filter_map(|&(person, rank)| {
                    let bond = story.bond_of(person)?;
                    let place = doors.iter().find(|door| door.person == person).map(|door| crate::places::name(world.geography(), door.place));
                    let last = story.knocks.iter().rev().find(|one| one.who == person);
                    let ways: Vec<Value> = (0..way::COUNT)
                        .filter(|&by| by != way::SECRET || (bond.known >= 3 && bond.hides > 0))
                        .filter(|&by| !(by == way::GODFATHER && bond.key == "boss") && !(by == way::DONOR && bond.key == "donor"))
                        .map(|by| json!({ "way": by, "hope": story.welcome(&sight, person, by).clamp(0, 60) * 100 / 60 }))
                        .collect();
                    Some(json!({
                        "bond": bond_json(world, story, bond, false), "rank": rank, "place": place, "ways": ways,
                        "last": last.map(|one| json!({ "way": one.way, "made": one.made.days(), "answer": one.answer.days(), "state": one.state })),
                    }))
                }).collect::<Vec<_>>(),
            })
        })
    }

    /// What can be begun, what goes on and what is over.
    pub(crate) fn matters(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let Some(story) = state.story.as_ref() else { return Value::Null };
            let paths = |goal: &'static Goal| {
                goal.paths
                    .iter()
                    .map(|path| {
                        json!({
                            "id": path.id, "title": words(&path.title), "text": words(&path.text), "days": path.days, "strength": path.strength,
                            "hope": story.hope(path), "steps": path.steps.iter().map(words).collect::<Vec<_>>(),
                            "likes": path.likes.iter().map(|(group, by)| json!({ "group": group, "by": by.signum() })).collect::<Vec<_>>(),
                            "keeper": story.bond(&path.keeper).map(|bond| json!({ "person": card(world, bond.person), "key": bond.key })),
                        })
                    })
                    .collect::<Vec<_>>()
            };
            let about = |goal: &'static Goal| {
                json!({ "id": goal.id, "title": words(&goal.title), "text": words(&goal.text), "wins": words(&goal.wins), "loses": words(&goal.loses), "service": goal.service })
            };
            let strength = state.governments.me.as_ref().map(|me| me.capital).or(state.elections.career.as_ref().map(|one| one.strength));
            json!({
                "strength": strength.unwrap_or(0) / 1_000, "hour": story.hour,
                "openings": story.openings.iter().filter_map(|one| {
                    let goal = goal(&one.goal)?;
                    Some(json!({ "goal": about(goal), "until": one.until.days(), "paths": paths(goal) }))
                }).collect::<Vec<_>>(),
                "matters": story.matters.iter().rev().take(30).filter_map(|one| {
                    let goal = goal(&one.goal)?;
                    let path = goal.path(&one.path)?;
                    let step = (usize::from(one.done) * path.steps.len() / 1_000).min(path.steps.len() - 1);
                    Some(json!({
                        "goal": about(goal), "path": words(&path.title), "steps": path.steps.iter().map(words).collect::<Vec<_>>(), "step": step,
                        "done": one.done, "still": one.still, "state": one.state, "since": one.since.days(), "ended": one.ended.map(sp_core::Date::days),
                        "keeper": card(world, one.keeper), "owes": story.bond_of(one.keeper).is_some_and(|bond| bond.owed >= 15),
                    }))
                }).collect::<Vec<_>>(),
            })
        })
    }

    /// What others are after, as far as it is known, and what the player is after with them.
    pub(crate) fn plots(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let Some(story) = state.story.as_ref() else { return Value::Null };
            let alive = |bond: &&Bond| state.people.is_alive(bond.person);
            let of = |person: PersonId| story.bond_of(person).map(|bond| bond_json(world, story, bond, false));
            // What nobody told the player is not here, not even that there is something to know.
            let plans = story.plans.iter().rev().filter(|one| one.clue > 0 || (one.state == 1 && one.against_player())).take(12);
            let plot = story.plots.iter().find(|one| one.state == 0);
            json!({
                "plans": plans.map(|one| json!({
                    "who": of(one.who), "clue": one.clue, "state": one.state, "since": one.since.days(),
                    // A rumour does not say what for.
                    "aim": (one.clue >= 2 || one.state == 1).then_some(one.aim), "step": (one.clue >= 2).then_some(one.step),
                })).collect::<Vec<_>>(),
                "habits": story.habits,
                "plot": plot.map(|one| json!({
                    "target": of(one.target), "through": one.through, "ready": one.ready, "since": one.since.days(), "odds": story.odds(one),
                    // How much the target heard is only felt, in three steps.
                    "heard": match one.heard { ..20 => 0, 20..55 => 1, _ => 2 },
                    "partners": one.partners.iter().map(|&who| json!({ "who": of(who), "help": story.help(who, one.target) })).collect::<Vec<_>>(),
                })),
                "past": story.plots.iter().rev().filter(|one| one.state != 0).take(6).map(|one| json!({ "target": of(one.target), "state": one.state, "since": one.since.days() })).collect::<Vec<_>>(),
                "people": story.circle.iter().filter(alive).map(|bond| json!({
                    "bond": bond_json(world, story, bond, false),
                    "help": story.circle.iter().filter(|other| other.person != bond.person).map(|other| json!([other.person.0, story.help(bond.person, other.person)])).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
                "party": { "mine": story.party.mine, "boss": story.party.boss, "rival": story.party.rival, "convention": story.party.convention.days(), "runs": story.has("runs-party") },
            })
        })
    }

    /// The life of the player in public: what is said about them, how they are, the season of their office, and what a speech can be made of.
    pub(crate) fn public(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let Some(story) = state.story.as_ref() else { return Value::Null };
            let today = world.today();
            let scandal = |one: &sp_story::Scandal| {
                json!({
                    "line": one.line, "step": one.step, "since": one.since.days(), "next": one.next.days(), "answer": one.answer, "end": one.end,
                    // How hot it is can be felt in five steps, and nobody has the number.
                    "heat": one.heat / 21,
                    "versions": one.versions.iter().filter_map(|&(who, says)| Some(json!({ "who": bond_json(world, story, story.bond_of(who)?, false), "says": says }))).collect::<Vec<_>>(),
                })
            };
            json!({
                "scandals": story.scandals.iter().rev().map(scandal).collect::<Vec<_>>(),
                // A body says how it is with words. Whoever wants the number asks a doctor.
                "health": match story.body.health { ..320 => 0, 320..560 => 1, 560..760 => 2, _ => 3 },
                "ill": story.body.ill, "guard": story.body.guard,
                "threat": match story.body.threat { ..12 => 0, 12..30 => 1, 30..55 => 2, _ => 3 },
                "tired": story.inner.tired, "peace": story.inner.peace, "tension": story.tension,
                "season": story.season.as_ref().map(|one| {
                    // The curve of the season is made of what was lived in it, and of how much each thing pulled.
                    let since = story.lived.iter().filter(|lived| lived.day >= one.since);
                    let pull = |lived: &sp_story::Lived| book().scene(&lived.scene).map_or(0, |scene| scene.pull);
                    let points: Vec<Value> = since.map(|lived| json!({ "day": lived.day.days(), "pull": pull(lived), "title": crate::story::lived(world, lived)["title"] })).collect();
                    json!({ "office": one.office, "since": one.since.days(), "act": one.act, "points": points[points.len().saturating_sub(60)..] })
                }),
                "speech": story.spoke.map_or(0, |last| (12 - (today.days() - last.days())).max(0)), "hour": story.hour,
            })
        })
    }

    /// What each group would hear in each part of a speech. Who writes it knows who usually likes what.
    pub(crate) fn rehearse(&self, of: Speech) -> Result<Value> {
        let words = sp_story::Words { theme: of.theme, promise: of.promise, enemy: of.enemy, tone: of.tone };
        if !words.fits() {
            return Err("There is no such speech.".into());
        }
        let parts = words.heard();
        Ok(json!(parts.map(|part| {
            GROUPS
                .iter()
                .zip(part)
                .map(|(group, by)| json!({ "group": group, "by": by.signum() * (by.abs() + 2) / 3 }))
                .collect::<Vec<_>>()
        })))
    }

    /// What a country remembers and what it accepts.
    pub(crate) fn ages(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(age) = world.state().ages.nations.get(of.country as usize) else { return Value::Null };
            let mut dates = age.dates.clone();
            dates.sort_by_key(|one| std::cmp::Reverse(one.weight.abs()));
            json!({
                "customs": sp_ages::CUSTOMS.iter().zip(&age.customs).map(|(name, by)| json!({ "id": name, "at": by })).collect::<Vec<_>>(),
                "dates": dates.iter().map(|one| json!({ "kind": one.kind as u16, "day": one.day.days(), "event": one.event.0, "weight": one.weight })).collect::<Vec<_>>(),
            })
        })
    }

    /// The decisions that came back: what was done, what it called, and the lines that were crossed on the way.
    pub(crate) fn account(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let Some(story) = world.state().story.as_ref() else { return Value::Null };
            let calls = |from: &sp_story::Lived, to: &str| {
                let scene = book().scene(&from.scene);
                scene.is_some_and(|scene| {
                    from.path.iter().any(|(beat, at)| {
                        let choice = scene.beats.get(beat).and_then(|beat| beat.choices.get(usize::from(*at)));
                        choice.is_some_and(|one| {
                            one.effects
                                .iter()
                                .any(|effect| matches!(effect, Effect::Later { scene, .. } if scene == to))
                        })
                    })
                })
            };
            let mut used = vec![false; story.lived.len()];
            let mut chains = Vec::new();
            for last in (0..story.lived.len()).rev() {
                if used[last] {
                    continue;
                }
                let mut chain = vec![last];
                while let Some(before) = (0..chain[chain.len() - 1])
                    .rev()
                    .find(|&at| calls(&story.lived[at], &story.lived[chain[chain.len() - 1]].scene))
                {
                    chain.push(before);
                    used[before] = true;
                }
                if chain.len() > 1 {
                    chain.reverse();
                    chains
                        .push(chain.iter().map(|&at| crate::story::lived(world, &story.lived[at])).collect::<Vec<_>>());
                }
                if chains.len() >= 12 {
                    break;
                }
            }
            let lines: Vec<Value> = story
                .marks
                .iter()
                .filter(|mark| sp_story::book::lines().contains(mark.name.as_str()))
                .map(|mark| json!({ "line": mark.name, "day": mark.day.days() }))
                .collect();
            json!({ "chains": chains, "lines": lines })
        })
    }

    /// What is heard on the street today by who walks there without being seen.
    pub(crate) fn street(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let (Some(story), Some(career)) = (state.story.as_ref(), state.elections.career.as_ref()) else { return Value::Null };
            let home = career.home;
            let town = &state.society.towns[home.index()];
            let fame = state.governments.me.as_ref().map_or(i64::from(career.town), |me| me.fame);
            let country = world.geography().country_of(home);
            let mut random = Random::new(world.seed(), 903, home.0, world.today());
            // What hurts the most is what is talked about the most.
            let mut services: Vec<(usize, i64)> = town.offer.iter().map(|&offer| i64::from(offer)).enumerate().collect();
            services.sort_by_key(|&(_, offer)| offer);
            let broke = story.promises.iter().rev().find(|one| one.state == 2);
            let kept = story.promises.iter().rev().find(|one| one.state == 1);
            let done = story.matters.iter().rev().find(|one| one.state == 1);
            let mut topics: Vec<Value> = vec![
                json!({ "about": "service", "which": services[0].0 }),
                json!({ "about": "service", "which": services[1].0 }),
                json!({ "about": "you", "mood": match fame { ..150 => 0, 150..350 => 1, 350..550 => 2, _ => 3 } }),
            ];
            topics.extend(broke.map(|one| json!({ "about": "broke", "text": { "pt": one.pt, "en": one.en } })));
            topics.extend(kept.map(|one| json!({ "about": "kept", "text": { "pt": one.pt, "en": one.en } })));
            topics.extend(done.and_then(|one| goal(&one.goal)).map(|goal| json!({ "about": "done", "text": words(&goal.title) })));
            topics.push(json!({ "about": "price" }));
            topics.push(json!({ "about": "life" }));
            let voices: Vec<Value> = topics
                .into_iter()
                .take(6)
                .enumerate()
                .map(|(at, mut topic)| {
                    let one = crate::people::passerby(world, country, random.below(1 << 30));
                    topic["who"] = one;
                    topic["turn"] = json!(random.below(3) as usize + at % 2);
                    topic
                })
                .collect();
            let known: Vec<Value> = story
                .circle
                .iter()
                .filter(|bond| bond.title.is_some() && state.people.is_alive(bond.person))
                .map(|bond| json!({ "bond": bond_json(world, story, bond, false) }))
                .collect();
            json!({ "voices": voices, "known": known, "town": crate::places::name(world.geography(), sp_core::Place::Municipality(home)), "content": town.content, "hour": story.hour })
        })
    }
}
