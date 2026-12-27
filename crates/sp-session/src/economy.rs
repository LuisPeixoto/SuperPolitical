//! What the screens of the economy show: the indicators, the budget, the central bank, trade and companies.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, ONE, Place, part, ratio, scale};
use sp_economy::nation::{REGION_SPENDING, TOWN_SPENDING};
use sp_economy::{Area, Basket, Company, Debtor, Flow, Holder, Nation, Product, Sector, Tax};
use sp_engine::{Series, World};

use crate::figures::{dollars, percent};
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

#[derive(Clone, Copy, Deserialize)]
pub struct OfCountry {
    pub country: u32,
}

/// How many months the small lines beside the numbers have.
const TREND: usize = 24;

/// The months of a country in a series, as numbers of the interface.
pub struct Months<'a> {
    pub world: &'a World,
    pub country: CountryId,
    purse: Purse,
}

impl<'a> Months<'a> {
    pub fn new(world: &'a World, country: CountryId) -> Self {
        Self { world, country, purse: Purse::of(world, country) }
    }

    pub fn all(&self, series: Series) -> Vec<i64> {
        self.world.state().statistics.of(series, Some(self.country))
    }

    pub fn ago(&self, series: Series, months: usize) -> i64 {
        self.world.state().statistics.ago(series, self.country, months)
    }

    pub fn count(&self) -> usize {
        self.world.state().statistics.months().len()
    }

    /// A value, how much it changed in a year and its line. `of` works a month out from how long ago it was.
    pub fn told(&self, of: impl Fn(usize) -> f64) -> Value {
        let last = self.count() - 1;
        let now = of(0);
        let change = (last > 0).then(|| now - of(last.min(12)));
        let line: Vec<f64> = (0..=last.min(TREND)).rev().map(&of).collect();
        json!({ "value": now, "change": change, "trend": line })
    }

    /// The same, with the change in percent of what it was.
    pub fn told_in_percent(&self, of: impl Fn(usize) -> f64) -> Value {
        let last = self.count() - 1;
        let mut told = self.told(&of);
        let before = of(last.min(12));
        told["change"] = json!((last > 0 && before != 0.0).then(|| (of(0) / before - 1.0) * 100.0));
        told
    }

    /// Money of a month as if it lasted a year, in the money of the country at the prices of today: what changes is not the prices.
    pub fn year(&self, series: Series, ago: usize) -> f64 {
        self.here(self.ago(series, ago)) * 12.0
    }

    pub fn here(&self, cents: i64) -> f64 {
        self.purse.here(cents)
    }

    pub fn share(&self, part: Series, whole: Series, ago: usize) -> f64 {
        percent(ratio(self.ago(part, ago), self.ago(whole, ago).max(1)))
    }

    pub fn idle(&self, ago: usize) -> f64 {
        let force = self.ago(Series::Force, ago);
        percent(ratio(force - self.ago(Series::Employed, ago), force.max(1)))
    }

    /// Growth of a quarter against the same quarter of the year before.
    pub fn growth(&self, ago: usize) -> f64 {
        let last = self.count() - 1;
        if last < ago + 3 {
            return percent(self.nation().first_growth);
        }
        let sum = |from: usize| (from..from + 3).map(|at| self.ago(Series::Product, at.min(last))).sum::<i64>();
        percent(ratio(sum(ago), sum(ago + 12).max(1)) - ONE)
    }

    pub fn debt(&self, ago: usize) -> f64 {
        percent(ratio(self.ago(Series::Debt, ago), (self.ago(Series::Product, ago) * 12).max(1)))
    }

    /// Price of a dollar in the money of the country.
    pub fn dollar(&self, ago: usize) -> f64 {
        let geography = self.world.geography();
        let currency = usize::from(geography.country(self.country).currency);
        self.ago(Series::Dollar, ago) as f64 / 1e6 * geography.currencies[currency].rate.value as f64 / 1e6
    }

    pub fn nation(&self) -> &Nation {
        &self.world.state().economy.nations[self.country.index()]
    }
}

/// Checks that a country exists and has an economy.
pub fn alive(world: &World, id: u32) -> Result<CountryId> {
    if id as usize >= world.geography().countries.len() {
        return Err("There is no such country.".into());
    }
    if !world.state().economy.nations[id as usize].active {
        return Err("Nobody lives or works there.".into());
    }
    Ok(CountryId(id))
}

/// The money of a country. Without a published exchange rate its amounts stay in dollars.
pub fn money_of(world: &World, country: CountryId) -> Value {
    json!({ "code": Purse::of(world, country).code })
}

/// Turns amounts of the simulation, which are dollars of the first day by what they buy, into the money of a country at the prices of today.
pub struct Purse {
    code: String,
    each: f64,
}

impl Purse {
    pub fn of(world: &World, country: CountryId) -> Self {
        let geography = world.geography();
        let currency = &geography.currencies[usize::from(geography.country(country).currency)];
        let known = geography.methods[usize::from(currency.rate.method.0)].confidence != sp_geo::Confidence::Generated;
        let level = world.state().economy.nations[country.index()].level as f64 / 1e6;
        let rate = if known { currency.rate.value as f64 / 1e6 } else { 1.0 };
        Self { code: if known { currency.code.clone() } else { "USD".into() }, each: level * rate / 100.0 }
    }

    pub fn here(&self, cents: i64) -> f64 {
        cents as f64 * self.each
    }
}

/// Where the public debt goes in ten years with the budget of today, and with one point of the production more or less each year.
fn debt_paths(nation: &Nation, policy: i64) -> Value {
    let year = nation.year().max(1);
    let missing = ratio((nation.nation_spending() - nation.revenue()) * 12, year);
    let growth = nation.progress + 6_000;
    let real = (policy + nation.premium).min(nation.debt_rate + 30_000) - nation.expected;
    let path = |extra: i64| {
        let mut debt = nation.debt_share();
        let mut line = vec![percent(debt)];
        for _ in 0..10 {
            debt = (debt + part(debt, real - growth) + missing + extra).max(0);
            line.push(percent(debt));
        }
        line
    };
    json!({ "base": path(0), "tighter": path(-10_000), "looser": path(10_000) })
}

fn sectors(nation: &Nation, purse: &Purse) -> Vec<Value> {
    let jobs = nation.jobs();
    Sector::ALL
        .iter()
        .map(|&sector| {
            let at = sector.index();
            json!({
                "sector": at, "output": purse.here(nation.output[at] * 12), "share": percent(ratio(nation.output[at], nation.months[0])),
                "jobs": jobs[at],
            })
        })
        .collect()
}

/// Who buys from a country and who sells to it, in dollars of a year.
fn partners(world: &World, country: CountryId) -> Vec<(CountryId, [f64; Product::COUNT], [f64; Product::COUNT])> {
    let (economy, links) = (&world.state().economy, world.links());
    let count = economy.nations.len();
    let mut found = vec![([0_i64; Product::COUNT], [0_i64; Product::COUNT]); count];
    for (buyer, nation) in economy.nations.iter().enumerate().filter(|(_, nation)| nation.active) {
        for product in 0..Product::COUNT {
            let amount = scale(nation.imports[product], ONE, nation.worth);
            let sellers = economy.trade.sellers(links, buyer, product, amount, Some(&economy.nations));
            if buyer == country.index() {
                for (seller, sold) in sellers.into_iter().enumerate() {
                    found[seller].1[product] += sold as i64;
                }
            } else {
                found[buyer].0[product] += sellers[country.index()] as i64;
            }
        }
    }
    let year = |amounts: [i64; Product::COUNT]| amounts.map(|amount| dollars(amount * 12));
    let mut all: Vec<_> = found
        .into_iter()
        .enumerate()
        .filter(|(_, (sold, bought))| sold.iter().chain(bought).any(|&amount| amount > 0))
        .map(|(at, (sold, bought))| (CountryId(at as u32), year(sold), year(bought)))
        .collect();
    let size =
        |row: &(CountryId, [f64; Product::COUNT], [f64; Product::COUNT])| -> f64 { row.1.iter().chain(&row.2).sum() };
    all.sort_by(|a, b| size(b).total_cmp(&size(a)).then(a.0.cmp(&b.0)));
    all
}

fn partner_rows(world: &World, country: CountryId, limit: usize) -> Vec<Value> {
    partners(world, country)
        .into_iter()
        .take(limit)
        .map(|(other, sold, bought)| {
            json!({
                "place": name(world.geography(), Place::Country(other)), "sells": sold.iter().sum::<f64>(), "buys": bought.iter().sum::<f64>(),
            })
        })
        .collect()
}

pub fn company(world: &World, at: u32, company: &Company) -> Value {
    let geography = world.geography();
    let purse = Purse::of(world, company.country);
    let culture = &geography.cultures[usize::from(geography.country(company.country).culture)];
    json!({
        "id": at, "family": culture.family.get(usize::from(company.family)), "style": company.style, "sector": company.sector,
        "place": name(geography, Place::Municipality(company.town)), "country": name(geography, Place::Country(company.country)),
        "owner": company.owner.map(|owner| card(world, owner)), "control": percent(company.control), "founded": company.founded.days(),
        "ended": company.ended.map(sp_core::Date::days), "share": percent(company.share), "staff": company.staff, "revenue": purse.here(company.revenue),
        "profit": purse.here(company.profit), "debt": purse.here(company.debt), "risk": percent(company.risk), "growth": percent(company.growth()),
    })
}

fn largest(world: &World, country: CountryId, limit: usize) -> Vec<Value> {
    let mut all: Vec<(u32, &Company)> = world.state().companies.of(country).collect();
    all.sort_by_key(|(at, company)| (std::cmp::Reverse(company.revenue), *at));
    all.into_iter().take(limit).map(|(at, one)| company(world, at, one)).collect()
}

fn banker(world: &World, country: CountryId) -> Value {
    let currency = world.state().economy.currency_of(world.geography(), country);
    currency.banker.map_or(Value::Null, |person| {
        json!({
            "person": card(world, person), "until": currency.until.days(), "hardness": currency.hardness,
            "independence": percent(currency.independence), "credibility": percent(currency.credibility),
        })
    })
}

impl Session {
    /// The 19 indicators of a country (ECO-13), its sectors, its partners and its largest companies.
    pub(crate) fn economy(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let months = Months::new(world, country);
            let nation = months.nation();
            let currency = world.state().economy.currency_of(world.geography(), country);
            let people = |ago: usize| months.ago(Series::People, ago).max(1) as f64;
            let level = |ago: usize| months.ago(Series::Level, ago) as f64 / 1e6;
            let wage = |ago: usize| months.year(Series::Wages, ago) / months.ago(Series::Employed, ago).max(1) as f64;
            let saved = |ago: usize| {
                let of = |series| months.year(series, ago);
                (of(Series::Product) - of(Series::Consumption) - of(Series::Public)) * 100.0 / of(Series::Product).max(1.0)
            };
            Ok(json!({
                "place": name(world.geography(), Place::Country(country)), "money": money_of(world, country),
                "indicators": {
                    "nominal": months.told_in_percent(|ago| months.year(Series::Product, ago) * level(ago) / level(0)),
                    "product": months.told_in_percent(|ago| months.year(Series::Product, ago)),
                    "each": months.told_in_percent(|ago| months.year(Series::Product, ago) / people(ago)),
                    "growth": months.told(|ago| months.growth(ago)),
                    "inflation": months.told(|ago| percent(months.ago(Series::Inflation, ago))),
                    "idle": months.told(|ago| months.idle(ago)),
                    "income": months.told_in_percent(|ago| months.year(Series::Income, ago) / people(ago)),
                    "leastWage": months.told_in_percent(|ago| months.here(months.ago(Series::LeastWage, ago)) / 12.0),
                    "power": months.told_in_percent(|ago| wage(ago) / 12.0),
                    "productivity": months.told_in_percent(|ago| {
                        months.year(Series::Product, ago) / months.ago(Series::Employed, ago).max(1) as f64
                    }),
                    "balance": months.told(|ago| months.year(Series::Exports, ago) - months.year(Series::Imports, ago)),
                    "exports": months.told_in_percent(|ago| months.year(Series::Exports, ago)),
                    "imports": months.told_in_percent(|ago| months.year(Series::Imports, ago)),
                    "dollar": months.told_in_percent(|ago| months.dollar(ago)),
                    "debt": months.told(|ago| months.debt(ago)),
                    "foreign": months.told(|ago| months.year(Series::ForeignInvestment, ago)),
                    "consumption": months.told_in_percent(|ago| months.year(Series::Consumption, ago)),
                    "savings": months.told(saved),
                    "inequality": months.told(|ago| percent(months.ago(Series::Inequality, ago))),
                    "confidence": months.told(|ago| percent(months.ago(Series::Confidence, ago))),
                },
                "policy": percent(currency.policy), "target": percent(currency.target), "debtPaths": debt_paths(nation, currency.policy),
                "sectors": sectors(nation, &Purse::of(world, country)), "areas": nation.spent_by_area().map(|cents| months.here(cents)), "partners": partner_rows(world, country, 8),
                "companies": largest(world, country, 6), "count": world.state().companies.crowds[country.index()].count, "banker": banker(world, country),
                "inRecession": nation.going[0],
            }))
        })?
    }

    /// Where the money of the government comes from and where it goes (ECO-02, ECO-03, ECO-09, ECO-14).
    pub(crate) fn budget(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let months = Months::new(world, country);
            let nation = months.nation();
            let currency = state.economy.currency_of(geography, country);
            let year = |flow: Flow| months.here(nation.book.flow(flow) * 12);
            let [_, by_regions, by_towns] = nation.public_spending();
            let area = |area: usize| {
                let own = nation.areas[area];
                json!({
                    "area": area, "own": months.here(own), "before": months.here(nation.areas_before[area]),
                    "regions": months.here(scale(by_regions * 12, REGION_SPENDING[area], 1000)), "towns": months.here(scale(by_towns * 12, TOWN_SPENDING[area], 1000)),
                })
            };
            let taxes = [Flow::IncomeTax, Flow::ProfitTax, Flow::ConsumptionTax, Flow::TradeTax, Flow::Contributions, Flow::OtherRevenue];
            let product = nation.year().max(1);
            Ok(json!({
                "place": name(geography, Place::Country(country)), "year": world.today().year(), "money": money_of(world, country),
                "level": nation.level as f64 / 1e6, "product": months.here(product),
                "revenue": months.here(nation.revenue() * 12), "spending": months.here((nation.nation_spending() + nation.interest()) * 12),
                "deficit": months.here(nation.deficit()), "deficitShare": percent(ratio(nation.deficit(), product)),
                "taxes": taxes.iter().zip(nation.taxes).map(|(&flow, rate)| json!({ "amount": year(flow), "rate": percent(rate) })).collect::<Vec<_>>(),
                "areas": (0..Area::COUNT).map(area).collect::<Vec<_>>(),
                "mandatory": {
                    "pensions": year(Flow::Pensions), "interest": year(Flow::BondInterest),
                    "regions": year(Flow::RegionTransfers), "towns": year(Flow::TownTransfers),
                },
                "local": { "regions": months.here(by_regions * 12), "towns": months.here(by_towns * 12), "own": year(Flow::LocalTax) },
                "debt": {
                    "total": months.here(nation.debt()), "share": percent(nation.debt_share()), "rate": percent(nation.debt_rate), "premium": percent(nation.premium),
                    "notch": nation.notch, "families": months.here(nation.book.bonds_of_families()), "abroad": months.here(-nation.book.foreign()),
                    "reserves": dollars(currency.reserves), "sold": months.here((nation.book.flow(Flow::BondsSold) - nation.book.flow(Flow::BondsBought)) * 12),
                    "paths": debt_paths(nation, currency.policy),
                },
                "result": months.all(Series::Revenue).iter().zip(months.all(Series::Spending)).zip(months.all(Series::Product)).skip(1)
                    .map(|((&revenue, spent), made)| percent(ratio(revenue - spent, made.max(1)))).collect::<Vec<_>>(),
                "months": state.statistics.months().iter().skip(1).map(|month| month.days()).collect::<Vec<_>>(),
                "next": geography.country(country).offices.fiscal.in_year(world.today().year()).days(),
            }))
        })?
    }

    /// The central bank of the currency of a country (ECO-04, ECO-05).
    pub(crate) fn bank(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (geography, state) = (world.geography(), world.state());
            let months = Months::new(world, country);
            let nation = months.nation();
            let at = usize::from(geography.country(country).currency);
            let currency = &state.economy.currencies[at];
            let users: Vec<Value> = geography
                .country_ids()
                .filter(|&id| usize::from(geography.country(id).currency) == at && state.economy.nations[id.index()].active)
                .map(|id| name(geography, Place::Country(id)))
                .collect();
            let product = nation.year().max(1);
            let share = |amount: i64| percent(ratio(amount, product));
            let banks: Vec<Value> = state
                .companies
                .of(country)
                .filter(|(_, one)| usize::from(one.sector) == Sector::Finance.index())
                .map(|(id, one)| {
                    let mut told = company(world, id, one);
                    // A well led bank keeps more than the others.
                    told["capital"] = json!(percent(part(nation.bank_capital(), one.skill * 1000)));
                    told
                })
                .collect();
            let line = |series| months.all(series).iter().map(|&value| percent(value)).collect::<Vec<_>>();
            Ok(json!({
                "place": name(geography, Place::Country(country)), "money": money_of(world, country), "users": users, "banker": banker(world, country),
                "policy": percent(currency.policy), "target": percent(currency.target), "inflation": percent(nation.inflation()),
                "expected": percent(nation.expected), "real": percent(currency.policy - nation.expected), "neutral": percent(currency.neutral),
                "lending": percent(currency.policy + nation.spread), "requirement": percent(currency.requirement),
                "reserves": dollars(currency.reserves), "reservesInMonths": currency.reserves as f64 / scale(nation.demand.imports, ONE, nation.worth).max(1) as f64,
                "credit": share(nation.book.lent()), "families": share(nation.book.owed(Debtor::Families)), "companies": share(nation.book.owed(Debtor::Companies)),
                "circulating": share(nation.book.money()), "deposits": share(nation.book.cash(Holder::Families)),
                "unpaid": nation.unpaid.map(percent), "capital": percent(nation.bank_capital()), "banks": banks,
                "months": state.statistics.months().iter().map(|month| month.days()).collect::<Vec<_>>(), "policies": line(Series::Policy), "inflations": line(Series::Inflation),
                "dollar": months.told_in_percent(|ago| months.dollar(ago)), "reforms": currency.reforms, "heat": percent(nation.heat()),
                "parts": nation.inflation_by_part().map(percent), "day": world.today().days(),
            }))
        })?
    }

    /// What a country sells and buys, and with whom (ECO-08).
    pub(crate) fn trade(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let economy = &world.state().economy;
            let months = Months::new(world, country);
            let nation = months.nation();
            let year = |amounts: &[i64; Product::COUNT]| amounts.map(|amount| dollars(scale(amount, ONE, nation.worth) * 12));
            let partners = partners(world, country);
            let all: f64 = partners.iter().map(|(_, sold, bought)| sold.iter().chain(bought).sum::<f64>()).sum();
            Ok(json!({
                "place": name(world.geography(), Place::Country(country)), "sells": year(&nation.exports), "buys": year(&nation.imports),
                "exports": months.told_in_percent(|ago| months.year(Series::Exports, ago)), "imports": months.told_in_percent(|ago| months.year(Series::Imports, ago)),
                "balance": dollars((nation.demand.exports - nation.demand.imports) * 12), "openness": percent(ratio(nation.demand.exports + nation.demand.imports, nation.months[0])),
                "tariff": percent(nation.taxes[Tax::Trade.index()]), "prices": economy.trade.prices.map(percent), "scarce": economy.trade.scarce,
                "deals": crate::affairs::deals(world, country),
                "worth": percent(nation.worth), "abroad": dollars(nation.book.foreign()), "invested": dollars(nation.foreign_owned),
                "partners": partners.into_iter().take(24).map(|(other, sold, bought)| {
                    let (sells, buys) = (sold.iter().sum::<f64>(), bought.iter().sum::<f64>());
                    let main = |amounts: [f64; Product::COUNT]| (0..Product::COUNT).max_by(|&a, &b| amounts[a].total_cmp(&amounts[b]));
                    json!({
                        "place": name(world.geography(), Place::Country(other)), "sells": sells, "buys": buys, "share": (sells + buys) * 100.0 / all.max(1.0),
                        "mostSold": main(sold), "mostBought": main(bought),
                    })
                }).collect::<Vec<_>>(),
            }))
        })?
    }

    /// The sectors and the companies with a name of a country (ECO-06, ECO-07).
    pub(crate) fn companies(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let months = Months::new(world, country);
            let nation = &state.economy.nations[country.index()];
            let crowd = &state.companies.crowds[country.index()];
            let mut parts = sectors(nation, &Purse::of(world, country));
            // Growth of a sector against a year ago comes from the demand it lives from.
            for told in &mut parts {
                let at = told["sector"].as_u64().unwrap_or(0) as usize;
                let named: i64 = state.companies.of(country).filter(|(_, one)| usize::from(one.sector) == at).map(|(_, one)| one.share).sum();
                told["named"] = json!(percent(named));
            }
            Ok(json!({
                "money": money_of(world, country), "place": name(world.geography(), Place::Country(country)), "count": crowd.count, "opened": crowd.opened, "closed": crowd.closed, "merged": crowd.merged,
                "sectors": parts, "companies": largest(world, country, 60), "employed": nation.employed, "growth": percent(nation.growth()),
                "profits": months.here(nation.profits * 12), "unpaid": percent(nation.unpaid[1]),
            }))
        })?
    }
}

/// What each part of what families buy added to the prices of a year.
pub fn basket(nation: &Nation) -> Vec<Value> {
    Basket::ALL
        .iter()
        .map(|&part| json!({ "part": part.index(), "value": percent(nation.inflation_by_part()[part.index()]) }))
        .collect()
}
