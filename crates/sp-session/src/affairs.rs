//! What the screens of diplomacy, defence and energy show: relations, tables, organizations, forces, conflicts and what is under the ground.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, EventId, MunicipalityId, ONE, Place, RegionId, part, ratio, scale};
use sp_economy::{Area, Product};
use sp_engine::World;
use sp_geopolitics::brief::Brief;
use sp_geopolitics::conflicts::has_fronts;
use sp_geopolitics::rules::{MotionKind, RESOURCES, SOURCES, world_rules};
use sp_geopolitics::state::{Conflict, Dispute, Motion, Table, phase, regime};
use sp_geopolitics::ties::{flag, pair};
use sp_geopolitics::{Affairs, Move, blocs, diplomacy, forces, step};

use crate::economy::{Months, OfCountry, alive, money_of};
use crate::figures::{dollars, percent};
use crate::people::card;
use crate::places::name;
use crate::record::describe;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct Pair {
    country: u32,
    other: u32,
}

#[derive(Deserialize)]
pub struct BlocOf {
    country: u32,
    bloc: u8,
    motion: Option<u32>,
}

#[derive(Deserialize)]
pub struct NumberOf {
    country: u32,
    number: Option<u32>,
}

pub fn rules() -> Value {
    let mut rules = json!(world_rules());
    // Who was a member on the first day is read from the game, not from here.
    if let Some(list) = rules["organizations"].as_array_mut() {
        for one in list {
            if let Some(one) = one.as_object_mut() {
                one.remove("members");
                one.remove("except");
            }
        }
    }
    rules
}

fn affairs(world: &World) -> &Affairs {
    &world.state().affairs
}

fn briefs(world: &World) -> Vec<Brief> {
    affairs(world).briefs(&world.view(), &world.state().governments)
}

fn country(world: &World, id: CountryId) -> Value {
    name(world.geography(), Place::Country(id))
}

fn region(world: &World, id: u32) -> Value {
    name(world.geography(), Place::Region(RegionId(id)))
}

fn head(world: &World, id: CountryId) -> Value {
    world
        .state()
        .offices
        .holder(world.geography(), Place::Country(id))
        .map_or(Value::Null, |(person, ..)| card(world, person))
}

/// Who answers for a part of a government: foreign affairs or defence.
fn minister(world: &World, id: CountryId, body: &str) -> Value {
    let number = sp_government::rules().bodies.iter().find(|one| one.id == body).map(|one| one.number);
    world.state().governments.nations[id.index()].ministries.iter().find(|post| Some(post.body) == number).map_or(Value::Null, |post| {
        json!({ "person": card(world, post.minister), "loyalty": post.loyalty, "skill": post.skill, "party": post.party })
    })
}

/// The largest place of a region or of a town, where a pin goes, in degrees.
fn point(world: &World, towns: std::ops::Range<usize>) -> Value {
    let places = &world.geography().localities;
    towns
        .flat_map(|town| world.geography().localities_of(MunicipalityId::from_index(town)))
        .max_by_key(|&place| (places.populations[place], std::cmp::Reverse(place)))
        .map_or(Value::Null, |place| {
            json!([f64::from(places.longitudes[place]) / 1e5, f64::from(places.latitudes[place]) / 1e5])
        })
}

fn region_point(world: &World, id: u32) -> Value {
    point(world, world.geography().municipalities_of_region(RegionId(id)))
}

/// Where a country stands to another one: 0 at war, 1 broken or punished, 2 tense, 3 neutral, 4 partner, 5 ally.
fn standing(affairs: &Affairs, a: CountryId, b: CountryId) -> u8 {
    let trust = affairs.ties.trust(a, b);
    let promised = affairs.between(a, b).any(|treaty| treaty.clause("defend")) || affairs.sworn(a).any(|id| id == b);
    if affairs.ties.is(a, b, flag::WAR) {
        0
    } else if affairs.ties.is(a, b, flag::HARSH) {
        1
    } else if promised && trust > 440 {
        5
    } else if trust < 370 || affairs.ties.tension[pair(a, b)] > 480 {
        2
    } else if trust >= 545 || affairs.between(a, b).next().is_some() {
        4
    } else {
        3
    }
}

fn flags(affairs: &Affairs, own: CountryId, other: CountryId) -> Value {
    let (sanction, embargo) = affairs.is_hard_on(own, other);
    let (sanctioned, embargoed) = affairs.is_hard_on(other, own);
    let is = |what: u16| affairs.ties.is(own, other, what);
    json!({ "embassy": is(flag::EMBASSY), "broken": is(flag::BROKEN), "expelled": is(flag::EXPELLED), "tariff": is(flag::TARIFF), "war": is(flag::WAR),
        "sanction": sanction, "embargo": embargo, "sanctioned": sanctioned, "embargoed": embargoed })
}

/// What another country wants from this one now, as a name for the interface.
fn wish(world: &World, briefs: &[Brief], own: CountryId, other: CountryId) -> &'static str {
    let affairs = affairs(world);
    let trust = affairs.ties.trust(own, other);
    if affairs.ties.is(own, other, flag::WAR) {
        return "war";
    }
    if let Some(dispute) = affairs.arguing(own, other) {
        return ["border", "resources", "water", "trade", "people", "influence", "regime"]
            [usize::from(dispute.kind.clamp(1, 7)) - 1];
    }
    if affairs.motions.iter().any(|motion| motion.by == other && motion.passed.is_none()) {
        return "vote";
    }
    if briefs[other.index()].recession && trust > 480 {
        return "help";
    }
    let goal = world_rules().goals[usize::from(affairs.postures[other.index()].goals[0])].id.as_str();
    match goal {
        "energy" if briefs[own.index()].fuel > 0 => "energy",
        "minerals" if briefs[own.index()].ore > 0 => "minerals",
        "food" if briefs[own.index()].food > 0 => "food",
        "sell" => "sell",
        "money" => "money",
        "influence" => "influence",
        "peace" => "peace",
        "border" => "safety",
        _ if trust > 560 => "visit",
        _ => "quiet",
    }
}

fn treaty(world: &World, own: CountryId, one: &sp_geopolitics::state::Treaty) -> Value {
    json!({ "number": one.number, "kind": one.kind, "with": country(world, one.other(own)), "since": one.since.days(), "until": one.until.days(),
        "ended": one.ended.map(sp_core::Date::days), "event": one.event.0,
        "clauses": one.clauses.iter().map(|&(clause, giver)| json!({ "clause": clause, "mine": one.sides[usize::from(giver)] == own })).collect::<Vec<_>>() })
}

/// A dispute in the form of the screens. The chain comes as numbers of events, and `story` tells them.
fn dispute(world: &World, one: &Dispute) -> Value {
    let affairs = affairs(world);
    json!({ "number": one.number, "kind": one.kind, "sides": one.sides.map(|id| country(world, id)), "inside": one.is_inside(),
        "region": one.region.map(|id| region(world, id)), "tension": one.tension as f64 / 10.0, "since": one.since.days(),
        "risk": step::risk_of(affairs, one), "mediator": one.mediator.map(|id| country(world, id)), "talks": one.talks as f64 / 10.0, "conflict": one.conflict,
        "ended": one.ended.map(sp_core::Date::days), "chain": one.chain.iter().map(|event| event.0).collect::<Vec<_>>(),
        "at": one.region.map_or_else(|| point(world, world.geography().municipalities_of(one.sides[1])), |id| region_point(world, id)) })
}

fn conflict_line(world: &World, one: &Conflict) -> Value {
    json!({ "number": one.number, "kind": one.kind, "sides": one.sides.map(|side| side.map(|id| country(world, id))), "place": country(world, one.place),
        "since": one.since.days(), "phase": one.phase, "until": one.until.map(sp_core::Date::days), "ended": one.ended.map(sp_core::Date::days), "outcome": one.outcome,
        "dead": one.all_dead(), "deadOf": one.dead, "refugees": one.refugees, "region": one.fronts.first().map(|front| region(world, front.region)),
        "allies": one.allies.each_ref().map(|side| side.iter().map(|&id| country(world, id)).collect::<Vec<_>>()), "dispute": one.dispute,
        "at": one.fronts.first().map_or_else(|| point(world, world.geography().municipalities_of(one.place)), |front| region_point(world, front.region)) })
}

/// A vote that is open or was counted.
fn motion_line(world: &World, briefs: &[Brief], one: &Motion) -> Value {
    let affairs = affairs(world);
    let (votes, passes, stopped) = if one.passed.is_some() {
        (one.votes, one.passed == Some(true), one.vetoed)
    } else {
        affairs.count_motion(&world.view(), briefs, one)
    };
    json!({ "number": one.number, "bloc": one.bloc, "kind": one.kind, "by": country(world, one.by), "about": one.about.map(|id| country(world, id)),
        "since": one.since.days(), "due": one.due.days(), "votes": votes, "needed": affairs.needed(briefs, one), "passes": passes, "open": one.passed.is_none(),
        "stopped": stopped.map(|id| country(world, id)), "mine": sp_geopolitics::Affairs::mine(&world.state().governments).map_or(0, |home| one.said_by(home)), "softer": one.softer, "event": one.event.0 })
}

/// What a country that could change its vote wants.
fn price_of_vote(brief: &Brief, kind: &MotionKind) -> &'static str {
    match kind.id.as_str() {
        "climate" if brief.fuel > 60 => "oil",
        "climate" => "fund",
        "sanctions" | "case" => "proof",
        "aid" | "loan" | "project" | "bank" => "part",
        "tariff" | "trade" if brief.food > 0 => "food",
        "rules" => "time",
        "defence" | "exercise" | "mission" => "guarantee",
        _ => "time",
    }
}

fn table(world: &World, briefs: &[Brief], home: CountryId, one: &Table) -> Value {
    let affairs = affairs(world);
    let (chance, parts) = affairs.chance_of(briefs, home, one);
    let clauses: Vec<Value> = one
        .clauses
        .iter()
        .filter_map(|&((number, giver), on)| {
            let clause = world_rules().clause(number)?;
            let (own, other) = (&briefs[home.index()], &briefs[one.with.index()]);
            let (gives, gets) = if giver == 0 { affairs.worth(clause, own, other) } else { affairs.worth(clause, other, own) };
            // Points for the player: what they give is a cost, and what they receive is a gain.
            Some(json!({ "clause": number, "giver": giver, "on": on, "points": if giver == 0 { gives } else { gets }, "theirs": if giver == 0 { gets } else { gives } }))
        })
        .collect();
    let on: Vec<(u8, u8)> = one.clauses.iter().filter(|(_, on)| *on).map(|(clause, _)| *clause).collect();
    let points = affairs.balance(&on, briefs, [home, one.with]);
    let mut sectors: Vec<(String, i64)> = Vec::new();
    for &(number, giver) in &on {
        let Some(clause) = world_rules().clause(number) else { continue };
        let value = if giver == 0 {
            affairs.worth(clause, &briefs[home.index()], &briefs[one.with.index()]).0
        } else {
            affairs.worth(clause, &briefs[one.with.index()], &briefs[home.index()]).1
        };
        match sectors.iter_mut().find(|(id, _)| *id == clause.sector) {
            Some(line) => line.1 += value,
            None => sectors.push((clause.sector.clone(), value)),
        }
    }
    sectors.sort_by_key(|(id, value)| (std::cmp::Reverse(value.abs()), id.clone()));
    let trade = i64::from(affairs.ties.trade[pair(home, one.with)]);
    json!({ "number": one.number, "kind": one.kind, "with": country(world, one.with), "head": head(world, one.with), "round": one.round, "patience": one.patience,
        "since": one.since.days(), "state": one.state, "clauses": clauses, "chance": chance, "doubt": affairs.doubt_of(home, one.with), "parts": parts, "points": points,
        "lines": one.lines, "sectors": sectors, "trust": affairs.ties.trust(home, one.with) as f64 / 10.0, "goals": affairs.postures[one.with.index()].goals,
        "trade": dollars(scale(briefs[home.index()].product.min(briefs[one.with.index()].product), trade, 1000)),
        "minister": minister(world, one.with, "foreign"), "power": briefs[one.with.index()].power as f64 / 10.0 })
}

impl Session {
    /// The relations of a country with all the others, and the desk of who governs it.
    pub(crate) fn relations(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let briefs = briefs(world);
            let desk = affairs.desk.as_ref().filter(|desk| desk.country == own);
            let mut lines: Vec<(i64, Value)> = world
                .geography()
                .country_ids()
                .filter(|&id| id != own && briefs[id.index()].whole)
                .map(|id| {
                    let at = pair(own, id);
                    // What a country sells to another one matters by the size of who lives from it.
                    let least = briefs[own.index()].product.min(briefs[id.index()].product) / 1_000;
                    let trade = least * i64::from(affairs.ties.trade[at]) / (briefs[own.index()].product / 1_000).max(1);
                    let weight = trade * 6 + briefs[id.index()].power + i64::from(affairs.ties.near[at]) * 25 + affairs.between(own, id).count() as i64 * 30;
                    let line = json!({
                        "place": country(world, id), "trust": affairs.ties.trust(own, id) as f64 / 10.0, "tension": f64::from(affairs.ties.tension[at]) / 10.0,
                        "trade": f64::from(affairs.ties.trade[at]) / 10.0, "near": affairs.ties.near[at], "standing": standing(affairs, own, id),
                        "treaties": affairs.between(own, id).count(), "flags": flags(affairs, own, id), "power": briefs[id.index()].power as f64 / 10.0,
                    });
                    (weight, line)
                })
                .collect();
            lines.sort_by_key(|(weight, line)| (std::cmp::Reverse(*weight), line["place"]["id"].as_u64()));
            let leaders: Vec<Value> = lines
                .iter()
                .take(10)
                .map(|(_, line)| {
                    let id = CountryId(line["place"]["id"].as_u64().unwrap_or(0) as u32);
                    json!({ "place": country(world, id), "person": head(world, id), "trust": affairs.ties.trust(own, id) as f64 / 10.0, "wish": wish(world, &briefs, own, id),
                        "called": desk.is_some_and(|desk| desk.called.contains(&id)), "broken": affairs.ties.is(own, id, flag::BROKEN) })
                })
                .collect();
            let embassies = lines.iter().filter(|(_, line)| line["flags"]["embassy"] == json!(true)).count();
            let loans: Vec<Value> = affairs
                .loans
                .iter()
                .filter(|loan| loan.from == own || loan.to == own)
                .map(|loan| json!({ "number": loan.number, "gave": loan.from == own, "with": country(world, if loan.from == own { loan.to } else { loan.from }),
                    "amount": dollars(loan.amount), "left": dollars(loan.left), "late": loan.late, "conditions": loan.conditions }))
                .collect();
            let posture = &affairs.postures[own.index()];
            Ok(json!({
                "place": country(world, own), "countries": lines.into_iter().map(|(_, line)| line).collect::<Vec<_>>(), "leaders": leaders, "embassies": embassies,
                "goals": posture.goals, "regime": posture.regime, "minister": minister(world, own, "foreign"), "loans": loans,
                "treaties": affairs.treaties.iter().filter(|one| one.has(own)).rev().take(60).map(|one| treaty(world, own, one)).collect::<Vec<_>>(),
                "disputes": affairs.disputes.iter().filter(|one| one.ended.is_none() && !one.is_inside() && one.sides.contains(&own)).map(|one| dispute(world, one)).collect::<Vec<_>>(),
                "help": ([1, 2, 3].map(|size| dollars(step::size_of_help(briefs[own.index()].product, size)))),
                "desk": desk.map(|desk| json!({
                    "word": desk.word,
                    "visits": desk.visits.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "with": country(world, one.with), "bloc": one.bloc, "topic": one.topic,
                        "day": one.day.days(), "state": one.state, "result": one.result })).collect::<Vec<_>>(),
                    "ambassadors": desk.ambassadors.iter().map(|one| json!({ "place": country(world, one.country), "person": card(world, one.person), "grip": one.grip, "favour": one.favour,
                        "since": one.since.days() })).collect::<Vec<_>>(),
                    "requests": desk.requests.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "from": country(world, one.from), "due": one.due.days(),
                        "money": (one.kind == 0).then(|| dollars(one.what)), "region": (one.kind == 3).then(|| region(world, one.what as u32)),
                        "mission": (one.kind == 1).then_some(one.what) })).collect::<Vec<_>>(),
                    "tables": desk.tables.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "with": country(world, one.with), "state": one.state, "round": one.round,
                        "since": one.since.days() })).collect::<Vec<_>>(),
                })),
            }))
        })?
    }

    /// Two countries, with what happened between them.
    pub(crate) fn tie(&self, of: &Pair) -> Result<Value> {
        let play = self.play()?;
        let (own, other, events) = play.look(|world| {
            let (own, other) = (alive(world, of.country)?, alive(world, of.other)?);
            if own == other {
                return Err(String::from("A country has no relations with itself."));
            }
            let affairs = affairs(world);
            let mut events: Vec<EventId> =
                affairs.treaties.iter().filter(|one| one.has(own) && one.has(other)).map(|one| one.event).collect();
            events.extend(
                affairs
                    .disputes
                    .iter()
                    .filter(|one| one.sides.contains(&own) && one.sides.contains(&other))
                    .flat_map(|one| one.chain.clone()),
            );
            events.extend(affairs.ties.last(own, other));
            events.sort_unstable();
            events.dedup();
            Ok((own, other, events))
        })??;
        let mut told = Vec::new();
        for id in events.into_iter().rev().take(14) {
            if let Some(event) = play.event(id)? {
                told.push((id, event));
            }
        }
        play.look(|world| {
            let affairs = affairs(world);
            let briefs = briefs(world);
            let at = pair(own, other);
            json!({
                "place": country(world, own), "other": country(world, other), "head": head(world, other), "trust": affairs.ties.trust(own, other) as f64 / 10.0,
                "tension": f64::from(affairs.ties.tension[at]) / 10.0, "trade": f64::from(affairs.ties.trade[at]) / 10.0, "standing": standing(affairs, own, other),
                "flags": flags(affairs, own, other), "wish": wish(world, &briefs, own, other), "goals": affairs.postures[other.index()].goals, "power": briefs[other.index()].power as f64 / 10.0,
                "regime": affairs.postures[other.index()].regime, "treaties": affairs.between(own, other).map(|one| treaty(world, own, one)).collect::<Vec<_>>(),
                "dispute": affairs.arguing(own, other).map(|one| dispute(world, one)),
                "together": world_rules().organizations.iter().filter(|one| affairs.bloc(one.number).is_some_and(|bloc| bloc.members.binary_search(&own).is_ok() && bloc.members.binary_search(&other).is_ok())).map(|one| one.number).collect::<Vec<_>>(),
                "events": told.iter().map(|(id, event)| describe(world, *id, event)).collect::<Vec<_>>(),
            })
        })
    }

    /// A table where a treaty is being written.
    pub(crate) fn negotiation(&self, of: &NumberOf) -> Result<Value> {
        let play = self.play()?;
        let (value, events) = play.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let Some(desk) = affairs.desk.as_ref().filter(|desk| desk.country == own) else {
                return Ok::<_, String>((json!({ "place": country(world, own), "table": null, "tables": [] }), Vec::new()));
            };
            let briefs = briefs(world);
            let found = desk
                .tables
                .iter()
                .find(|one| Some(one.number) == of.number)
                .or_else(|| desk.tables.iter().rev().find(|one| one.state == 0))
                .or_else(|| desk.tables.last());
            let government = &world.state().governments.nations[own.index()];
            let approval = world.state().society.climates[own.index()].approval;
            let ambassador = found.and_then(|one| desk.ambassadors.iter().find(|line| line.country == one.with));
            let events = found.map(|one| {
                let mut events: Vec<EventId> = affairs.treaties.iter().filter(|line| line.has(own) && line.has(one.with)).map(|line| line.event).collect();
                events.extend(affairs.disputes.iter().filter(|line| line.sides.contains(&own) && line.sides.contains(&one.with)).flat_map(|line| line.chain.clone()));
                events.extend(affairs.ties.last(own, one.with));
                events.sort_unstable();
                events.dedup();
                events.into_iter().rev().take(3).collect::<Vec<_>>()
            });
            let partners: Vec<Value> = world
                .geography()
                .country_ids()
                .filter(|&id| id != own && briefs[id.index()].whole && affairs.ties.trust(own, id) >= 330 && !affairs.ties.is(own, id, flag::BROKEN | flag::WAR))
                .map(|id| (i64::from(affairs.ties.trade[pair(own, id)]) * 3 + briefs[id.index()].power + affairs.ties.trust(own, id) / 3, id))
                .collect::<std::collections::BinaryHeap<_>>()
                .into_sorted_vec()
                .into_iter()
                .rev()
                .take(16)
                .map(|(_, id)| json!({ "place": country(world, id), "trust": affairs.ties.trust(own, id) as f64 / 10.0,
                    "has": affairs.between(own, id).map(|one| one.kind).collect::<Vec<_>>(), "goal": affairs.postures[id.index()].goals[0] }))
                .collect();
            Ok((
                json!({
                    "place": country(world, own), "head": head(world, own), "power": briefs[own.index()].power as f64 / 10.0, "word": desk.word,
                    "support": government.governability(approval), "minister": minister(world, own, "foreign"), "treasurer": minister(world, own, "finance"),
                    "ambassador": ambassador.map(|one| json!({ "person": card(world, one.person), "grip": one.grip })),
                    "table": found.map(|one| table(world, &briefs, own, one)), "partners": partners,
                    "tables": desk.tables.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "with": country(world, one.with), "state": one.state })).collect::<Vec<_>>(),
                }),
                events.unwrap_or_default(),
            ))
        })??;
        let mut told = Vec::new();
        for id in events {
            if let Some(event) = play.event(id)? {
                told.push((id, event));
            }
        }
        let mut value = value;
        value["past"] = play.look(|world| {
            json!(told.iter().rev().map(|(id, event)| describe(world, *id, event)).collect::<Vec<_>>())
        })?;
        Ok(value)
    }

    /// The organizations, and one of them with what it is voting.
    pub(crate) fn organizations(&self, of: &BlocOf) -> Result<Value> {
        self.play()?.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let briefs = briefs(world);
            let rules = world_rules();
            let one = rules.organization(of.bloc).ok_or("There is no such organization.")?;
            let bloc = affairs.bloc(of.bloc).ok_or("There is no such organization.")?;
            let list: Vec<Value> = rules
                .organizations
                .iter()
                .filter_map(|line| {
                    let bloc = affairs.bloc(line.number)?;
                    let all: i64 = bloc.members.iter().map(|&id| Affairs::weight_of(line, &briefs, id)).sum();
                    let inside = bloc.members.binary_search(&own).is_ok();
                    Some(json!({ "number": line.number, "members": bloc.members.len(), "inside": inside, "chair": bloc.chair == own && inside,
                        "influence": blocs::influence(affairs, line, &briefs, own), "share": if inside { percent(ratio(Affairs::weight_of(line, &briefs, own), all.max(1))) } else { 0.0 },
                        "open": affairs.motions.iter().filter(|motion| motion.bloc == line.number && motion.passed.is_none()).count(),
                        "quota": dollars(if inside { blocs::quota(line, &briefs[own.index()]) } else { 0 }) }))
                })
                .collect();
            let mut motions: Vec<&Motion> = affairs.motions.iter().filter(|motion| motion.bloc == of.bloc).collect();
            motions.sort_by_key(|motion| (motion.passed.is_some(), std::cmp::Reverse(motion.number)));
            let shown = motions.iter().find(|motion| Some(motion.number) == of.motion).or_else(|| motions.first()).copied();
            let detail = shown.and_then(|motion| {
                let kind = rules.motion(motion.kind)?;
                let mut stands: Vec<(CountryId, i64, i64)> = bloc
                    .members
                    .iter()
                    .filter(|id| briefs[id.index()].lived)
                    .map(|&id| {
                        let stand = affairs.stand(&briefs, motion, kind, id);
                        (id, stand.vote, stand.points)
                    })
                    .collect();
                stands.sort_by_key(|&(id, vote, points)| (std::cmp::Reverse(vote), std::cmp::Reverse(points), id.0));
                // The ones closest to a yes, the heaviest first.
                let mut close: Vec<(i64, Value)> = stands
                    .iter()
                    .filter(|&&(id, vote, points)| vote < 1 && points > -40 && id != own && !motion.pushed.iter().any(|(who, _)| *who == id))
                    .map(|&(id, _, points)| {
                        let weight = Affairs::weight_of(one, &briefs, id);
                        let gain = ((affairs.ties.trust(own, id) - 330) / 9).clamp(2, 40);
                        (points + gain * 2 + briefs[id.index()].power / 20, json!({ "place": country(world, id), "wants": price_of_vote(&briefs[id.index()], kind), "points": points,
                            "gain": gain, "turns": points + gain > 7, "weight": weight }))
                    })
                    .collect();
                close.sort_by_key(|(score, line)| (std::cmp::Reverse(*score), line["place"]["id"].as_u64()));
                let mut line = motion_line(world, &briefs, motion);
                line["stands"] = json!(stands.iter().map(|&(id, vote, points)| json!([id.0, vote, points])).collect::<Vec<_>>());
                line["close"] = json!(close.into_iter().take(6).map(|(_, line)| line).collect::<Vec<_>>());
                Some(line)
            });
            // What a country could bring to a vote, and about whom.
            let about: Vec<Value> = affairs
                .conflicts
                .iter()
                .filter(|one| one.is_open() && has_fronts(one.kind) && bloc.members.binary_search(&one.place).is_ok())
                .map(|one| json!({ "place": country(world, one.place), "conflict": one.number, "kind": one.kind, "dead": one.all_dead() }))
                .collect();
            Ok(json!({
                "place": country(world, own), "list": list, "bloc": of.bloc, "members": bloc.members.iter().map(|&id| country(world, id)).collect::<Vec<_>>(),
                "chair": country(world, bloc.chair), "money": dollars(bloc.money), "motions": motions.iter().take(14).map(|motion| motion_line(world, &briefs, motion)).collect::<Vec<_>>(),
                "motion": detail, "about": about, "minister": minister(world, own, "foreign"),
                "missions": affairs.missions.iter().filter(|one| one.bloc == of.bloc && one.ended.is_none()).map(|one| mission(world, own, one)).collect::<Vec<_>>(),
                "friends": affairs.friends_in_un(&briefs, own),
            }))
        })?
    }

    /// The forces of a country.
    pub(crate) fn forces(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let briefs = briefs(world);
            let rules = world_rules();
            let months = Months::new(world, own);
            let nation = months.nation();
            let posture = &affairs.postures[own.index()];
            let force = &posture.forces;
            let money = nation.areas[Area::Defence.index()];
            let equipment = part(money, force.equipment * 1000);
            // Pensions and wages take most of the rest, and more of it where everybody volunteers.
            let wages = part(money - equipment, [860_000, 800_000, 720_000][usize::from(force.service.min(2))]);
            let mut others: Vec<CountryId> = world.geography().country_ids().filter(|&id| id != own && briefs[id.index()].lived).collect();
            others.sort_by_key(|&id| (std::cmp::Reverse(briefs[id.index()].power), id.0));
            let near: Vec<CountryId> = others.iter().copied().filter(|&id| affairs.ties.near[pair(own, id)] == 2).take(3).collect();
            let mut compared: Vec<CountryId> = others.iter().copied().take(3).chain(near).chain(std::iter::once(own)).collect();
            compared.sort_by_key(|&id| (std::cmp::Reverse(briefs[id.index()].power), id.0));
            compared.dedup();
            let desk = affairs.desk.as_ref().filter(|desk| desk.country == own);
            let programs: Vec<Value> = force
                .programs
                .iter()
                .map(|one| {
                    let left = force.months_left(rules, one) + i64::from(one.late);
                    json!({ "kind": one.kind, "done": percent(one.done), "late": one.late, "ready": world.today().plus_days(left as i32 * 30).days(), "since": one.since.days() })
                })
                .collect();
            Ok(json!({
                "coin": money_of(world, own)["code"], "place": country(world, own), "active": force.active, "ready": force.ready.map(|value| value as f64 / 10.0), "modern": force.modern.map(|value| value as f64 / 10.0),
                "reserve": force.reserve, "service": force.service, "recruits": force.recruits(), "daysToCall": force.days_to_call(), "called": force.called,
                "guard": force.guard as f64 / 10.0, "money": months.here(money), "share": percent(ratio(money, nation.year().max(1))), "war": months.here(posture.war),
                "split": { "wages": percent(ratio(wages, money.max(1))), "use": percent(ratio(money - equipment - wages, money.max(1))), "equipment": force.equipment as f64 / 10.0 },
                "equipment": months.here(equipment), "free": force.free(rules) as f64 / 10.0,
                "industry": months.here(part(nation.output[sp_economy::Sector::Industry.index()] * 12, 4_000 + force.equipment * 30)),
                "compared": compared.iter().map(|&id| json!({ "place": country(world, id), "power": briefs[id.index()].power as f64 / 10.0 })).collect::<Vec<_>>(),
                "programs": programs,
                "bases": force.bases.iter().map(|&(town, branch)| json!({ "place": name(world.geography(), Place::Municipality(MunicipalityId(town))), "branch": branch,
                    "at": point(world, town as usize..town as usize + 1), "region": forces::region_of(world.geography(), town).0 })).collect::<Vec<_>>(),
                "minister": minister(world, own, "defence"),
                "commanders": desk.map(|desk| desk.commanders.iter().map(|&(person, loyal)| json!({ "person": card(world, person), "loyal": loyal })).collect::<Vec<_>>()),
                "conflicts": affairs.conflicts_of(own).map(|one| conflict_line(world, one)).collect::<Vec<_>>(), "cost": months.here(step::cost_of(affairs, own)),
                "missions": affairs.missions.iter().filter(|one| one.ended.is_none() && one.troops.iter().any(|(id, _)| *id == own)).map(|one| mission(world, own, one)).collect::<Vec<_>>(),
            }))
        })?
    }

    /// Tensions and conflicts of the world, and the history of one of them.
    pub(crate) fn conflicts(&self, of: &NumberOf) -> Result<Value> {
        let play = self.play()?;
        let (value, chain) = play.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let briefs = briefs(world);
            let mut open: Vec<&Dispute> = affairs
                .disputes
                .iter()
                .filter(|one| one.ended.is_none() && (one.tension >= 520 || step::risk_of(affairs, one) == 3 || one.sides.contains(&own)))
                .collect();
            let weight = |one: &Dispute| {
                let dead = one.conflict.and_then(|number| affairs.conflict(number)).filter(|one| one.is_open()).map_or(0, |one| one.all_dead().min(400_000) / 200 + 900);
                one.tension + dead + if one.sides.contains(&own) { 1_500 } else { 0 } + briefs[one.sides[1].index()].power
            };
            open.sort_by_key(|one| (std::cmp::Reverse(weight(one)), one.number));
            let shown = of.number.and_then(|number| affairs.dispute(number)).or_else(|| open.first().copied());
            let detail = shown.map(|one| {
                let mut line = dispute(world, one);
                let enemy = one.sides.into_iter().find(|&id| id != own);
                let mine = one.sides.contains(&own);
                line["mine"] = json!(mine);
                line["fight"] = json!(one.conflict.and_then(|number| affairs.conflict(number)).filter(|one| one.is_open()).map(|one| conflict_line(world, one)));
                line["ways"] = json!({
                    "friends": affairs.friends_in_un(&briefs, own), "share": mine.then(|| affairs.share_chance(one, own)),
                    "mediator": enemy.filter(|_| mine && !one.is_inside()).and_then(|enemy| one.mediator.or_else(|| affairs.find_mediator(&briefs, own, enemy))).map(|id| country(world, id)),
                    "force": enemy.filter(|_| mine && !one.is_inside()).map(|enemy| affairs.reach(&briefs, own, enemy)),
                    "trusted": !mine && !one.is_inside() && one.sides.iter().all(|&id| affairs.ties.trust(own, id) >= 470),
                });
                line
            });
            let chain: Vec<EventId> = shown.map(|one| one.chain.clone()).unwrap_or_default();
            let missions: Vec<Value> = affairs.missions.iter().filter(|one| one.ended.is_none()).map(|one| mission(world, own, one)).collect();
            Ok::<_, String>((
                json!({
                    "place": country(world, own), "list": open.iter().take(40).map(|one| {
                        let mut line = dispute(world, one);
                        line["fight"] = json!(one.conflict.and_then(|number| affairs.conflict(number)).filter(|one| one.is_open()).map(|one| conflict_line(world, one)));
                        line
                    }).collect::<Vec<_>>(),
                    "shown": detail, "missions": missions,
                    "controls": affairs.controls.iter().map(|one| json!({ "region": region(world, one.region), "from": country(world, world.geography().regions[one.region as usize].country),
                        "by": one.by.map(|id| country(world, id)), "name": one.name, "since": one.since.days(), "accepted": one.accepted.len(), "mine": one.accepted.contains(&own) })).collect::<Vec<_>>(),
                    "ended": affairs.conflicts.iter().rev().filter(|one| !one.is_open()).take(12).map(|one| conflict_line(world, one)).collect::<Vec<_>>(),
                }),
                chain,
            ))
        })??;
        let mut told = Vec::new();
        for id in chain {
            if let Some(event) = play.event(id)? {
                told.push((id, event));
            }
        }
        let mut value = value;
        value["story"] =
            play.look(|world| json!(told.iter().map(|(id, event)| describe(world, *id, event)).collect::<Vec<_>>()))?;
        Ok(value)
    }

    /// One conflict from close: where it is, what it costs in people and in money, and how it could end.
    pub(crate) fn conflict(&self, of: &NumberOf) -> Result<Value> {
        self.play()?.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let briefs = briefs(world);
            let found = of
                .number
                .and_then(|number| affairs.conflict(number))
                .or_else(|| affairs.conflicts_of(own).next())
                .or_else(|| affairs.conflicts.iter().filter(|one| one.is_open() && has_fronts(one.kind)).max_by_key(|one| (one.all_dead(), one.number)));
            let Some(one) = found else { return Ok(json!({ "place": country(world, own), "conflict": null })) };
            let at = affairs.conflicts.iter().position(|line| line.number == one.number).unwrap_or(0);
            let months = Months::new(world, own);
            let mine = one.sides.iter().position(|side| *side == Some(own));
            let watched = mine.unwrap_or(0);
            let fronts: Vec<Value> = one
                .fronts
                .iter()
                .map(|front| {
                    let towns = world.geography().municipalities_of_region(RegionId(front.region));
                    json!({ "region": region(world, front.region), "held": front.held as f64 / 10.0, "orders": front.orders, "dead": front.dead, "moved": front.moved,
                        "people": world.state().population.of_towns(towns), "at": region_point(world, front.region),
                        "odds": (0..4).map(|order| affairs.odds(one, front, watched, order)).collect::<Vec<_>>() })
                })
                .collect();
            let held = if one.fronts.is_empty() { 500 } else { one.fronts.iter().map(|front| front.held).sum::<i64>() / one.fronts.len() as i64 };
            let forces = |side: usize| {
                one.sides[side].map(|id| {
                    let force = &affairs.postures[id.index()].forces;
                    json!({ "active": force.active, "ready": force.ready.map(|value| value as f64 / 10.0), "modern": force.modern.map(|value| value as f64 / 10.0), "reserve": force.reserve })
                })
            };
            let dispute_line = affairs.dispute(one.dispute).map(|line| dispute(world, line));
            let voting = affairs.motions.iter().filter(|motion| motion.conflict == Some(one.number)).map(|motion| motion_line(world, &briefs, motion)).collect::<Vec<_>>();
            let mut value = conflict_line(world, one);
            value["fronts"] = json!(fronts);
            value["held"] = json!(held as f64 / 10.0);
            value["mine"] = json!(mine);
            value["people"] = json!(([0, 1]).map(|side| one.people[side] * one.strength[side] / 1000));
            value["strength"] = json!(one.strength.map(|value| value as f64 / 10.0));
            value["support"] = json!(one.support.map(|value| value as f64 / 10.0));
            value["cost"] = json!(([0, 1]).map(|side| one.sides[side].map(|id| { let nation = &world.state().economy.nations[id.index()]; dollars(scale(one.cost[side], ONE, nation.worth.max(1))) })));
            value["coin"] = money_of(world, own)["code"].clone();
            value["daily"] = json!(mine.map(|side| months.here(one.monthly[side] / 30)));
            let worth = world.state().economy.nations[one.place.index()].worth.max(1);
            value["ruined"] = json!(dollars(scale(one.ruined, ONE, worth)));
            value["forces"] = json!([forces(0), forces(1)]);
            value["past"] = json!(one.past);
            value["mediator"] = json!(one.mediator.map(|id| country(world, id)));
            value["talks"] = json!(one.talks as f64 / 10.0);
            value["cause"] = json!(dispute_line);
            value["votes"] = json!(voting);
            value["mission"] = json!(one.mission.and_then(|number| affairs.missions.iter().find(|line| line.number == number)).map(|line| mission(world, own, line)));
            value["ways"] = json!(mine.map(|_| json!({ "truce": (one.phase == phase::ACTIVE).then(|| affairs.truce_chance(at)),
                "peace": ([0, 1, 2].map(|terms| affairs.peace_chance(at, own, terms))) })));
            value["force"] = json!(mine.and_then(|side| one.sides[1 - side]).map(|enemy| affairs.reach(&briefs, own, enemy)));
            let others: Vec<Value> = affairs.conflicts.iter().filter(|line| line.is_open()).map(|line| conflict_line(world, line)).collect();
            Ok(json!({ "place": country(world, own), "conflict": value, "others": others }))
        })?
    }

    /// Power, water, mines and what a government can choose about them (INF-05, INF-06).
    pub(crate) fn energy(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let own = alive(world, of.country)?;
            let affairs = affairs(world);
            let rules = world_rules();
            let months = Months::new(world, own);
            let posture = &affairs.postures[own.index()];
            let grid = &posture.energy;
            let economy = &world.state().economy;
            let shares = affairs.share_of_world(own);
            let view = world.view();
            // The company that digs the most answers for what is under the ground.
            let mut owners: Vec<(u32, &sp_economy::Company)> =
                world.state().companies.of(own).filter(|(_, one)| usize::from(one.sector) == sp_economy::Sector::Mining.index()).collect();
            owners.sort_by_key(|(at, one)| (std::cmp::Reverse(one.revenue), *at));
            let resources: Vec<Value> = (0..RESOURCES)
                .filter(|&at| posture.left[at] > 0 || posture.taken[at] > 0)
                .map(|at| {
                    let price = economy.trade.prices[if at < 3 { Product::Fuel } else if at == 12 { Product::Food } else { Product::Ore }.index()];
                    let years = if posture.taken[at] > 0 && at < 9 { Some(posture.left[at] / posture.taken[at].max(1)) } else { None };
                    json!({ "resource": at, "left": posture.left[at], "taken": posture.taken[at], "price": rules.resources[at].price as f64 * price as f64 / 1e6, "cost": rules.resources[at].cost,
                        "until": years.map(|years| i64::from(world.today().year()) + years), "share": percent(shares[at]),
                        "owner": (at < 9).then(|| owners.get(at % owners.len().max(1)).map(|(id, one)| crate::economy::company(world, *id, one))) })
                })
                .collect();
            let plant = |one: &sp_geopolitics::state::Plant| {
                json!({ "number": one.number, "source": one.source, "region": region(world, one.region), "power": one.power, "ready": world.today().plus_days(i32::from(one.left) * 30).days(),
                    "price": months.here(part(Affairs::price_of(one), months.nation().worth)), "at": region_point(world, one.region) })
            };
            let mix = grid.mix();
            let places: Vec<Value> = (0..SOURCES)
                .filter(|&at| mix[at] >= 5)
                .filter_map(|at| {
                    // Only where it is known: a guess on a map would look like a fact.
                    let name = rules.place_of(&world.geography().country(own).code, at)?;
                    let place = world.geography().regions_of(own).find(|&place| world.geography().regions[place].name == name)? as u32;
                    Some(json!({ "source": at, "region": region(world, place), "at": region_point(world, place), "power": grid.power[at] }))
                })
                .collect();
            Ok(json!({
                "coin": money_of(world, own)["code"], "place": country(world, own), "known": grid.known, "all": grid.all(), "power": grid.power, "mix": mix.map(|share| share as f64 / 10.0), "clean": grid.clean() as f64 / 10.0,
                "carbon": grid.carbon, "need": grid.need, "margin": grid.margin as f64 / 10.0, "risk": grid.risk() as f64 / 10.0, "short": grid.short, "water": grid.water as f64 / 10.0,
                "past": grid.past.iter().rev().map(|&(water, margin)| json!([f64::from(water) / 10.0, f64::from(margin) / 10.0])).collect::<Vec<_>>(),
                "resources": resources, "plants": grid.plants.iter().map(plant).collect::<Vec<_>>(), "projects": affairs.projects(&view, own).iter().map(plant).collect::<Vec<_>>(),
                "places": places, "choices": grid.choices, "product": months.here(months.nation().year()), "prices": { "fuel": percent(economy.trade.prices[Product::Fuel.index()]), "scarce": economy.trade.scarce[1] },
                "costs": { "fuel": months.here(part(months.nation().year(), (500 - grid.choices[0]) * 9)), "sun": months.here(part(months.nation().year(), grid.choices[1] * 3)),
                    "carbon": months.here(part(months.nation().year(), grid.choices[2] * 5)) },
            }))
        })?
    }

    /// Borders, regimes and groups that changed (MUN-06).
    pub(crate) fn changes(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let affairs = affairs(world);
            json!({
                "list": affairs.changes.iter().rev().take(200).map(|one| json!({ "kind": one.kind, "place": country(world, one.country), "what": one.what, "before": one.before, "day": one.day.days(),
                    "event": one.event.0, "region": (one.kind == 1).then(|| region(world, one.what)), "by": (one.kind == 1 && one.before != u32::MAX).then(|| country(world, CountryId(one.before))) })).collect::<Vec<_>>(),
                "juntas": affairs.postures.iter().enumerate().filter(|(_, one)| one.regime == regime::JUNTA).map(|(at, one)| json!({ "place": country(world, CountryId(at as u32)), "since": one.since.days(), "until": one.until.map(sp_core::Date::days) })).collect::<Vec<_>>(),
                "controls": affairs.controls.iter().map(|one| json!([one.region, one.by.map(|id| id.0)])).collect::<Vec<_>>(),
                "members": affairs.blocs.iter().map(|bloc| json!({ "number": bloc.number, "count": bloc.members.len() })).collect::<Vec<_>>(),
            })
        })
    }

    /// The player does something with the world. A refusal is an answer, with its reason.
    pub(crate) fn deal(&self, arguments: &Value) -> Result<Value> {
        let step: Move = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.deal(&step))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }
}

fn mission(world: &World, own: CountryId, one: &sp_geopolitics::state::Mission) -> Value {
    json!({ "number": one.number, "bloc": one.bloc, "place": country(world, one.place), "conflict": one.conflict, "people": one.troops.iter().map(|(_, people)| people).sum::<i64>(),
        "countries": one.troops.len(), "monthly": dollars(one.monthly), "since": one.since.days(), "until": one.until.days(), "dead": one.dead, "hold": one.hold as f64 / 10.0,
        "mine": one.troops.iter().find(|(id, _)| *id == own).map(|(_, people)| people) })
}

/// What migration policy looks like, for the screen that already shows who moves.
pub fn doors(world: &World, own: CountryId) -> Value {
    let affairs = affairs(world);
    let posture = &affairs.postures[own.index()];
    let count = world.geography().countries.len();
    let society = &world.state().society;
    // Where people run from, and how many of them came here.
    let mut from: Vec<(i64, usize)> = (0..count)
        .filter(|&at| society.doors[at].flight > 1_300)
        .map(|at| {
            (
                i64::from(society.corridors[at * count + own.index()])
                    + i64::from(society.last_corridors[at * count + own.index()]),
                at,
            )
        })
        .filter(|&(people, _)| people > 0)
        .collect();
    from.sort_by_key(|&(people, at)| (std::cmp::Reverse(people), at));
    let mut crises: Vec<&Conflict> =
        affairs.conflicts.iter().filter(|one| one.is_open() && has_fronts(one.kind) && one.refugees > 5_000).collect();
    crises.sort_by_key(|one| (std::cmp::Reverse(one.refugees), one.number));
    json!({
        "doors": posture.doors, "refugees": posture.refugees, "open": f64::from(society.doors[own.index()].open) / 10.0,
        "running": from.into_iter().take(5).map(|(people, at)| json!({ "place": country(world, CountryId(at as u32)), "people": people })).collect::<Vec<_>>(),
        "crises": crises.into_iter().take(5).map(|one| json!({ "place": country(world, one.place), "people": one.refugees, "kind": one.kind, "number": one.number })).collect::<Vec<_>>(),
    })
}

/// Trade deals on the table and disputes about trade, for the screen of foreign trade.
pub fn deals(world: &World, own: CountryId) -> Value {
    let affairs = affairs(world);
    let desk = affairs.desk.as_ref().filter(|desk| desk.country == own);
    json!({
        "treaties": affairs.treaties_of(own).filter(|one| matches!(one.kind, 1 | 3)).map(|one| treaty(world, own, one)).collect::<Vec<_>>(),
        "tables": desk.map(|desk| desk.tables.iter().filter(|one| one.state == 0).map(|one| json!({ "number": one.number, "kind": one.kind, "with": country(world, one.with), "round": one.round })).collect::<Vec<_>>()),
        "disputes": affairs.disputes.iter().filter(|one| one.ended.is_none() && one.kind == diplomacy::TRADE as u8 + 1 && one.sides.contains(&own)).map(|one| dispute(world, one)).collect::<Vec<_>>(),
        "hard": world.geography().country_ids().filter(|&id| id != own).filter_map(|id| {
            let (given, taken) = (affairs.is_hard_on(own, id), affairs.is_hard_on(id, own));
            (given.0 || given.1 || taken.0 || taken.1).then(|| json!({ "place": country(world, id), "given": given.0 || given.1, "taken": taken.0 || taken.1, "embargo": given.1 || taken.1 }))
        }).take(20).collect::<Vec<_>>(),
    })
}

/// The layers of this phase that belong to whole countries. `about` is the country everything is seen from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WorldLayer {
    Military,
    Diplomatic,
    Trade,
    Energy,
    Environment,
}

/// A value for a country, or nothing. Regions and towns take the one of their country, except where something is only theirs.
pub fn layer(
    world: &World,
    briefs: &[Brief],
    what: WorldLayer,
    id: CountryId,
    about: Option<CountryId>,
) -> Option<f64> {
    let affairs = affairs(world);
    let nation = &world.state().economy.nations[id.index()];
    if !nation.active {
        return None;
    }
    Some(match what {
        WorldLayer::Military => briefs[id.index()].power as f64 / 10.0,
        WorldLayer::Diplomatic => match about {
            Some(own) if own == id => 100.0,
            Some(own) => affairs.ties.trust(own, id) as f64 / 10.0,
            None => {
                let others = (0..briefs.len()).filter(|&at| at != id.index() && briefs[at].lived);
                let (sum, count) =
                    others.fold((0, 0), |sum, at| (sum.0 + affairs.ties.trust(id, CountryId(at as u32)), sum.1 + 1));
                sum as f64 / f64::from(count.max(1)) / 10.0
            }
        },
        WorldLayer::Trade => match about.filter(|&own| own != id) {
            Some(own) => f64::from(affairs.ties.trade[pair(own, id)]) / 10.0,
            None => percent(ratio(nation.demand.exports + nation.demand.imports, nation.months[0].max(1))).min(200.0),
        },
        WorldLayer::Energy => affairs.postures[id.index()].energy.risk() as f64 / 10.0,
        WorldLayer::Environment => affairs.postures[id.index()].energy.carbon as f64,
    })
}

/// How hard a conflict is in a region, from 0 to 100, for the layer of safety.
pub fn fights_in(world: &World, region: usize) -> f64 {
    affairs(world)
        .conflicts
        .iter()
        .filter(|one| one.phase == phase::ACTIVE)
        .flat_map(|one| one.fronts.iter())
        .filter(|front| front.region as usize == region)
        .map(|front| 45.0 + (front.dead as f64).max(1.0).log10() * 10.0)
        .fold(0.0, f64::max)
        .min(100.0)
}
