//! What the screen of culture, sport and tourism shows.

use serde_json::{Value, json};
use sp_core::random::stream;
use sp_core::{CountryId, MunicipalityId, ONE, Place, RegionId, part, ratio, scale};
use sp_culture::rules::NONE;
use sp_culture::{Custom, culture_rules, cup, month};
use sp_engine::World;
use sp_society::Service;

use crate::economy::{Months, OfCountry, alive, money_of};
use crate::figures::percent;
use crate::places::name;
use crate::{Result, Session};

fn place(world: &World, country: CountryId) -> Value {
    name(world.geography(), Place::Country(country))
}

/// A visitor goes where there are people to receive them, streets without fear and something to see.
fn regions(world: &World, country: CountryId, visitors: i64) -> Vec<Value> {
    let (geography, state) = (world.geography(), world.state());
    let mut weights: Vec<(u64, usize)> = geography
        .regions_of(country)
        .map(|region| {
            let towns = geography.municipalities_of_region(RegionId::from_index(region));
            let people = state.population.of_towns(towns.clone());
            let social = world.social(country, towns);
            let calm = (1_400 - social.violence).clamp(200, 1_400) as u64;
            (people.isqrt() * social.development.max(1) as u64 * calm / 1_000, region)
        })
        .collect();
    let all: u64 = weights.iter().map(|&(weight, _)| weight).sum::<u64>().max(1);
    weights.sort_by_key(|&(weight, region)| (std::cmp::Reverse(weight), region));
    weights
        .into_iter()
        .take(5)
        .map(|(weight, region)| {
            json!({ "region": name(geography, Place::Region(RegionId::from_index(region))), "visitors": scale(visitors, weight as i64, all as i64) })
        })
        .collect()
}

/// The clubs of the four largest cities: which name each one has never changes.
fn clubs(world: &World, country: CountryId) -> Vec<Value> {
    let (geography, state) = (world.geography(), world.state());
    let people = |town: usize| state.population.of(MunicipalityId::from_index(town));
    let mut towns: Vec<usize> = geography.municipalities_of(country).collect();
    towns.sort_by_key(|&town| (std::cmp::Reverse(people(town)), town));
    let names = culture_rules().clubs.pt.len();
    towns
        .into_iter()
        .take(4)
        .filter(|&town| people(town) > 20_000)
        .map(|town| {
            let mut random =
                sp_core::Random::new(world.seed(), stream::CULTURE, town as u32 | 1 << 31, world.start());
            let (which, loved) = (random.below(names as u32), 28 + i64::from(random.below(34)));
            let near = geography.municipalities.regions[town];
            let around = state.population.of_towns(geography.municipalities_of_region(near)) as i64;
            json!({ "town": name(geography, Place::Municipality(MunicipalityId::from_index(town))), "which": which, "fans": around * loved / 100 })
        })
        .collect()
}

impl Session {
    pub(crate) fn culture(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let life = &state.culture.lives[country.index()];
            let nation = &state.economy.nations[country.index()];
            let climate = &state.society.climates[country.index()];
            let months = Months::new(world, country);
            let offer = |service: Service| i64::from(climate.average.offer[service.index()]) as f64 / 10.0;
            let year = scale(nation.year(), ONE, nation.worth.max(1)).max(1);
            let rich = year / nation.people.max(1) / 100_000;
            let receives = life.visitors * month::spends(rich);
            let teams = state.culture.qualified();
            let chance = cup::chances(&teams).into_iter().find(|&(one, _)| one == country).map_or(0, |(_, chance)| chance);
            let rules = culture_rules();
            let today = world.today();
            let next = (today.year()..).filter(|year| (year - rules.cup.first).rem_euclid(rules.cup.every) == 0)
                .filter_map(|year| sp_core::Date::new(year, rules.cup.month, rules.cup.day)).find(|&day| day >= today);
            let last = state.culture.cup.as_ref();
            let culture: Vec<Value> = life.jobs(nation.people).iter().zip(life.culture)
                .map(|(jobs, level)| json!({ "jobs": jobs, "level": level, "money": months.here(scale(nation.year(), level, 300_000)) })).collect();
            let faiths: Vec<Value> = (0..life.faiths.len()).map(|at| json!({
                "share": life.faiths[at] as f64 / 10.0, "trust": (at != NONE).then_some(life.trust[at] / 10), "met": life.met[at].map(sp_core::Date::days) })).collect();
            let shops = |ago: usize| months.ago(sp_engine::Series::Consumption, ago);
            Ok(json!({
                "place": place(world, country), "mine": state.governments.is_mine(country), "coin": money_of(world, country)["code"],
                "pride": life.pride / 10, "prideBefore": life.pride_before / 10, "visitors": life.visitors, "visitorsBefore": life.visitors_before,
                "weight": percent(ratio(receives, year)), "receives": crate::figures::dollars(receives),
                "sport": { "team": life.team, "rank": teams.iter().position(|&(one, _)| one == country).map(|at| at + 1), "chance": chance as f64 / 10.0, "titles": life.titles,
                    "next": next.map(sp_core::Date::days), "clubs": clubs(world, country),
                    "last": last.map(|cup| json!({ "day": cup.day.days(), "event": cup.event.0, "best": cup.best.iter().map(|&one| place(world, one)).collect::<Vec<_>>(), "received": cup.received,
                        "fresh": cup.best.contains(&country) && today.days() - cup.day.days() <= 45 })) },
                "tourism": { "campaign": life.campaign, "open": life.open, "regions": regions(world, country, life.visitors), "cost": months.here(scale(nation.year(), life.campaign, 400_000)) },
                "culture": culture, "faiths": faiths,
                "rents": life.rents.iter().rev().map(|&(rent, wage)| [rent as f64 / 10.0, wage as f64 / 10.0]).collect::<Vec<_>>(), "homes": offer(Service::Housing),
                "shops": { "sales": (months.count() > 12).then(|| percent(ratio(shops(0), shops(12).max(1)) - ONE)), "confidence": part(50, nation.confidence.clamp(0, 2 * ONE)),
                    "internet": offer(Service::Internet), "signal": life.signal as f64 / 10.0, "online": life.online as f64 / 10.0, "traffic": life.traffic, "transport": offer(Service::Transport) },
            }))
        })?
    }

    pub(crate) fn custom(&self, arguments: &Value) -> Result<Value> {
        let custom: Custom = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be decided: {why}."))?;
        self.answered(|world| world.custom(&custom))
    }
}
