//! What the screens of science, environment, markets, the company, a post abroad, forecasts and advisers show.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, ONE, Place, RegionId, part, ratio, scale};
use sp_economy::Area;
use sp_engine::World;
use sp_engine::counsel::{self, Ask};
use sp_engine::forecast::{self, Forecast, Idea};
use sp_engine::sandbox::Tool;
use sp_geopolitics::ties::pair;
use sp_institutions::Hands;
use sp_markets::firm::dial;
use sp_markets::portfolio::asset;
use sp_markets::{Price, Venture, market_rules, posting, prices};
use sp_progress::nature::{WARMING, chance_in_year};
use sp_progress::rules::{DANGERS, danger, rule};
use sp_progress::{Plan, progress_rules, science};

use crate::economy::{Months, OfCountry, alive, company, money_of};
use crate::figures::{dollars, percent};
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

pub fn rules() -> Value {
    json!({ "progress": progress_rules(), "markets": market_rules(), "culture": sp_culture::culture_rules() })
}

/// What a day of a copy costs in one thread of this computer, in microseconds. The first forecast corrects it.
static COPY_DAY: AtomicU32 = AtomicU32::new(24_000);

/// How long a forecast takes with every thread, in microseconds of each day of each copy.
fn pace() -> u32 {
    COPY_DAY.load(Ordering::Relaxed) / rayon::current_num_threads().max(1) as u32
}

/// The neighbour that a country trusts the least: who a war at the border would be with.
fn neighbour(world: &World, own: CountryId) -> Option<u32> {
    let ties = &world.state().affairs.ties;
    world
        .geography()
        .country_ids()
        .filter(|&other| other != own && ties.near[pair(own, other)] == 2)
        .filter(|&other| world.state().economy.nations[other.index()].active)
        .min_by_key(|&other| (ties.trust[pair(own, other)], other))
        .map(|other| other.0)
}

/// A forecast that is running, or its answer.
#[derive(Clone)]
pub struct Job {
    pub done: Arc<AtomicU32>,
    pub stop: Arc<AtomicBool>,
    pub copies: u32,
    /// How many days all of them live together.
    pub days: u32,
    pub answer: Arc<std::sync::Mutex<Option<std::result::Result<Forecast, String>>>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdeaOf {
    country: u32,
    #[serde(default)]
    changes: Vec<Tool>,
    years: u32,
    copies: u32,
}

#[derive(Deserialize)]
pub struct AssetOf {
    kind: u8,
    which: u32,
}

/// Something asked to an adviser: one of the questions of the list, or words of the player.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskOf {
    body: u8,
    question: Option<String>,
    #[serde(default)]
    text: String,
}

fn place(world: &World, country: CountryId) -> Value {
    name(world.geography(), Place::Country(country))
}

fn region(world: &World, region: usize) -> Value {
    name(world.geography(), Place::Region(RegionId::from_index(region)))
}

/// A price as a screen shows it: today, how much it moved in a day, a month and a year, and its two lines, the oldest first.
fn price(one: &Price, here: impl Fn(i64) -> f64) -> Value {
    let line = |values: &[i64]| values.iter().rev().map(|&value| here(value)).collect::<Vec<_>>();
    json!({ "now": here(one.now), "day": percent(one.moved(1)), "month": percent(one.moved(30)), "year": percent(one.moved_months(12)), "days": line(&one.days), "months": line(&one.months) })
}

/// What advisers can be asked, the ministry that knows about it, and the words that lead to it in the two languages of the game.
const QUESTIONS: [(&str, u8, &[&str]); 12] = [
    ("prices", 2, &["inflaç", "preço", "inflation", "price"]),
    ("debt", 2, &["dívida", "divida", "contas", "debt", "deficit", "déficit", "budget", "orçamento"]),
    ("wage", 12, &["salário", "salario", "mínimo", "wage"]),
    ("jobs", 12, &["emprego", "desemprego", "job", "unemploy"]),
    ("base", 1, &["voto", "base", "partido", "congresso", "parlamento", "vote", "party", "parliament"]),
    ("support", 1, &["popular", "apoio", "aprov", "support", "approval"]),
    ("court", 3, &["justiça", "justica", "tribunal", "supremo", "processo", "court", "case", "legal"]),
    ("war", 8, &["guerra", "exército", "exercito", "defesa", "militar", "war", "army", "defence"]),
    ("abroad", 9, &["exterior", "acordo", "diploma", "aliad", "abroad", "treaty", "ally"]),
    ("health", 4, &["saúde", "saude", "hospital", "doença", "epidemia", "vacina", "health", "disease"]),
    ("nature", 10, &["clima", "desmat", "floresta", "enchente", "seca", "climate", "forest", "flood", "drought"]),
    ("railway", 7, &["ferrovia", "obra", "estrada", "trem", "porto", "railway", "road", "work"]),
];

/// The question of the list that some words ask about.
fn understand(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    QUESTIONS
        .iter()
        .map(|(id, _, words)| (words.iter().filter(|word| text.contains(**word)).count(), *id))
        .filter(|&(count, _)| count > 0)
        .max_by_key(|&(count, _)| count)
        .map(|(_, id)| id)
}

/// A number that somebody quotes: what it is, how it is written, and where it can be checked.
fn fact(key: &str, value: f64, unit: &str, source: &str, route: &str) -> Value {
    json!({ "key": key, "value": value, "unit": unit, "source": source, "route": route })
}

impl Session {
    fn hands<T>(&self, work: impl FnOnce(&sp_markets::Markets, &Hands<'_, '_>) -> T) -> Result<T> {
        self.play()?.change(|world| world.with_markets(|markets, _, hands| work(markets, hands)))
    }

    /// What a country knows how to make, who researches, and the race with the others.
    pub(crate) fn science(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let all = &world.state().progress;
            let one = &all.knowhow[country.index()];
            let nation = &world.state().economy.nations[country.index()];
            let months = Months::new(world, country);
            let lived: Vec<CountryId> =
                world.geography().country_ids().filter(|&id| world.state().economy.nations[id.index()].active).collect();
            let average = lived.iter().map(|id| all.knowhow[id.index()].invest).sum::<i64>() / lived.len().max(1) as i64;
            let mut race: Vec<CountryId> = lived.clone();
            race.sort_by_key(|id| all.knowhow[id.index()].place);
            let mut race: Vec<CountryId> = race.into_iter().take(5).collect();
            if !race.contains(&country) {
                race.pop();
                race.push(country);
            }
            let technologies: Vec<Value> = progress_rules().technologies.iter().enumerate().map(|(at, rule)| {
                let level = one.levels[at];
                let pushed = one.picks.contains(&(at as u8));
                let mut rivals: Vec<(i64, CountryId)> = lived.iter().filter(|&&id| id != country)
                    .map(|&id| (all.knowhow[id.index()].levels[at], id)).filter(|&(other, _)| other < science::MASTERED && other > 0).collect();
                rivals.sort_by_key(|&(other, id)| ((other - level).abs(), id));
                // The pace of the last months cannot be known, so it is worked out from what a month of this country gives.
                let step = (science::MASTERED * one.mark * 10 / 1000 / rule.months * if pushed { 3 } else { 1 }).max(1);
                json!({ "at": at, "level": percent(level * 1000), "state": if one.has(at) { "done" } else if one.may(at) { "open" } else { "closed" }, "pushed": pushed,
                    "since": one.since[at].map(sp_core::Date::days), "months": ((science::MASTERED - level) / step).clamp(1, 600), "gain": rule.gain as f64 / 1000.0,
                    "jobs": part(nation.jobs()[rule.sector], rule.jobs * 1000), "first": all.firsts[at].map(|first| json!({ "place": place(world, first.country), "day": first.day.days(), "event": first.event.0 })),
                    "rivals": rivals.into_iter().take(2).map(|(_, id)| place(world, id)).collect::<Vec<_>>(), "known": lived.iter().filter(|id| all.knowhow[id.index()].has(at)).count() })
            }).collect();
            Ok(json!({
                "place": place(world, country), "mine": world.state().governments.is_mine(country), "coin": money_of(world, country)["code"], "invest": percent(one.invest), "average": percent(average), "people": one.people,
                "patents": one.patents[0], "patentsBefore": one.patents[1], "rank": one.place, "mark": one.mark, "technologies": technologies,
                "public": months.here(nation.areas[Area::Science.index()]), "grants": one.grants, "technical": one.technical, "back": one.back,
                "left": one.left, "went": one.went.iter().map(|&(id, share)| json!({ "place": place(world, id), "share": share })).collect::<Vec<_>>(),
                "centres": science::centres(&world.view(), one, country).into_iter().take(5).map(|centre| json!({ "region": region(world, centre.region as usize), "area": centre.area, "strength": centre.strength })).collect::<Vec<_>>(),
                "race": race.into_iter().map(|id| json!({ "place": place(world, id), "mark": all.knowhow[id.index()].mark, "rank": all.knowhow[id.index()].place })).collect::<Vec<_>>(),
            }))
        })?
    }

    /// Forests, air, dangers and rules.
    pub(crate) fn environment(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let all = &state.progress;
            let land = &all.nature[country.index()];
            let months = Months::new(world, country);
            let regions = geography.regions_of(country);
            let nation = &state.economy.nations[country.index()];
            // Of each danger, the region where it is the most likely.
            let mut risks: Vec<(i64, u8, usize)> = (0..DANGERS as u8).filter_map(|kind| {
                regions.clone().filter(|&at| state.population.of_towns(geography.municipalities_of_region(RegionId::from_index(at))) > 0)
                    .map(|at| (chance_in_year(&all.lands, regions.len(), at, kind, all.warming), kind, at)).max_by_key(|&(chance, _, at)| (chance, std::cmp::Reverse(at)))
            }).collect();
            risks.sort_by_key(|&(chance, kind, _)| (std::cmp::Reverse(chance), kind));
            let dangers: Vec<Value> = risks.into_iter().take(6).map(|(chance, kind, at)| {
                let people = state.population.of_towns(geography.municipalities_of_region(RegionId::from_index(at))) as i64;
                let year = scale(nation.year(), people, nation.people.max(1));
                json!({ "kind": kind, "region": region(world, at), "chance": chance, "cost": months.here(scale(year, progress_rules().dangers[usize::from(kind)].damage / 2, 2_600)) })
            }).collect();
            let forest: i64 = regions.clone().map(|at| i64::from(all.lands.forest[at])).sum::<i64>().max(1);
            let cleared: Vec<Value> = regions.clone().map(|at| {
                let share = i64::from(all.lands.forest[at]);
                json!({ "region": at, "level": (share * 100 * regions.len() as i64 / forest).min(300) * land.cleared * 500 / land.forest.max(1), "fire": sp_progress::nature::risk(&all.lands, at, danger::FIRE, all.warming) })
            }).collect();
            // Three ways the world may go until 2050: less than today, as today, and more.
            let year = world.today().year();
            let path = |percent_of: i64| (year..=2050).map(|then| (all.warming + i64::from(then - year) * 26 * percent_of / 100) as f64 / 1000.0).collect::<Vec<_>>();
            let recent: Vec<Value> = all.since(geography, country, world.today().plus_days(-540)).into_iter().take(8).map(|one| json!({
                "number": one.number, "kind": one.kind, "region": region(world, one.region as usize), "day": one.day.days(), "strength": one.strength / 10, "dead": one.dead, "homeless": one.homeless, "cost": months.here(one.cost), "event": one.event.0 })).collect();
            let minister = state.governments.nations[country.index()].ministries.iter().find(|one| one.body == 10);
            let clean = state.affairs.postures[country.index()].energy.carbon;
            Ok(json!({
                "place": place(world, country), "mine": state.governments.is_mine(country), "coin": money_of(world, country)["code"],
                "cleared": land.cleared, "clearedBefore": land.cleared_before, "planted": land.planted, "forest": land.forest, "kept": ratio(land.forest, land.first_forest.max(1)) as f64 / 10_000.0,
                "emissions": land.emissions as f64 * 1000.0, "emissionsBefore": land.emissions_before as f64 * 1000.0, "first": land.first_emissions as f64 * 1000.0, "world": all.emissions as f64 * 1000.0,
                "warming": all.warming as f64 / 1000.0, "warmingBefore": all.past.iter().rev().nth(1).map_or(WARMING, |(_, value)| *value) as f64 / 1000.0, "recycled": land.recycled, "waste": land.waste, "rivers": land.rivers,
                "past": all.past.iter().map(|&(year, value)| json!([year, value as f64 / 1000.0])).collect::<Vec<_>>(), "paths": [path(45), path(100), path(150)], "year": year,
                "dangers": dangers, "regions": cleared, "recent": recent, "rules": land.rules, "price": dollars(all.price), "sells": land.sells, "sold": dollars(land.sold),
                "spare": (land.first_emissions * 97 / 100 - land.emissions).max(0) as f64 * 1000.0, "clean": (100 - clean / 9).clamp(0, 100), "goal": (100 - (land.emissions * 100 / land.first_emissions.max(1) - 55) * 100 / 45).clamp(0, 100),
                "inspectors": land.rules[rule::INSPECTORS] * nation.people / 7_000_000, "minister": minister.map(|one| json!({ "person": card(world, one.minister), "loyalty": one.loyalty })),
            }))
        })?
    }

    /// The disease of a country, region by region, and medicine outside the state.
    pub(crate) fn outbreak(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let months = Months::new(world, country);
            let nation = &state.economy.nations[country.index()];
            let care = state.progress.care[country.index()];
            let first = world.geography().regions_of(country).start;
            let one = state.progress.outbreaks.iter().find(|one| one.country == country);
            let costs: Vec<f64> = progress_rules().answers.iter().map(|answer| months.here(scale(nation.year(), answer.cost, 100_000))).collect();
            Ok(json!({
                "mine": state.governments.is_mine(country), "coin": money_of(world, country)["code"], "costs": costs,
                "plans": care.plans as f64 / 10.0, "medicines": care.medicines as f64 / 10.0, "research": care.research as f64 / 10.0,
                "outbreak": one.map(|one| {
                    let mut worst: Vec<(i64, usize)> = one.regions.iter().enumerate().map(|(at, &ill)| (ill, at)).collect();
                    worst.sort_by_key(|&(ill, at)| (std::cmp::Reverse(ill), at));
                    json!({ "illness": one.illness, "open": one.is_open(), "since": one.since.days(), "ended": one.ended.map(sp_core::Date::days), "pace": one.pace as f64 / 1000.0, "alert": one.alert(), "regions": one.regions.len(),
                        "weeks": one.weeks, "had": one.had, "dead": one.dead, "answers": one.answers.iter().map(|day| day.map(sp_core::Date::days)).collect::<Vec<_>>(), "event": one.event.0,
                        "worst": worst.into_iter().take(5).filter(|(ill, _)| *ill > 0).map(|(ill, at)| json!({ "region": region(world, first + at), "ill": ill as f64 / 100.0 })).collect::<Vec<_>>() })
                }),
            }))
        })?
    }

    /// The markets as somebody of a country sees them, and what the player owns.
    pub(crate) fn market(&self, of: OfCountry) -> Result<Value> {
        let country = CountryId(of.country);
        let owned = self.hands(|markets, hands| {
            let home = hands.home();
            markets
                .positions
                .iter()
                .map(|one| {
                    let price = home.and_then(|home| markets.price_of(hands, home, one.kind, one.which)).unwrap_or(0);
                    (*one, scale(one.units, price, ONE))
                })
                .collect::<Vec<_>>()
        })?;
        self.play()?.look(|world| {
            alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let markets = &state.markets;
            let here = &markets.markets[country.index()];
            let months = Months::new(world, country);
            let nation = &state.economy.nations[country.index()];
            let policy = state.economy.currency_of(geography, country).policy;
            let long = prices::long_rate(nation, policy);
            let usd = |cents: i64| dollars(cents);
            let home = state.elections.career.as_ref().map(|career| career.country(geography));
            let mine = home.map(|home| Months::new(world, home));
            let worth: i64 = owned.iter().map(|(_, value)| value).sum();
            let label = |kind: u8, which: u32| match kind {
                asset::SHARE => state.companies.list.get(which as usize).map_or(Value::Null, |one| company(world, which, one)),
                asset::MONEY => geography.countries.get(which as usize).map_or(Value::Null, |other| json!(geography.currencies[usize::from(other.currency)].code)),
                _ => Value::Null,
            };
            let money: Vec<Value> = ["US", "DE", "CN", "GB", "JP", "BR", "AR", "IN"].iter().filter_map(|code| geography.country_by_code(code)).filter(|&other| geography.country(other).currency != geography.country(country).currency).take(5)
                .map(|other| {
                    let own = Months::new(world, country);
                    let theirs = Months::new(world, other);
                    json!({ "which": other.0, "code": geography.currencies[usize::from(geography.country(other).currency)].code, "value": own.dollar(0) / theirs.dollar(0).max(1e-9) })
                }).collect();
            let career = state.elections.career.as_ref();
            Ok(json!({
                "place": place(world, country), "coin": money_of(world, country)["code"], "governs": state.governments.is_mine(country), "home": home == Some(country),
                "index": price(&here.index, |points| points as f64 / 100.0), "dollar": months.told_in_percent(|ago| months.dollar(ago)), "long": percent(long), "risk": nation.premium / 100,
                "shares": markets.of(country).map(|one| {
                    let mut told = price(&one.price, |cents| months.here(cents));
                    told["company"] = company(world, one.company, &state.companies.list[one.company as usize]);
                    told["which"] = json!(one.company);
                    told
                }).collect::<Vec<_>>(),
                "bonds": [json!({ "kind": asset::LINKED, "yield": percent(38_000 + nation.premium / 2) }), json!({ "kind": asset::FIXED, "yield": percent(long) })],
                "funds": market_rules().funds.iter().enumerate().map(|(at, fund)| {
                    let moved = [here.index.moved_months(12), long, here.property.moved_months(12) + 46_000];
                    json!({ "which": at, "yield": percent(moved.iter().zip(fund.mix).map(|(value, share)| value * share / 100).sum::<i64>() - fund.fee * 100) })
                }).collect::<Vec<_>>(),
                "property": price(&here.property, |points| points as f64 / 100.0),
                "goods": markets.goods.iter().enumerate().map(|(at, one)| { let mut told = price(one, usd); told["which"] = json!(at); told }).collect::<Vec<_>>(),
                "coins": markets.coins.iter().enumerate().map(|(at, one)| { let mut told = price(one, usd); told["which"] = json!(at); told }).collect::<Vec<_>>(),
                "money": money,
                "wealth": mine.as_ref().map(|mine| json!({ "coin": money_of(world, mine.country)["code"], "savings": mine.here(career.map_or(0, |career| career.savings)), "worth": mine.here(worth), "blind": markets.blind,
                    "past": markets.past.iter().rev().map(|&value| mine.here(value)).collect::<Vec<_>>(),
                    "positions": owned.iter().map(|(one, value)| json!({ "kind": one.kind, "which": one.which, "value": mine.here(*value), "paid": mine.here(one.paid), "of": label(one.kind, one.which) })).collect::<Vec<_>>() })),
            }))
        })?
    }

    /// One thing that is sold, up close.
    pub(crate) fn asset(&self, of: &AssetOf) -> Result<Value> {
        self.play()?.look(|world| {
            let markets = &world.state().markets;
            let home = world.state().elections.career.as_ref().map(|career| career.country(world.geography()));
            let usd = |cents: i64| dollars(cents);
            Ok(match of.kind {
                asset::SHARE => {
                    let one = markets
                        .listings
                        .iter()
                        .find(|one| one.company == of.which)
                        .ok_or("This company is not sold.")?;
                    let months = Months::new(world, one.country);
                    let mut told = price(&one.price, |cents| months.here(cents));
                    told["company"] = company(world, one.company, &world.state().companies.list[one.company as usize]);
                    told["coin"] = money_of(world, one.country)["code"].clone();
                    told
                }
                asset::GOOD => price(markets.goods.get(of.which as usize).ok_or("There is no such good.")?, usd),
                asset::COIN => price(markets.coins.get(of.which as usize).ok_or("There is no such coin.")?, usd),
                asset::PROPERTY | asset::LINKED | asset::FIXED => {
                    let market = &markets.markets[home.ok_or("Nobody plays in this world.")?.index()];
                    price(
                        match of.kind {
                            asset::PROPERTY => &market.property,
                            asset::LINKED => &market.linked,
                            _ => &market.fixed,
                        },
                        |points| points as f64 / 100.0,
                    )
                }
                _ => return Err("This has no line of its own.".into()),
            })
        })?
    }

    /// The company of the player.
    pub(crate) fn firm(&self) -> Result<Value> {
        let demand = self.hands(|markets, hands| markets.firm.as_ref().map(|firm| markets.demand(hands, firm)))?;
        self.play()?.look(|world| {
            let (geography, state) = (world.geography(), world.state());
            let career = state.elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let country = career.country(geography);
            let months = Months::new(world, country);
            let nation = &state.economy.nations[country.index()];
            let first = nation.average_wage() * 2;
            let Some(firm) = &state.markets.firm else {
                return Ok(json!({ "coin": money_of(world, country)["code"], "person": card(world, career.person), "firm": null, "cost": months.here(first), "savings": months.here(career.savings), "governs": state.governments.is_mine(country), "home": name(geography, Place::Municipality(career.home)) }));
            };
            let (sold, spent) = firm.year();
            let own_region = geography.municipalities.regions[career.home.index()];
            let people = state.population.of_towns(geography.municipalities_of_region(own_region)) as i64;
            let all = nation.output.iter().sum::<i64>().max(1);
            let market = scale(scale(nation.year(), nation.output[usize::from(firm.sector)], all), people, nation.people.max(1)).max(1);
            let mut rivals: Vec<(i64, u32)> = state.companies.of(country).filter(|(_, one)| one.sector == firm.sector).map(|(at, one)| (one.revenue, at)).collect();
            rivals.sort_by_key(|&(revenue, at)| (std::cmp::Reverse(revenue), at));
            let sector = scale(nation.year(), nation.output[usize::from(firm.sector)], all).max(1);
            let conflict = state.governments.me.is_some();
            Ok(json!({
                "coin": money_of(world, country)["code"], "person": card(world, career.person), "savings": months.here(career.savings), "governs": state.governments.is_mine(country), "serves": conflict, "home": name(geography, Place::Municipality(career.home)), "cost": months.here(first),
                "firm": {
                    "name": firm.name, "sector": firm.sector, "founded": firm.founded.days(), "own": firm.own() as f64 / 10.0, "value": months.here(firm.value()), "staff": firm.staff(), "cash": months.here(firm.cash), "debt": months.here(firm.debt), "risk": firm.risk(),
                    "brand": firm.brand, "quality": firm.quality, "month": firm.months.first().map(|&(sold, spent)| [months.here(sold), months.here(sold - spent)]), "before": firm.months.get(1).map(|&(sold, spent)| [months.here(sold), months.here(sold - spent)]),
                    "year": [months.here(sold), months.here(spent)], "months": firm.months.iter().rev().map(|&(sold, spent)| json!([months.here(sold), months.here(spent)])).collect::<Vec<_>>(), "share": percent(ratio(sold, market)),
                    "dials": firm.dials, "least": dial::LEAST, "most": dial::MOST, "wage": months.here(nation.average_wage() / 12), "demand": demand.map(|demand| percent(ratio(demand, firm.capacity().max(1)))), "capacity": months.here(firm.capacity()),
                    "partners": firm.partners.iter().map(|one| json!({ "person": card(world, one.person), "share": one.share as f64 / 10.0, "mood": one.mood, "since": one.since.days(), "asks": months.here(part(firm.value(), one.share * 1000) * (90 + one.mood / 2) / 100) })).collect::<Vec<_>>(),
                    "branches": firm.branches.iter().map(|one| json!({ "place": name(geography, Place::Municipality(one.town)), "staff": one.staff, "share": percent(ratio(one.capacity, firm.capacity().max(1))), "since": one.since.days() })).collect::<Vec<_>>(),
                    "branchCost": months.here(branch_cost(nation.average_wage())), "rivals": rivals.into_iter().take(3).map(|(revenue, at)| json!({ "company": company(world, at, &state.companies.list[at as usize]), "share": percent(ratio(revenue, sector)) })).collect::<Vec<_>>(),
                    "chances": firm.chances.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "value": months.here(one.value), "until": one.until.days() })).collect::<Vec<_>>(),
                    "contracts": months.here(firm.contracts.iter().map(|(value, _)| value).sum()), "limit": months.here((firm.capacity() * 4 / 10 - firm.debt).max(0)),
                },
            }))
        })?
    }

    /// The post of a diplomat.
    pub(crate) fn posting(&self) -> Result<Value> {
        let chances = self.hands(|markets, hands| {
            let (home, post) = (hands.home()?, markets.posting.as_ref()?);
            Some(
                (0..market_rules().missions.len() as u8)
                    .map(|kind| posting::chance(hands, home, post.host, kind))
                    .collect::<Vec<_>>(),
            )
        })?;
        self.play()?.look(|world| {
            let state = world.state();
            let home = state.elections.career.as_ref().map(|career| career.country(world.geography())).ok_or("Nobody plays in this world.")?;
            let diplomat = state.lives.work.as_ref().and_then(|work| work.job).is_some_and(|job| job.post.profession == sp_markets::step::DIPLOMACY);
            Ok(json!({ "diplomat": diplomat, "posting": state.markets.posting.as_ref().map(|one| json!({
                "host": place(world, one.host), "since": one.since.days(), "done": one.done, "chances": chances, "trust": state.affairs.ties.trust(home, one.host) as f64 / 10.0,
                "mission": one.mission.map(|mission| json!({ "kind": mission.kind, "due": mission.due.days(), "chance": mission.chance })) })) }))
        })?
    }

    /// Begins to test an idea in copies of the game. The game goes on while they live.
    pub(crate) fn begin_forecast(&self, of: IdeaOf) -> Result<Value> {
        let play = self.play()?;
        let world = play.look(|world| alive(world, of.country).map(|_| world.twin()))??;
        let copies = of.copies.clamp(3, forecast::MOST_COPIES);
        if of.changes.len() > 16 {
            return Err("There is too much to change at once.".into());
        }
        let idea = Idea { changes: of.changes, years: of.years, copies };
        let days = forecast::days_of(&idea);
        let job = Job { done: Arc::default(), stop: Arc::default(), copies, days, answer: Arc::default() };
        play.set_forecast(Some(job.clone()));
        let country = CountryId(of.country);
        std::thread::Builder::new()
            .name("forecast".into())
            .spawn(move || {
                let began = std::time::Instant::now();
                let days = u128::from(forecast::days_of(&idea));
                let answer = match forecast::run(&world, country, &idea, &job.done, &job.stop) {
                    Ok(Some(told)) => {
                        let cost = began.elapsed().as_micros() * rayon::current_num_threads() as u128 / days;
                        COPY_DAY.store(cost.clamp(1_000, 500_000) as u32, Ordering::Relaxed);
                        Ok(told)
                    }
                    Ok(None) => return,
                    Err(why) => Err(json!(why).as_str().unwrap_or("notNow").to_owned()),
                };
                *job.answer.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(answer);
            })
            .map_err(|why| format!("The copies could not begin: {why}."))?;
        Ok(json!({ "copies": copies }))
    }

    /// How far the copies are and what they say when they end, with what is needed to ask for others.
    pub(crate) fn forecast(&self, of: OfCountry) -> Result<Value> {
        let mut told = self.twins()?;
        told["pace"] = json!(pace());
        told["neighbour"] =
            self.play()?.look(|world| alive(world, of.country).map(|own| json!(neighbour(world, own))))??;
        Ok(told)
    }

    fn twins(&self) -> Result<Value> {
        let play = self.play()?;
        let Some(job) = play.forecast() else { return Ok(json!({ "running": false, "answer": null })) };
        let answer = job.answer.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let done = job.done.load(Ordering::Relaxed) as f64 * 100.0 / f64::from(job.days.max(1));
        let answer = match answer {
            None => return Ok(json!({ "running": true, "done": done, "copies": job.copies, "answer": null })),
            Some(Err(why)) => return Ok(json!({ "running": false, "refused": why, "answer": null })),
            Some(Ok(answer)) => answer,
        };
        play.look(|world| {
            let months = Months::new(world, answer.country);
            let dollar = months.dollar(0) / world.state().economy.nations[answer.country.index()].worth.max(1) as f64;
            // The first four tracks and poverty are percents. The product is against today, and a dollar has its price.
            let told = |track: usize, value: i64| if track == forecast::Track::Dollar as usize { value as f64 * dollar } else { percent(value) };
            let fans: Vec<Vec<[f64; 3]>> = answer.fans.iter().enumerate().map(|(track, fan)| fan.iter().map(|one| one.map(|value| told(track, value))).collect()).collect();
            let past = |series: usize| -> Vec<f64> {
                (0..months.count().min(25)).rev().map(|ago| match series {
                    0 => months.idle(ago),
                    1 => percent(months.ago(sp_engine::Series::Inflation, ago)),
                    2 => months.debt(ago),
                    _ => percent(months.ago(sp_engine::Series::Approval, ago)),
                }).collect()
            };
            json!({ "running": false, "answer": { "place": place(world, answer.country), "coin": money_of(world, answer.country)["code"], "years": answer.years, "copies": answer.copies, "fans": fans, "past": (0..4).map(past).collect::<Vec<_>>(),
                "moved": answer.moved.map(|moved| moved.iter().enumerate().map(|(track, one)| one.map(|value| told(track, value))).collect::<Vec<_>>()), "counts": answer.counts, "confidence": forecast::confidence(&answer),
                "oil": dollars(world.state().markets.goods[0].now), "today": world.today().days() } })
        })
    }

    pub(crate) fn stop_forecast(&self) -> Result<Value> {
        self.play()?.set_forecast(None);
        Ok(json!({ "running": false }))
    }

    /// Who gives advice: the ministers of the player, with what they know and how often they were right.
    pub(crate) fn advisers(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let me = state.governments.me.as_ref();
            let country = me.map(|me| me.country(world.geography())).filter(|&country| state.governments.is_mine(country));
            let Some(country) = country else { return Ok(json!({ "advisers": [], "questions": [] })) };
            let government = &state.governments.nations[country.index()];
            let head = state.offices.holder(world.geography(), Place::Country(country)).map(|(person, ..)| person);
            let ideas = head.map(|head| world.view().traits(head).beliefs);
            let known: BTreeSet<u8> = QUESTIONS.iter().map(|(_, body, _)| *body).collect();
            let advisers: Vec<Value> = government.ministries.iter().filter(|one| known.contains(&one.body)).map(|one| {
                let traits = world.view().traits(one.minister);
                let told: Vec<_> = state.counsel.iter().filter(|advice| advice.who == one.minister).collect();
                let judged: Vec<bool> = told.iter().filter_map(|advice| advice.right()).collect();
                let far = ideas.map_or(0, |ideas| ideas.iter().zip(traits.beliefs).map(|(&own, theirs)| (i64::from(own) - i64::from(theirs)).abs()).sum::<i64>() / 4);
                json!({ "body": one.body, "person": card(world, one.minister), "skill": one.skill, "loyalty": one.loyalty, "agrees": (100 - far * 13 / 10).clamp(0, 100), "goals": traits.goals,
                    // Until somebody was judged enough times, what they know is what can be expected of them.
                    "right": (judged.len() >= 3).then(|| judged.iter().filter(|&&right| right).count() * 100 / judged.len()), "expected": (28 + i64::from(one.skill) * 6 / 10).min(94),
                    "told": told.iter().take(6).map(|advice| json!({ "topic": advice.topic, "day": advice.day.days(), "due": advice.due.days(), "now": percent(advice.now), "said": percent(advice.said), "real": advice.real.map(percent), "right": advice.right() })).collect::<Vec<_>>() })
            }).collect();
            Ok(json!({ "advisers": advisers, "questions": QUESTIONS.iter().filter(|(_, body, _)| government.ministries.iter().any(|one| one.body == *body)).map(|(id, body, _)| json!({ "id": id, "body": body })).collect::<Vec<_>>() }))
        })?
    }

    /// Answers with numbers of the game, each one with where it can be checked. What a government does not know, the adviser says that they do not know.
    pub(crate) fn advise(&self, of: &AskOf) -> Result<Value> {
        let question = of
            .question
            .as_deref()
            .and_then(|wanted| QUESTIONS.iter().map(|(id, ..)| *id).find(|id| *id == wanted))
            .or_else(|| understand(&of.text));
        let Some(question) = question else { return Ok(json!({ "answer": "unknown", "body": of.body, "facts": [] })) };
        let owner = QUESTIONS.iter().find(|(id, ..)| *id == question).map_or(of.body, |(_, body, _)| *body);
        self.play()?.look(|world| {
            let state = world.state();
            let me = state.governments.me.as_ref().ok_or("There is no government to ask.")?;
            let country = me.country(world.geography());
            let government = &state.governments.nations[country.index()];
            let minister = government.ministries.iter().find(|one| one.body == owner);
            let Some(minister) = minister else { return Ok(json!({ "answer": "nobody", "body": owner, "facts": [] })) };
            let months = Months::new(world, country);
            let nation = &state.economy.nations[country.index()];
            let climate = &state.society.climates[country.index()];
            let measured = |topic: u8, ago: usize| percent(counsel::measure(world, country, topic, ago));
            let seats = |house: usize| (i64::from(government.parliament.inside(house)), i64::from(government.parliament.members(house)));
            let facts: Vec<Value> = match question {
                "prices" => vec![
                    fact("inflation", measured(0, 0), "percent", "economy", "/indicator/inflation"),
                    fact("inflationBefore", measured(0, 12), "percent", "economy", "/indicator/inflation"),
                    fact("policy", percent(state.economy.currency_of(world.geography(), country).policy), "percent", "bank", "/bank"),
                    fact("expected", percent(nation.expected), "percent", "bank", "/bank"),
                ],
                "debt" => vec![
                    fact("debt", months.debt(0), "percent", "budget", "/budget"),
                    fact("deficit", months.here(nation.deficit() * 12), "money", "budget", "/budget"),
                    fact("interest", months.here(nation.interest() * 12), "money", "budget", "/budget"),
                    fact("debtRate", percent(nation.debt_rate), "percent", "budget", "/budget"),
                ],
                "wage" => {
                    let retired = climate.sizes[5];
                    vec![
                        fact("leastWage", months.here(nation.least_wage()) / 12.0, "money", "economy", "/indicator/leastWage"),
                        fact("averageWage", months.here(nation.average_wage()) / 12.0, "money", "economy", "/economy"),
                        fact("retired", retired as f64, "people", "society", "/society"),
                        // One in a hundred more, for the ones who receive the least from the state.
                        fact("onePercent", months.here(scale(nation.least_wage(), retired, 200)), "money", "budget", "/laws/40"),
                    ]
                }
                "jobs" => vec![
                    fact("idle", measured(1, 0), "percent", "economy", "/indicator/idle"),
                    fact("idleBefore", measured(1, 12), "percent", "economy", "/indicator/idle"),
                    fact("without", (nation.force - nation.employed).max(0) as f64, "people", "economy", "/economy"),
                    fact("confidence", percent(nation.confidence), "percent", "economy", "/economy"),
                ],
                "base" => {
                    let ((inside, all), (upper, members)) = (seats(0), seats(1));
                    vec![
                        fact("inside", inside as f64, "seats", "parliament", "/cabinet"),
                        fact("needed", (all / 2 + 1) as f64, "seats", "parliament", "/cabinet"),
                        fact("upper", upper as f64, "seats", "parliament", "/cabinet"),
                        fact("upperAll", members as f64, "seats", "parliament", "/cabinet"),
                        fact("cohesion", government.cohesion() as f64, "percent", "parliament", "/cabinet"),
                    ]
                }
                "support" => vec![
                    fact("approval", measured(3, 0), "percent", "society", "/indicator/approval"),
                    fact("approvalBefore", measured(3, 6), "percent", "society", "/indicator/approval"),
                    fact("trust", climate.trust as f64 / 10.0, "percent", "society", "/society"),
                ],
                "court" => {
                    let courts = state.institutions.courts_of(country);
                    let open = state.institutions.cases.iter().filter(|case| case.act.country == country && case.is_open()).count();
                    vec![
                        fact("cases", open as f64, "count", "justice", "/justice"),
                        fact("challenges", courts.challenges.len() as f64, "count", "justice", "/justice"),
                        fact("independence", courts.independence as f64, "percent", "justice", "/justice"),
                    ]
                }
                "war" => {
                    let posture = &state.affairs.postures[country.index()];
                    let open = state.affairs.disputes.iter().filter(|one| one.ended.is_none() && one.sides.contains(&country)).count();
                    vec![
                        fact("forces", posture.forces.all() as f64, "people", "defence", "/forces"),
                        fact("ready", posture.forces.ready.iter().sum::<i64>() as f64 / 30.0, "percent", "defence", "/forces"),
                        fact("disputes", open as f64, "count", "defence", "/conflicts"),
                    ]
                }
                "abroad" => {
                    let ties = &state.affairs.ties;
                    let friends = world.geography().country_ids().filter(|&other| other != country && state.economy.nations[other.index()].active && ties.trust(country, other) > 600).count();
                    vec![
                        fact("friends", friends as f64, "count", "diplomacy", "/relations"),
                        fact("treaties", state.affairs.treaties.iter().filter(|one| one.sides.contains(&country)).count() as f64, "count", "diplomacy", "/relations"),
                        fact("exports", months.year(sp_engine::Series::Exports, 0), "usd", "trade", "/trade"),
                    ]
                }
                "health" => {
                    let one = state.progress.outbreaks.iter().find(|one| one.country == country && one.is_open());
                    vec![
                        fact("health", i64::from(climate.average.offer[0]) as f64 / 10.0, "count", "society", "/services"),
                        fact("vaccinated", percent(climate.vaccinated), "percent", "society", "/services"),
                        fact("ill", one.map_or(0, |one| one.weeks.last().copied().unwrap_or(0)) as f64, "people", "society", "/services"),
                    ]
                }
                "nature" => {
                    let land = &state.progress.nature[country.index()];
                    vec![
                        fact("cleared", land.cleared as f64, "area", "environment", "/environment"),
                        fact("emissions", land.emissions as f64 * 1000.0, "tonnes", "environment", "/environment"),
                        fact("warming", state.progress.warming as f64 / 1000.0, "degrees", "environment", "/environment"),
                    ]
                }
                _ => {
                    let costs: Vec<i64> = government.works.iter().map(|one| one.cost + one.extra).collect();
                    let late = government.works.iter().filter(|one| one.late > 0).count();
                    vec![
                        fact("works", costs.len() as f64, "count", "works", "/works"),
                        fact("worksCost", months.here(costs.iter().sum()), "money", "works", "/works"),
                        fact("late", late as f64, "count", "works", "/works"),
                        fact("infrastructure", months.here(nation.areas[Area::Infrastructure.index()]), "money", "budget", "/budget"),
                    ]
                }
            };
            Ok(json!({ "answer": question, "body": owner, "asked": of.body, "person": card(world, minister.minister), "coin": money_of(world, country)["code"], "facts": facts, "skill": minister.skill, "loyalty": minister.loyalty,
                "topic": match question { "prices" => json!(0), "jobs" => json!(1), "debt" => json!(2), "support" => json!(3), _ => Value::Null } }))
        })?
    }

    pub(crate) fn plan_ahead(&self, arguments: &Value) -> Result<Value> {
        let plan: Plan = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be decided: {why}."))?;
        self.answered(|world| world.plan(&plan))
    }

    pub(crate) fn venture(&self, arguments: &Value) -> Result<Value> {
        let mut arguments = arguments.clone();
        // Screens speak in the money of the country, and the simulation in what it bought on the first day.
        if let Some(money) = arguments.get("money").and_then(Value::as_f64) {
            let each = self
                .play()?
                .look(|world| {
                    let home = world.state().elections.career.as_ref().map(|career| career.country(world.geography()));
                    home.map(|home| Months::new(world, home).here(1_000_000) / 1_000_000.0)
                })?
                .ok_or("Nobody plays in this world.")?;
            let cents = money / each.max(1e-12);
            if !cents.is_finite() || !(0.0..1e17).contains(&cents) {
                return Err("This amount is not right.".into());
            }
            arguments["money"] = json!(cents as i64);
        }
        let venture: Venture = serde_json::from_value(arguments)
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        self.answered(|world| world.venture(&venture))
    }

    pub(crate) fn ask_adviser(&self, arguments: &Value) -> Result<Value> {
        let ask: Ask = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be asked: {why}."))?;
        self.answered(|world| world.ask_adviser(&ask))
    }

    pub(crate) fn answered(
        &self,
        act: impl FnOnce(&mut World) -> std::result::Result<sp_core::EventId, sp_government::Refusal>,
    ) -> Result<Value> {
        Ok(match self.play()?.change(act)? {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }
}

/// What a branch costs: a fifth of what it can sell in a year.
fn branch_cost(wage: i64) -> i64 {
    wage * 26 / 5
}
