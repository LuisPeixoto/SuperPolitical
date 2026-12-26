//! Any number opened up (INT-05, DAD-06): how it changed, what it is made of, where it weighs the most, where it came from and why it moved.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sp_core::{CountryId, Place, RegionId, Topic, ratio};
use sp_economy::{Flow, Sector};
use sp_engine::{Series, World};
use sp_geo::Measure;
use sp_society::Service;

use crate::economy::{Months, Purse, alive, money_of};
use crate::figures::{self, percent};
use crate::places::name;
use crate::{Result, Session};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Name {
    Product,
    Each,
    Growth,
    Inflation,
    Idle,
    Policy,
    Dollar,
    Debt,
    Deficit,
    Balance,
    Income,
    Confidence,
    Approval,
    Poverty,
    Inequality,
    Life,
    Babies,
    Literacy,
    Schooling,
    Hunger,
    Sanitation,
    Health,
    Development,
    Homicides,
    People,
    Defence,
    Readiness,
    Strength,
    WorldTrust,
    Tension,
    Clean,
    Carbon,
    Margin,
    Companies,
    Profits,
    Roads,
    Water,
    Grid,
    Internet,
}

#[derive(Deserialize)]
pub struct IndicatorOf {
    name: Name,
    country: u32,
}

impl Name {
    /// The value of a country some months ago.
    pub fn of(self, months: &Months<'_>, ago: usize) -> f64 {
        let share = |series| percent(months.ago(series, ago));
        match self {
            Self::Product => months.year(Series::Product, ago),
            Self::Each => months.year(Series::Product, ago) / months.ago(Series::People, ago).max(1) as f64,
            Self::Growth => months.growth(ago),
            Self::Inflation => share(Series::Inflation),
            Self::Idle => months.idle(ago),
            Self::Policy => share(Series::Policy),
            Self::Dollar => months.dollar(ago),
            Self::Debt => months.debt(ago),
            Self::Deficit => {
                months.share(Series::Spending, Series::Product, ago)
                    - months.share(Series::Revenue, Series::Product, ago)
            }
            Self::Balance => {
                months.share(Series::Exports, Series::Product, ago)
                    - months.share(Series::Imports, Series::Product, ago)
            }
            Self::Income => months.year(Series::Income, ago) / months.ago(Series::People, ago).max(1) as f64,
            Self::Confidence => share(Series::Confidence),
            Self::Approval => share(Series::Approval),
            Self::Poverty => share(Series::Poverty),
            Self::Inequality => share(Series::Inequality),
            Self::Life => months.ago(Series::LifeExpectancy, ago) as f64 / 1000.0,
            Self::Babies => months.ago(Series::InfantMortality, ago) as f64 / 1000.0,
            Self::Literacy => share(Series::Literacy),
            Self::Schooling => share(Series::Schooling),
            Self::Hunger => share(Series::Hunger),
            Self::Sanitation => share(Series::Sanitation),
            Self::Health => share(Series::HealthAccess),
            Self::Development => months.ago(Series::Development, ago) as f64,
            Self::Homicides => months.ago(Series::Violence, ago) as f64 / 100.0,
            Self::People => months.ago(Series::People, ago) as f64,
            Self::Defence => {
                percent(ratio(months.ago(Series::Defence, ago), (months.ago(Series::Product, ago) * 12).max(1)))
            }
            Self::Profits => {
                percent(ratio(months.ago(Series::Profits, ago), (months.ago(Series::Product, ago) * 12).max(1)))
            }
            Self::Companies => months.ago(Series::Companies, ago) as f64,
            Self::Carbon => months.ago(Series::Carbon, ago) as f64,
            Self::Readiness => months.ago(Series::Readiness, ago) as f64 / 10.0,
            Self::Strength => months.ago(Series::Power, ago) as f64 / 10.0,
            Self::WorldTrust => months.ago(Series::WorldTrust, ago) as f64 / 10.0,
            Self::Tension => months.ago(Series::Tension, ago) as f64 / 10.0,
            Self::Clean => months.ago(Series::Clean, ago) as f64 / 10.0,
            Self::Margin => months.ago(Series::Margin, ago) as f64 / 10.0,
            Self::Roads => months.ago(Series::Roads, ago) as f64 / 10.0,
            Self::Water => months.ago(Series::Water, ago) as f64 / 10.0,
            Self::Grid => months.ago(Series::Grid, ago) as f64 / 10.0,
            Self::Internet => months.ago(Series::Internet, ago) as f64 / 10.0,
        }
    }

    /// The published measure it starts from, when there is one.
    fn measure(self) -> Option<Measure> {
        Some(match self {
            Self::Inflation => Measure::Inflation,
            Self::Growth => Measure::Growth,
            Self::Policy => Measure::DepositRate,
            Self::Dollar => Measure::ExchangeRate,
            Self::Debt => Measure::Debt,
            Self::Deficit => Measure::Spending,
            Self::Balance => Measure::Exports,
            Self::Poverty => Measure::Poverty,
            Self::Inequality => Measure::Inequality,
            Self::Life => Measure::LifeExpectancy,
            Self::Babies => Measure::InfantMortality,
            Self::Literacy => Measure::Literacy,
            Self::Schooling => Measure::SecondarySchool,
            Self::Hunger => Measure::Hunger,
            Self::Sanitation => Measure::Sanitation,
            Self::Health => Measure::Doctors,
            Self::Defence => Measure::Defence,
            _ => return None,
        })
    }

    fn field(self) -> Option<sp_geo::Field> {
        Some(match self {
            Self::Product | Self::Each => sp_geo::Field::Gdp,
            Self::Income => sp_geo::Field::Income,
            Self::Idle => sp_geo::Field::Unemployed,
            Self::Development => sp_geo::Field::Development,
            Self::Homicides => sp_geo::Field::Homicides,
            Self::People => sp_geo::Field::Population,
            _ => return None,
        })
    }

    /// Where to look for what moved it, the closest first.
    fn topics(self) -> &'static [Topic] {
        match self {
            Self::Product | Self::Each | Self::Growth | Self::Income => {
                &[Topic::Production, Topic::Interest, Topic::Nature]
            }
            Self::Inflation => &[Topic::Prices, Topic::Currency, Topic::Nature, Topic::Interest],
            Self::Idle => &[Topic::Jobs, Topic::Production],
            Self::Policy => &[Topic::Interest],
            Self::Dollar => &[Topic::Currency, Topic::Interest, Topic::Trade],
            Self::Debt | Self::Deficit => &[Topic::Debt, Topic::Budget],
            Self::Balance => &[Topic::Trade, Topic::Currency],
            Self::Confidence => &[Topic::Government, Topic::Budget, Topic::Production],
            Self::Approval => &[Topic::Mood, Topic::Government],
            Self::Life | Self::Babies | Self::Health => &[Topic::Health, Topic::Budget],
            Self::Homicides => &[Topic::Crime, Topic::Jobs],
            Self::Poverty | Self::Inequality | Self::Hunger => &[Topic::Jobs, Topic::Prices, Topic::Production],
            Self::Literacy | Self::Schooling | Self::Sanitation | Self::Development => &[Topic::Budget],
            Self::People => &[Topic::Health],
            Self::Defence | Self::Readiness | Self::Strength => &[Topic::War, Topic::Budget],
            Self::WorldTrust | Self::Tension => &[Topic::Diplomacy, Topic::War],
            Self::Clean | Self::Carbon | Self::Margin | Self::Grid => &[Topic::Energy, Topic::Nature],
            Self::Companies | Self::Profits => &[Topic::Companies, Topic::Production],
            Self::Roads | Self::Water | Self::Internet => &[Topic::Works, Topic::Budget],
        }
    }

    /// Lower is better.
    pub fn hurts(self) -> bool {
        matches!(
            self,
            Self::Inflation
                | Self::Idle
                | Self::Debt
                | Self::Deficit
                | Self::Poverty
                | Self::Inequality
                | Self::Babies
                | Self::Hunger
                | Self::Homicides
                | Self::Tension
                | Self::Carbon
        )
    }
}

/// What a number is made of. The parts add up to it, or to what they are out of.
fn parts(world: &World, country: CountryId, of: Name) -> Value {
    let nation = &world.state().economy.nations[country.index()];
    let climate = &world.state().society.climates[country.index()];
    let whole = nation.months[0].max(1);
    let share = |amount: i64| percent(ratio(amount, whole));
    let rows = |rows: Vec<(&str, f64)>| {
        json!(rows.into_iter().map(|(key, value)| json!({ "key": key, "value": value })).collect::<Vec<_>>())
    };
    match of {
        Name::Product | Name::Each | Name::Growth => rows(vec![
            ("consumption", share(nation.demand.consumption)),
            ("investment", share(nation.demand.investment)),
            ("public", share(nation.demand.public)),
            ("exports", share(nation.demand.exports)),
            ("imports", -share(nation.demand.imports)),
        ]),
        Name::Inflation => json!(
            crate::economy::basket(nation)
                .into_iter()
                .map(|part| json!({ "key": format!("basket{}", part["part"]), "value": part["value"] }))
                .collect::<Vec<_>>()
        ),
        Name::Idle => {
            let jobs = nation.jobs();
            let mut all: Vec<(String, f64)> = Sector::ALL
                .iter()
                .map(|sector| {
                    (format!("sector{}", sector.index()), percent(ratio(jobs[sector.index()], nation.employed.max(1))))
                })
                .collect();
            all.sort_by(|a, b| b.1.total_cmp(&a.1));
            json!(all.into_iter().map(|(key, value)| json!({ "key": key, "value": value })).collect::<Vec<_>>())
        }
        Name::Debt | Name::Deficit => {
            let year = |flow: Flow| percent(ratio(nation.book.flow(flow), whole));
            rows(vec![
                ("services", percent(ratio(nation.areas.iter().sum::<i64>() / 12, whole))),
                ("pensions", year(Flow::Pensions)),
                ("interest", year(Flow::BondInterest)),
                ("transfers", year(Flow::RegionTransfers) + year(Flow::TownTransfers)),
                ("revenue", -percent(ratio(nation.revenue(), whole))),
            ])
        }
        Name::Balance => {
            let mut all = Vec::new();
            for product in 0..5 {
                all.push(json!({ "key": format!("product{product}"), "value": share(nation.exports[product] - nation.imports[product]) }));
            }
            json!(all)
        }
        Name::Income => rows(vec![
            ("wages", share(nation.wages)),
            ("publicWages", share(nation.public_wages)),
            ("pensions", share(nation.book.flow(Flow::Pensions) + nation.book.flow(Flow::Assistance))),
            ("dividends", share(nation.book.flow(Flow::Dividends) - nation.book.flow(Flow::BankDividends))),
            ("taxes", -share(nation.book.flow(Flow::IncomeTax))),
        ]),
        Name::Approval => {
            let people: i64 = climate.sizes.iter().sum::<i64>().max(1);
            json!(climate.mood.iter().zip(&climate.sizes).enumerate().map(|(at, (&mood, &size))| {
                json!({ "key": format!("group{at}"), "value": mood as f64 / 10.0, "share": percent(ratio(size, people)) })
            }).collect::<Vec<_>>())
        }
        Name::Homicides => json!(
            climate
                .causes
                .iter()
                .enumerate()
                .map(|(at, &weight)| json!({ "key": format!("cause{at}"), "value": percent(weight) }))
                .collect::<Vec<_>>()
        ),
        Name::Development
        | Name::Health
        | Name::Sanitation
        | Name::Life
        | Name::Babies
        | Name::Literacy
        | Name::Schooling => {
            json!(Service::ALL.iter().map(|service| json!({ "key": format!("service{}", service.index()), "value": f64::from(climate.average.offer[service.index()]) / 10.0 })).collect::<Vec<_>>())
        }
        Name::Poverty | Name::Inequality | Name::Hunger => {
            let social = world.social(country, world.geography().municipalities_of(country));
            json!(social.incomes.iter().enumerate().map(|(at, &count)| json!({ "key": format!("income{at}"), "value": percent(ratio(count, social.people.max(1))) })).collect::<Vec<_>>())
        }
        Name::People => {
            let social = world.social(country, world.geography().municipalities_of(country));
            json!(social.ages.iter().enumerate().map(|(at, &count)| json!({ "key": format!("age{at}"), "value": percent(ratio(count, social.people.max(1))) })).collect::<Vec<_>>())
        }
        Name::Clean | Name::Carbon | Name::Margin => {
            let mix = world.state().affairs.postures[country.index()].energy.mix();
            json!(
                mix.iter()
                    .enumerate()
                    .map(|(at, &share)| json!({ "key": format!("source{at}"), "value": share as f64 / 10.0 }))
                    .collect::<Vec<_>>()
            )
        }
        _ => json!([]),
    }
}

/// The value of a region, for the numbers that are not the same in a whole country.
fn of_region(
    world: &World,
    country: CountryId,
    region: RegionId,
    of: Name,
    outputs: &figures::Outputs,
    purse: &Purse,
) -> Option<f64> {
    let towns = world.geography().municipalities_of_region(region);
    let now = || figures::now(world, country, towns.clone(), outputs);
    let social = || world.social(country, towns.clone());
    Some(match of {
        Name::Product => purse.here(now().product),
        Name::Each => {
            let now = now();
            purse.here(now.product) / now.social.people.max(1) as f64
        }
        Name::Income => {
            let now = now();
            purse.here(now.income) / now.social.people.max(1) as f64
        }
        Name::Idle => {
            let now = now();
            percent(ratio(now.idle, now.force.max(1)))
        }
        Name::Poverty => percent(social().poverty),
        Name::Inequality => percent(social().inequality),
        Name::Life => social().life as f64 / 1000.0,
        Name::Babies => social().babies as f64 / 1000.0,
        Name::Literacy => percent(social().literacy),
        Name::Schooling => percent(social().schooling),
        Name::Hunger => percent(social().hunger),
        Name::Sanitation => percent(social().sanitation),
        Name::Health => percent(social().health),
        Name::Development => social().development as f64,
        Name::Homicides => social().violence as f64 / 100.0,
        Name::Approval => social().content as f64 / 10.0,
        Name::People => social().people as f64,
        _ => return None,
    })
}

impl Session {
    pub(crate) fn indicator(&self, of: IndicatorOf) -> Result<Value> {
        let play = self.play()?;
        let (mut told, topics) = play.look(|world| {
            let country = alive(world, of.country)?;
            let geography = world.geography();
            let months = Months::new(world, country);
            let count = months.count();
            let line = |id: CountryId| {
                let months = Months::new(world, id);
                (0..count).rev().map(|ago| of.name.of(&months, ago)).collect::<Vec<f64>>()
            };
            // The country in the middle of the world, today and a year ago, to know what is a lot.
            let middle = |ago: usize| {
                let mut all: Vec<f64> = geography.country_ids().filter(|id| world.state().economy.nations[id.index()].active)
                    .map(|id| of.name.of(&Months::new(world, id), ago)).collect();
                all.sort_by(f64::total_cmp);
                all[all.len() / 2]
            };
            let step = (count / 30).max(1);
            let world_line: Vec<Value> = (0..count).rev().step_by(step).map(|ago| json!([count - 1 - ago, middle(ago)])).collect();
            let outputs = figures::outputs(world, country);
            let purse = Purse::of(world, country);
            let mut rows: Vec<(f64, Value)> = geography.regions_of(country).map(RegionId::from_index)
                .filter(|&id| world.state().population.of_towns(geography.municipalities_of_region(id)) > 0)
                .filter_map(|id| of_region(world, country, id, of.name, &outputs, &purse).map(|value| (value, name(geography, Place::Region(id)))))
                .collect();
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            let origin = match (of.name.field(), of.name.measure()) {
                (Some(field), _) => figures::origin(geography, geography.municipalities_of(country), field),
                (None, Some(measure)) => figures::confidence_of(geography, country, measure).1,
                (None, None) => json!({ "confidence": "generated", "source": "", "period": "", "how": "" }),
            };
            let nation = months.nation();
            let currency = world.state().economy.currency_of(geography, country);
            let topics: Vec<u64> = of.name.topics().iter().map(|&topic| world.state().memory.of(Some(country), topic).0).collect();
            Ok::<_, String>((json!({
                "place": name(geography, Place::Country(country)), "money": money_of(world, country), "value": of.name.of(&months, 0),
                "change": (count > 1).then(|| of.name.of(&months, 0) - of.name.of(&months, (count - 1).min(12))),
                "months": world.state().statistics.months().iter().map(|month| month.days()).collect::<Vec<_>>(), "line": line(country), "world": world_line,
                "middle": middle(0), "target": (of.name == Name::Inflation).then(|| percent(currency.target)),
                "parts": parts(world, country, of.name), "origin": origin, "hurts": of.name.hurts(), "closed": nation.is_right(),
                "regions": rows.into_iter().map(|(value, place)| json!({ "place": place, "value": value })).collect::<Vec<_>>(),
                "since": world.start().days(),
            }), topics))
        })??;
        // The last thing that happened to it and everything that led there.
        let mut why = Value::Null;
        for id in topics.into_iter().filter(|&id| id > 0) {
            if let Ok(chain) = self.event(crate::record::EventOf { id }) {
                why = chain;
                break;
            }
        }
        told["why"] = why;
        Ok(told)
    }
}
