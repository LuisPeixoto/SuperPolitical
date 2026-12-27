//! What the screens of a war, of the planet and of what belongs to one country only show. What nobody could know is never sent: whether a paper of the
//! front lies, whether a sign is real, whether a light on a screen is the sun.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, Place};
use sp_planet::{CLAUSES, MONEYS, Order as PlanetOrder, Planet, SECRETS, TOOLS, planet_rules};
use sp_war::{AIMS, GOODS, General, Order as WarOrder, TEMPERS, warheads};

use crate::people::passerby;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct OfCountry {
    country: u32,
}

fn head(world: &sp_engine::World, country: CountryId) -> bool {
    let me = world.state().governments.me.as_ref();
    me.is_some_and(|me| me.place == Place::Country(country) && me.governs(sp_government::rules::rules()))
}

impl Session {
    pub(crate) fn warroom(&self, of: OfCountry) -> Result<Value> {
        let country = CountryId(of.country as _);
        self.play()?.look(|world| {
            let (state, geography) = (world.state(), world.geography());
            if country.index() >= geography.countries.len() {
                return Value::Null;
            }
            let name = |id: CountryId| crate::places::name(geography, Place::Country(id));
            let general = |one: &General| {
                json!({ "who": passerby(world, country, one.seed), "temper": TEMPERS[usize::from(one.temper)], "skill": one.skill / 25, "trust": one.trust })
            };
            let rooms: Vec<Value> = state
                .war
                .rooms
                .iter()
                .filter_map(|room| {
                    let conflict = state.affairs.conflict(room.conflict)?;
                    let side = usize::from(room.side);
                    (conflict.sides[side] == Some(country)).then(|| {
                        let region = |id: u32| geography.regions.get(id as usize).map(|region| region.name.clone());
                        json!({
                            "conflict": conflict.number, "kind": conflict.kind, "enemy": conflict.sides[1 - side].map(name), "since": conflict.since.days(),
                            "days": world.today().days() - conflict.since.days(), "aim": AIMS[usize::from(room.aim)], "told": room.told,
                            "general": general(&room.general), "bench": room.bench.iter().map(general).collect::<Vec<_>>(),
                            "goods": GOODS.iter().zip(&room.goods).map(|(id, by)| json!({ "id": id, "left": by })).collect::<Vec<_>>(),
                            // What is really happening is not in the paper, and so it is not here.
                            "reports": room.reports.iter().map(|one| json!({ "day": one.day.days(), "region": region(one.region), "says": one.says, "dead": one.dead_said })).collect::<Vec<_>>(),
                            "asked": room.asked.map(sp_core::Date::days), "crimes": room.crimes / 21, "support": conflict.support[side], "dead": conflict.dead[side], "cost": conflict.monthly[side],
                            "talks": conflict.talks, "allies": conflict.allies[side].iter().map(|&id| name(id)).collect::<Vec<_>>(), "truce": conflict.until.map(sp_core::Date::days),
                            "fronts": conflict.fronts.iter().map(|one| region(one.region)).collect::<Vec<_>>(), "past": conflict.past,
                        })
                    })
                })
                .collect();
            let home = state.war.home(country);
            let alarm = home.and_then(|home| home.alarms.last()).filter(|one| one.answer == 0 && world.today().days() - one.day.days() < 20);
            let money = &state.economy.nations[country.index()];
            json!({
                "rooms": rooms, "head": head(world, country), "ration": home.map_or(0, |home| home.ration), "ladder": home.map_or(0, |home| home.ladder),
                "warheads": u32::from(warheads(&geography.country(country).code)) * 100,
                "after": home.map(|home| json!({ "veterans": home.after.veterans, "care": home.after.care, "hate": home.after.hate, "unjudged": home.after.unjudged > 0 })),
                "alarm": alarm.map(|one| json!({ "day": one.day.days(), "other": name(one.other) })),
                "forces": state.affairs.postures.get(country.index()).map(|one| json!({
                    "active": one.forces.active.iter().sum::<i64>(), "reserve": one.forces.reserve, "called": one.forces.called,
                    "ready": one.forces.ready.iter().sum::<i64>() / one.forces.ready.len() as i64,
                })),
                "worth": money.worth,
            })
        })
    }

    pub(crate) fn command(&self, arguments: &Value) -> Result<Value> {
        let order: WarOrder = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.command(&order))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }

    pub(crate) fn planet(&self, of: OfCountry) -> Result<Value> {
        let country = CountryId(of.country as _);
        self.play()?.look(|world| {
            let (state, geography, rules) = (world.state(), world.geography(), planet_rules());
            let planet = &state.planet;
            if country.index() >= geography.countries.len() {
                return Value::Null;
            }
            let name = |id: CountryId| crate::places::name(geography, Place::Country(id));
            let both = |pt: &str, en: &str| json!({ "pt": pt, "en": en });
            let today = world.today().days();
            let strong = |id: CountryId| planet.order.iter().take(8).any(|one| one.country == id);
            let nature = &state.progress;
            // How much of a harvest each country keeps in twenty years if the air goes on warming at the pace of now.
            let heat = nature.warming + 460;
            let prices = [9, 12, 10, 4, 7];
            let harvest = |id: CountryId| {
                let regions = geography.regions_of(id);
                let many = regions.len().max(1) as i64;
                let dry = regions.map(|at| sp_progress::nature::risk(&nature.lands, at, 1, heat) - sp_progress::nature::risk(&nature.lands, at, 1, nature.warming)).sum::<i64>();
                Some((dry * 10 / many, id))
            };
            let mut losers: Vec<(i64, CountryId)> =
                planet.order.iter().map(|one| one.country).chain([country]).filter_map(harvest).collect();
            losers.sort_by_key(|&(by, id)| (std::cmp::Reverse(by), id.0));
            losers.dedup();
            json!({
                "head": head(world, country), "warming": nature.warming,
                "harvest": losers.iter().map(|&(by, id)| json!({ "country": name(id), "loses": by })).collect::<Vec<_>>(),
                "signs": planet.signs.iter().rev().filter(|one| one.state != 2 || one.looked.contains(&country)).map(|one| {
                    let swan = &rules.swans[usize::from(one.swan)];
                    let looked = one.looked.contains(&country);
                    json!({
                        "swan": one.swan, "place": name(one.place), "since": one.since.days(), "state": one.state, "looked": looked, "ready": one.ready.contains(&country),
                        "title": both(&swan.pt, &swan.en), "text": if one.state == 1 { both(&swan.came_pt, &swan.came_en) } else { both(&swan.sign_pt, &swan.sign_en) },
                        // Only who sent somebody to look knows.
                        "real": looked.then_some(one.real), "due": (looked && one.real).then_some(one.due.days()),
                    })
                }).collect::<Vec<_>>(),
                "projects": rules.projects.iter().map(|one| both(&one.pt, &one.en)).collect::<Vec<_>>(),
                "works": planet.works.iter().map(|one| json!({ "country": name(one.country), "project": one.project, "done": one.done, "since": one.since.days(), "mine": one.country == country })).collect::<Vec<_>>(),
                "order": planet.order.iter().take(10).map(|one| json!({ "country": name(one.country), "weight": one.weight, "before": one.before })).collect::<Vec<_>>(),
                "moneys": MONEYS.iter().zip(&planet.moneys).map(|(id, share)| json!({ "id": id, "share": share })).collect::<Vec<_>>(),
                "tools": TOOLS.iter().zip(&planet.tools).map(|(id, share)| json!({ "id": id, "share": share })).collect::<Vec<_>>(),
                "chains": planet.chains.iter().filter(|one| one.hurt == country || one.port == country || !one.fixed).map(|one| json!({
                    "port": name(one.port), "hurt": name(one.hurt), "days": today - one.since.days(), "open": !one.fixed && today < one.until.days(), "mine": one.hurt == country,
                })).collect::<Vec<_>>(),
                "themes": rules.themes.iter().map(|one| both(&one.pt, &one.en)).collect::<Vec<_>>(),
                "summit": planet.summits.iter().rev().find(|one| one.host == country).map(|one| json!({
                    "theme": one.theme, "round": one.round, "state": one.state, "since": one.since.days(),
                    "clauses": (0..CLAUSES).map(|at| {
                        let clause = &rules.themes[usize::from(one.theme)].clauses[at];
                        json!({ "text": both(&clause.pt, &clause.en), "closed": one.closed[at], "hope": Planet::chance_of(one, at as u8) })
                    }).collect::<Vec<_>>(),
                    "guests": one.guests.iter().map(|guest| {
                        let person = state.offices.holder(geography, Place::Country(guest.country)).map(|(person, ..)| crate::people::card(world, person));
                        json!({ "country": name(guest.country), "who": person, "mood": match guest.mood { ..25 => 0, 25..50 => 1, 50..75 => 2, _ => 3 }, "wants": guest.wants })
                    }).collect::<Vec<_>>(),
                })),
                "own": planet.ours(country).map(|ours| {
                    let own = &rules.own[usize::from(ours.own)];
                    json!({
                        "id": own.id, "title": both(&own.pt, &own.en), "sub": both(&own.sub_pt, &own.sub_en),
                        "gauges": own.gauges.iter().zip(&ours.gauges).map(|(gauge, now)| json!({ "name": both(&gauge.pt, &gauge.en), "now": now, "low": (*now < 20).then(|| both(&gauge.low_pt, &gauge.low_en)) })).collect::<Vec<_>>(),
                        "acts": own.acts.iter().zip(&ours.used).map(|(act, &used)| json!({
                            "name": both(&act.pt, &act.en), "hint": both(&act.hint_pt, &act.hint_en), "price": act.price, "gauges": act.gauges, "ready": used == 0 || today - used >= 60,
                        })).collect::<Vec<_>>(),
                    })
                }),
                "secrets": SECRETS.iter().enumerate().map(|(at, id)| {
                    let (works, found) = Planet::odds_of(at as u8, false);
                    json!({ "id": id, "works": works, "found": found, "price": prices[at] })
                }).collect::<Vec<_>>(),
                "going": planet.secrets.iter().rev().filter(|one| one.country == country).take(6).map(|one| json!({
                    "target": name(one.target), "kind": one.kind, "since": one.since.days(), "due": one.due.days(), "state": one.state, "strong": strong(one.target),
                })).collect::<Vec<_>>(),
            })
        })
    }

    pub(crate) fn decide_far(&self, arguments: &Value) -> Result<Value> {
        let order: PlanetOrder = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.decide_far(&order))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }
}
