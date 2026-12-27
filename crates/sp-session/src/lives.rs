//! What the screens about people show: family, work, what is known of somebody, the end of a life, and the free world.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{Date, EventId, ONE, PersonId, Place, ratio, scale};
use sp_economy::{Area, Product};
use sp_engine::sandbox::Tool;
use sp_engine::{Series, World};
use sp_lives::work::{Before, Job, Post, employer};
use sp_lives::{Deed, Past, work_rules};

use crate::economy::{Months, OfCountry, alive, money_of};
use crate::figures::{dollars, percent};
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

pub fn rules() -> Value {
    json!(work_rules())
}

fn place(world: &World, place: Place) -> Value {
    name(world.geography(), place)
}

fn post(world: &World, one: &Post, months: &Months<'_>) -> Value {
    let company = (one.employer == employer::COMPANY)
        .then(|| {
            world
                .state()
                .companies
                .list
                .get(one.which as usize)
                .map(|company| crate::economy::company(world, one.which, company))
        })
        .flatten();
    json!({ "profession": one.profession, "level": one.level, "employer": one.employer, "company": company, "bloc": (one.employer == employer::WORLD).then_some(one.which),
        "place": place(world, one.place), "pay": months.here(one.pay / 12) })
}

fn job(world: &World, one: &Job, months: &Months<'_>) -> Value {
    json!({ "post": post(world, &one.post, months), "since": one.since.days(), "record": one.record, "raised": one.raised.days(),
        "raise": one.post.employer != employer::OWN && one.asked.unwrap_or(one.since).plus_days(330) <= world.today() })
}

fn before(world: &World, one: &Before, months: &Months<'_>) -> Value {
    json!({ "post": post(world, &one.post, months), "from": one.from.days(), "to": one.to.days(), "how": one.how })
}

/// Somebody of a family, with what they do now.
fn relative(world: &World, person: PersonId, kind: &str) -> Value {
    let state = world.state();
    let traits = state.people.traits(world.geography(), world.seed(), person);
    let age = state.people.age(person, world.today());
    let country = state.people.country(person);
    let leads =
        state.governments.nations[country.index()].parliament.parties.iter().any(|party| party.leader == Some(person));
    json!({ "person": card(world, person), "kind": kind, "profession": (age >= 18).then_some(traits.profession), "leads": leads,
        "office": state.offices.post(world.geography(), person).map(|at| place(world, at)), "ambition": traits.nature[0] })
}

/// The family of somebody of the record, the closest first.
pub fn family(world: &World, person: PersonId) -> Value {
    let lives = &world.state().lives;
    let mut all: Vec<Value> = Vec::new();
    if let Some(kin) = lives.kin(person) {
        all.extend(kin.partner.map(|partner| relative(world, partner, "partner")));
        all.extend(kin.children.iter().map(|&child| relative(world, child, "child")));
        all.extend(kin.parents.iter().map(|&parent| relative(world, parent, "parent")));
    }
    if let Some(parents) = world.state().people.parents(person) {
        all.extend(parents.iter().map(|&parent| relative(world, parent, "parent")));
        let kin = lives.kin(parents[0]);
        all.extend(
            kin.iter()
                .flat_map(|kin| &kin.children)
                .filter(|&&child| child != person)
                .map(|&child| relative(world, child, "sibling")),
        );
    }
    json!(all)
}

/// What the player knows and can do about somebody, for the dossier.
pub fn known(world: &World, person: PersonId) -> Value {
    let state = world.state();
    let (view, governments, lives) = (world.view(), &state.governments, &state.lives);
    let me = state.elections.career.as_ref().map(|career| career.person);
    let facts: Vec<Value> = lives
        .facts(&view, governments, person)
        .into_iter()
        .map(|fact| json!({ "kind": fact.kind, "about": fact.about.map(|one| card(world, one)), "value": fact.value, "sure": fact.sure }))
        .collect();
    // Who is around them, by what both remember. The player sees only what was seen.
    let seen = lives.known(&view, governments, person);
    let mut around: Vec<(PersonId, i64, u8)> = Vec::new();
    for recall in lives.recalls.of(person).iter().filter(|recall| recall.why != sp_lives::memory::why::FAMILY) {
        let feeling = lives.recalls.feeling(person, recall.about);
        if !around.iter().any(|(one, ..)| *one == recall.about)
            && (feeling.abs() * 2 + seen > 60 || Some(recall.about) == me)
        {
            around.push((recall.about, feeling, recall.why));
        }
    }
    around.sort_by_key(|&(one, feeling, _)| (std::cmp::Reverse(feeling.abs()), one));
    let dossier = lives.dossier(person);
    json!({
        "facts": facts, "seen": seen, "followed": dossier.is_some_and(|one| one.followed),
        "around": around.into_iter().take(6).map(|(one, feeling, why)| json!({ "person": card(world, one), "feeling": feeling, "why": why })).collect::<Vec<_>>(),
        "feeling": me.map(|me| lives.recalls.feeling(person, me)), "can": me.is_some_and(|me| me != person && state.people.is_alive(me)) && state.people.is_alive(person),
    })
}

fn past(world: &World, one: &Past) -> Value {
    let country = world.state().people.country(one.person);
    let months = Months::new(world, country);
    json!({
        "person": card(world, one.person), "country": place(world, Place::Country(country)), "how": one.how, "day": one.day.days(), "from": one.from.days(), "birth": world.state().people.birth(one.person).days(),
        "score": one.score, "title": one.title, "poverty": one.poverty.map(percent), "hunger": one.hunger.map(percent), "each": one.each.map(|each| months.here(each)),
        "richer": percent(ratio(one.each[1], one.each[0].max(1)) - ONE), "laws": one.laws, "votes": one.votes, "years": one.years, "event": one.event.0,
    })
}

/// Changes that go together: all of them happen, or none.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    country: u32,
    tools: Vec<Tool>,
}

const MOST: usize = 24;

/// Makes every change, or says why one of them cannot be made. The world is only good to go on when all were.
fn change_all(world: &mut World, tools: &[Tool]) -> std::result::Result<Option<EventId>, sp_government::Refusal> {
    let mut last = None;
    for tool in tools {
        last = Some(world.shape(tool)?);
    }
    Ok(last)
}

impl Session {
    /// The life of the player around politics: family, energy, goals and the families that weigh in their country.
    pub(crate) fn life(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let career = state.elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let person = career.person;
            let country = career.country(world.geography());
            let months = Months::new(world, country);
            let traits = state.people.traits(world.geography(), world.seed(), person);
            let social = world.social(country, world.geography().municipalities_of(country));
            let won = |seats: &[u8]| career.held.iter().any(|held| held.won && seats.contains(&held.seat));
            let known = career.known(world.geography(), Place::Country(country), &state.elections.weights(&world.view(), country));
            // How far each goal of the character is, from 0 to 100, by what happened in this game.
            let goal = |goal: u8| -> i64 {
                match goal {
                    0 => if won(&[0]) { 100 } else if won(&[2, 5]) { 60 } else if won(&[3, 4, 6]) { 35 } else { known / 12 },
                    1 => i64::from(state.lives.work.as_ref().map_or(0, |work| work.name as u32)) / 10,
                    2 => (100 - social.poverty / 5_000).clamp(0, 100),
                    3 => scale(career.savings.max(0), 100, (months.nation().average_wage() * 30).max(1)).min(100),
                    4 => known / 10,
                    5 => state.lives.kin(person).map_or(0, |kin| kin.close),
                    6 => (i64::from(state.governments.nations[country.index()].laws.len() as u32) * 6).min(100),
                    _ => career.held.iter().filter(|held| held.won).count() as i64 * 20,
                }
                .clamp(0, 100)
            };
            let view = world.view();
            let clans = state.lives.clans(&view, &state.governments, &state.companies, country);
            let kin = state.lives.kin(person);
            Ok(json!({
                "person": card(world, person), "country": country.0, "coin": money_of(world, country)["code"], "family": family(world, person), "close": kin.map(|kin| kin.close), "single": kin.is_none_or(|kin| kin.partner.is_none()),
                "energy": state.lives.work.as_ref().map(|work| work.energy), "goals": traits.goals.iter().map(|&one| json!({ "goal": one, "done": goal(one) })).collect::<Vec<_>>(),
                "clans": clans.iter().take(6).map(|clan| json!({ "root": card(world, clan.root), "people": clan.people.iter().take(6).map(|&one| card(world, one)).collect::<Vec<_>>(), "count": clan.people.len(), "weight": clan.weight })).collect::<Vec<_>>(),
                "savings": months.here(career.savings), "waiting": state.lives.waiting, "since": state.lives.since.map(Date::days),
                "office": state.governments.me.as_ref().map(|me| json!({ "days": world.today().days() - me.since.days(), "capital": me.capital / 1000 })),
                "past": state.lives.past.iter().map(|one| past(world, one)).collect::<Vec<_>>(),
            }))
        })?
    }

    /// Work: the job, the openings, the interview, the exam and what was done before.
    pub(crate) fn work(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let career = state.elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let country = career.country(world.geography());
            let months = Months::new(world, country);
            let work = state.lives.work.as_ref().ok_or("Nobody plays in this world.")?;
            let traits = state.people.traits(world.geography(), world.seed(), career.person);
            let wage = months.nation().average_wage();
            let opening = |one: &sp_lives::work::Opening| {
                json!({ "number": one.number, "post": post(world, &one.post, &months), "until": one.until.days(),
                    "chance": work.chance_of(&traits, one), "invited": one.invited })
            };
            let governs = state.governments.me.as_ref().is_some_and(|me| me.governs(sp_government::rules()));
            Ok(json!({
                "person": card(world, career.person), "coin": money_of(world, country)["code"], "profession": work.profession, "reach": work.reach(), "name": work.name as f64 / 10.0, "contacts": work.contacts, "energy": work.energy,
                "job": work.job.as_ref().map(|one| job(world, one, &months)), "past": work.past.iter().rev().map(|one| before(world, one, &months)).collect::<Vec<_>>(),
                "openings": work.openings.iter().map(opening).collect::<Vec<_>>(),
                "interview": work.interview.as_ref().map(|one| json!({ "opening": opening(&one.opening), "day": one.day.days(), "question": one.question, "with": card(world, one.with) })),
                "exam": work.exam.as_ref().map(|one| json!({ "profession": one.profession, "day": one.day.days(), "places": one.places, "people": one.people, "entered": one.entered })),
                "hours": work.hours, "ready": work.ready as f64 / 10.0, "course": work.course.map(|(course, left)| json!({ "course": course, "left": left })),
                "courseCost": work_rules().courses.iter().map(|one| months.here(sp_core::part(wage, one.months * 14_000))).collect::<Vec<_>>(), "degree": traits.degree,
                "businessCost": months.here(wage * 2), "savings": months.here(career.savings), "governs": governs, "away": work.away.map(Date::days), "wage": months.here(wage / 12),
                "salary": work.job.as_ref().map(|one| months.here(one.post.pay / 12)).or_else(|| state.governments.me.as_ref().map(|_| months.here(wage / 12 * 5))),
            }))
        })?
    }

    /// How history remembers the player, and who can go on.
    pub(crate) fn legacy(&self) -> Result<Value> {
        let play = self.play()?;
        let value = play.look(|world| {
            let state = world.state();
            let last = state.lives.past.last().copied();
            let Some(last) = last else { return json!({ "waiting": false, "past": null, "next": [] }) };
            let next = if state.lives.waiting { state.lives.successors(&world.view(), &state.governments, last.person) } else { Vec::new() };
            let mut next = next;
            next.extend(world.others().into_iter().filter(|(one, _)| !next.iter().any(|(other, _)| other == one)).collect::<Vec<_>>());
            let career = state.elections.career.as_ref();
            let country = state.people.country(last.person);
            let months = Months::new(world, country);
            json!({
                "waiting": state.lives.waiting, "past": past(world, &last), "coin": money_of(world, country)["code"],
                "next": next.into_iter().map(|(person, kind)| {
                    let mut one = relative(world, person, ["child", "partner", "ally", "rival", "aide"][usize::from(kind)]);
                    let traits = state.people.traits(world.geography(), world.seed(), person);
                    one["inherits"] = json!({ "savings": (kind < 2).then(|| months.here(career.map_or(0, |career| career.savings.max(0)) * 85 / 100)), "name": if kind < 2 { 62 } else { 38 } });
                    one["feeling"] = json!(state.lives.recalls.feeling(person, last.person));
                    one["skills"] = json!(traits.skills);
                    one
                }).collect::<Vec<_>>(),
            })
        })?;
        let Some(person) = value["past"]["person"]["id"].as_u64() else { return Ok(value) };
        let person = PersonId(person as u32);
        let life = play.latest(80, |_, event| event.people.contains(&person), |game| game.events_of(person, 80))?;
        let mut value = value;
        value["life"] = play.look(|world| {
            json!(life.iter().map(|(id, event)| crate::record::describe(world, *id, event)).collect::<Vec<_>>())
        })?;
        Ok(value)
    }

    pub(crate) fn live_on(&self, arguments: &Value) -> Result<Value> {
        let deed: Deed = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.live_on(&deed))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }

    /// A country with everything a free world lets the player move.
    pub(crate) fn free(&self, of: OfCountry) -> Result<Value> {
        let play = self.play()?;
        let undo = play.can_undo();
        play.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let changes = state.free.ok_or("This world is not a free one.")?;
            let months = Months::new(world, country);
            let nation = months.nation();
            let posture = &state.affairs.postures[country.index()];
            let product = scale(nation.year(), ONE, nation.worth.max(1));
            let head = state.offices.holder(world.geography(), Place::Country(country)).map(|(person, ..)| person);
            let leaders: Vec<Value> = state.governments.nations[country.index()]
                .parliament
                .parties
                .iter()
                .filter_map(|party| party.leader.map(|leader| (leader, party.kind)))
                .filter(|(leader, _)| state.offices.post(world.geography(), *leader).is_none() && state.people.is_alive(*leader))
                .map(|(leader, party)| json!({ "person": card(world, leader), "party": party }))
                .collect();
            Ok(json!({
                "place": place(world, Place::Country(country)), "changes": changes, "undo": undo, "created": dollars(state.economy.created), "people": nation.people, "product": dollars(product),
                "inflation": percent(nation.inflation()), "idle": percent(nation.idle()), "drought": nation.drought, "approval": percent(state.society.climates[country.index()].approval),
                "forces": posture.forces.all(), "regime": posture.regime, "votes": world.geography().country(country).offices.head.vote.is_some() || world.geography().country(country).offices.legislature.vote.is_some(),
                "blocs": state.affairs.blocs.iter().filter(|bloc| bloc.members.binary_search(&country).is_ok()).map(|bloc| bloc.number).collect::<Vec<_>>(), "head": head.map(|head| card(world, head)), "leaders": leaders,
                "prices": state.economy.trade.prices.map(percent), "defence": percent(ratio(nation.areas[Area::Defence.index()], nation.year().max(1))),
                "conflicts": state.affairs.conflicts.iter().filter(|one| one.is_open()).map(|one| json!({ "number": one.number, "kind": one.kind, "place": place(world, Place::Country(one.place)) })).collect::<Vec<_>>(),
                "products": Product::COUNT, "regions": world.geography().regions_of(country).map(|region| place(world, Place::Region(sp_core::RegionId::from_index(region)))).collect::<Vec<_>>(),
            }))
        })?
    }

    pub(crate) fn shape(&self, of: &Changes) -> Result<Value> {
        if of.tools.is_empty() || of.tools.len() > MOST {
            return Err("There is nothing to change, or too much at once.".into());
        }
        let play = self.play()?;
        let done = play.change(|world| {
            let before = world.twin();
            let done = change_all(world, &of.tools);
            match done {
                Ok(event) => Ok((before, event)),
                Err(why) => {
                    *world = before;
                    Err(why)
                }
            }
        })?;
        Ok(match done {
            Ok((before, event)) => {
                play.keep(before);
                json!({ "event": event.map(|event| event.0) })
            }
            Err(why) => json!({ "refused": why }),
        })
    }

    /// Takes the last change back, if no day passed since.
    pub(crate) fn undo(&self) -> Result<Value> {
        Ok(json!({ "undone": self.play()?.undo()? }))
    }

    /// Lives two years with a change and without it, and says what is different.
    pub(crate) fn foresee(&self, of: &Changes) -> Result<Value> {
        const DAYS: u32 = 730;
        if of.tools.len() > MOST {
            return Err("There is too much to change at once.".into());
        }
        let play = self.play()?;
        let (country, mut worlds) =
            play.look(|world| alive(world, of.country).map(|country| (country, [world.twin(), world.twin()])))??;
        if let Err(why) = change_all(&mut worlds[1], &of.tools) {
            return Ok(json!({ "refused": why }));
        }
        for world in &mut worlds {
            for _ in 0..DAYS {
                world.advance();
            }
            world.forget_events();
        }
        let value = |world: &World, series: Series| world.state().statistics.ago(series, country, 0);
        let percent_of =
            |series: Series| percent(ratio(value(&worlds[1], series), value(&worlds[0], series).max(1)) - ONE);
        let points = |series: Series| percent(value(&worlds[1], series) - value(&worlds[0], series));
        let left = |world: &World| world.state().society.climates[country.index()].crossed[3] as i64;
        let food = |world: &World| world.state().economy.trade.prices[Product::Food.index()];
        Ok(json!({
            "years": DAYS / 365, "product": percent_of(Series::Product), "inflation": points(Series::Inflation), "poverty": points(Series::Poverty), "approval": points(Series::Approval),
            "left": left(&worlds[1]) - left(&worlds[0]), "food": percent(ratio(food(&worlds[1]), food(&worlds[0]).max(1)) - ONE),
        }))
    }
}
