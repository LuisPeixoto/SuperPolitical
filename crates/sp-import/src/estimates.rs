//! Works out what the sources do not say about each municipality, from what they say about its country (DAD-05), and records how (DAD-06).

use std::collections::HashMap;
use std::ops::Range;

use sp_core::{Rate, apportion};
use sp_geo::{Confidence, Currency, Fact, Field, Geography, Measure, Method, MethodId, Vital};

use crate::sources::{BrazilRow, CountryRow, Files, Indicator, Result, Row, indicator};

/// Share of the revenue and of the spending of a country that goes through its municipalities, in percent.
const LOCAL_BUDGET: i128 = 25;
/// Share of the public debt that municipalities owe, in percent.
const LOCAL_DEBT: i128 = 10;
/// What families receive out of everything produced, in percent.
const FAMILIES: i128 = 60;
/// How many people the statistics of birth and age are given for.
const DAYS_IN_FOUR_YEARS: u128 = 1461;

/// How many countries of a similar wealth answer for one that does not say.
const ALIKE: usize = 15;

pub struct Statistics {
    measures: Vec<Indicator>,
    /// Production of a person of each country, in cents, from the lowest.
    wealth: Vec<(i64, String)>,
    tables: HashMap<&'static str, Indicator>,
    /// The value in the middle of the world, for who has none.
    middle: HashMap<&'static str, i64>,
    /// Production in millions of dollars and its year, from Natural Earth.
    other_production: HashMap<String, (i64, String)>,
    /// Production of a person in cents of dollar, in the middle of each continent.
    continent_production: HashMap<String, i64>,
}

/// Each indicator with the digits kept after the point.
const INDICATORS: [(&str, i32); 14] = [
    ("SP.POP.TOTL", 0),
    ("NY.GDP.MKTP.CD", 2),
    ("SL.UEM.TOTL.ZS", 3),
    ("SL.TLF.TOTL.IN", 0),
    ("SP.DYN.CBRT.IN", 3),
    ("SP.DYN.CDRT.IN", 3),
    ("SP.DYN.LE00.IN", 3),
    ("SP.POP.0014.TO.ZS", 3),
    ("SP.POP.65UP.TO.ZS", 3),
    ("GC.REV.XGRT.GD.ZS", 3),
    ("GC.XPN.TOTL.GD.ZS", 3),
    ("GC.DOD.TOTL.GD.ZS", 3),
    ("VC.IHR.PSRC.P5", 3),
    ("SH.MED.BEDS.ZS", 3),
];

/// A value of a country, with where it came from.
struct Known {
    value: i64,
    source: String,
    period: String,
    confidence: Confidence,
}

impl Statistics {
    pub fn read(files: &Files, countries: &[CountryRow], areas: &[Row]) -> Result<Self> {
        let mut tables = HashMap::new();
        for (code, places) in INDICATORS {
            tables.insert(code, indicator(files, code, places)?);
        }
        let measures = Measure::ALL
            .iter()
            .map(|measure| indicator(files, measure.code(), measure.places()))
            .collect::<Result<Vec<_>>>()?;
        let mut middle = HashMap::new();
        for (&code, table) in &tables {
            middle.insert(
                code,
                median(countries.iter().filter_map(|c| table.get(&c.code)).map(|&(value, _)| value).collect()),
            );
        }
        let mut other_production = HashMap::new();
        for row in areas {
            let (Some(code), Some(value)) =
                (row.get("ISO_A2_EH"), row.get("GDP_MD").and_then(|v| v.parse::<i64>().ok()))
            else {
                continue;
            };
            let exact = row.get("ISO_A2") == Some(code);
            if value > 0 && (exact || !other_production.contains_key(code)) {
                other_production.insert(code.clone(), (value, row.get("GDP_YEAR").cloned().unwrap_or_default()));
            }
        }
        let mut statistics = Self {
            measures,
            wealth: Vec::new(),
            tables,
            middle,
            other_production,
            continent_production: HashMap::new(),
        };
        let mut by_continent: HashMap<String, Vec<i64>> = HashMap::new();
        for country in countries {
            let (people, _) = statistics.population(country);
            if let Some(product) = statistics.published_production(&country.code).filter(|_| people > 0) {
                by_continent.entry(country.continent.clone()).or_default().push(product.value / people as i64);
            }
        }
        statistics.continent_production =
            by_continent.into_iter().map(|(continent, values)| (continent, median(values))).collect();
        statistics.wealth = countries.iter().map(|row| (statistics.wealth_of(row), row.code.clone())).collect();
        statistics.wealth.sort();
        Ok(statistics)
    }

    fn wealth_of(&self, country: &CountryRow) -> i64 {
        let people = self.population(country).0;
        self.production(country, people).value / people.max(1) as i64
    }

    /// Everything known about the country as a whole. What is missing is the middle of the countries with the closest production of a person.
    pub fn measures(&self, country: &CountryRow, methods: &mut Methods) -> Vec<Fact> {
        let own = self.wealth_of(country);
        let mut alike: Vec<&(i64, String)> = self.wealth.iter().filter(|(_, code)| *code != country.code).collect();
        alike.sort_by_key(|(wealth, code)| (wealth.abs_diff(own), code));
        Measure::ALL
            .iter()
            .zip(&self.measures)
            .map(|(measure, table)| {
                let code = measure.code();
                if let Some(&(value, year)) = table.get(&country.code) {
                    let method = methods.id(
                        &format!("World Bank, {code}"),
                        &year.to_string(),
                        "published for the country",
                        Confidence::Official,
                    );
                    return Fact { value, method };
                }
                // Nobody moves to or from a place without data.
                let value = if *measure == Measure::NetMigration {
                    0
                } else {
                    median(
                        alike.iter().filter_map(|(_, code)| table.get(code)).map(|known| known.0).take(ALIKE).collect(),
                    )
                };
                let method = methods.id(
                    &format!("World Bank, {code}: no data for this country"),
                    "2015–2025",
                    "the middle of the 15 countries with the closest production of a person",
                    Confidence::Generated,
                );
                Fact { value, method }
            })
            .collect()
    }

    /// The currencies, and which one each country uses. The rate is the one of the largest member that publishes it.
    pub fn currencies(&self, countries: &[CountryRow], methods: &mut Methods) -> (Vec<Currency>, Vec<u16>) {
        let code = |row: &CountryRow| if row.currency.is_empty() { "USD".to_string() } else { row.currency.clone() };
        let mut codes: Vec<String> = countries.iter().map(code).collect();
        codes.sort();
        codes.dedup();
        let rates = &self.measures[Measure::ExchangeRate.index()];
        let currencies = codes
            .iter()
            .map(|currency| {
                let known = countries
                    .iter()
                    .filter(|row| code(row) == *currency)
                    .filter_map(|row| {
                        let &(value, year) = rates.get(&row.code).filter(|known| known.0 > 0)?;
                        // A member that still counts in its old money is not an example.
                        Some((year, self.population(row).0, value))
                    })
                    .max();
                let rate = match known {
                    Some((year, _, value)) => Fact {
                        value,
                        method: methods.id(
                            "World Bank, PA.NUS.FCRF",
                            &year.to_string(),
                            "average of the year in the largest country that uses the currency",
                            Confidence::Official,
                        ),
                    },
                    None => Fact {
                        value: 1_000_000,
                        method: methods.id(
                            "World Bank, PA.NUS.FCRF: no data for this currency",
                            "2026",
                            "counted as one for a dollar on the first day",
                            Confidence::Generated,
                        ),
                    },
                };
                Currency { code: currency.clone(), rate }
            })
            .collect();
        let positions = countries
            .iter()
            .map(|row| codes.binary_search(&code(row)).expect("every currency is in the list") as u16)
            .collect();
        (currencies, positions)
    }

    fn published(&self, country: &str, code: &'static str) -> Option<Known> {
        let &(value, year) = self.tables[code].get(country)?;
        Some(Known {
            value,
            source: format!("World Bank, {code}"),
            period: year.to_string(),
            confidence: Confidence::Official,
        })
    }

    /// The value of the country or, without one, the value in the middle of the world.
    fn or_middle(&self, country: &str, code: &'static str) -> Known {
        self.published(country, code).unwrap_or_else(|| Known {
            value: self.middle[code],
            source: format!("World Bank, {code}: no data for this country, median of the others"),
            period: "2015–2025".into(),
            confidence: Confidence::Generated,
        })
    }

    pub fn population(&self, country: &CountryRow) -> (u64, (String, String)) {
        match self.published(&country.code, "SP.POP.TOTL") {
            Some(known) => (known.value.max(0) as u64, (known.source, known.period)),
            None => (country.population.max(0) as u64, ("GeoNames, countryInfo".into(), "2026".into())),
        }
    }

    fn published_production(&self, country: &str) -> Option<Known> {
        self.published(country, "NY.GDP.MKTP.CD").or_else(|| {
            let (millions, year) = self.other_production.get(country)?;
            Some(Known {
                value: millions * 100_000_000,
                source: "Natural Earth, GDP_MD".into(),
                period: year.clone(),
                confidence: Confidence::Official,
            })
        })
    }

    fn production(&self, country: &CountryRow, people: u64) -> Known {
        self.published_production(&country.code).unwrap_or_else(|| {
            let each = self.continent_production.get(&country.continent).copied().unwrap_or(0);
            Known {
                value: each.saturating_mul(people as i64),
                source: "World Bank, NY.GDP.MKTP.CD: no data for this country, median production of a person in the continent".into(),
                period: "2015–2025".into(),
                confidence: Confidence::Generated,
            }
        })
    }

    /// The population at the start: ages, births, deaths, school and work.
    pub fn vital(&self, country: &CountryRow) -> Vital {
        let people = self.population(country).0.max(1);
        let of = |code| self.or_middle(&country.code, code).value.max(0) as u64;
        let (young, old) = (of("SP.POP.0014.TO.ZS").min(60_000), of("SP.POP.65UP.TO.ZS").min(40_000));
        // Between children and the old, each age has a number of people on the line that joins the two ends.
        let line = |age: u64| (young * 1000 / 15) * (75 - age) / 67 + (old * 1000 / 20) * (age - 7) / 67;
        let middle = apportion(100_000 - young - old, &[line(20) * 10, line(35) * 20, line(55) * 20]);
        let ages: Vec<u32> = [young, middle[0], middle[1], middle[2], old].iter().map(|&share| share as u32).collect();

        // How many times more people die in each age than among young adults. Children die much more where life is short.
        let short = of("SP.DYN.LE00.IN") < 65_000;
        let risk: [u64; 5] = [
            if short { 8 } else { 1 },
            if short { 4 } else { 1 },
            if short { 6 } else { 2 },
            if short { 16 } else { 9 },
            70,
        ];
        let exposed: u128 = ages.iter().zip(risk).map(|(&share, risk)| u128::from(share) * u128::from(risk)).sum();
        // A rate for a thousand people a year, with three digits after the point, becomes a rate for one person a day.
        let daily = |rate: u64, times: u128, over: u128| {
            Rate(
                ((u128::from(rate) * times * 4) << 32)
                    .checked_div(over * 1_000_000 * DAYS_IN_FOUR_YEARS)
                    .map_or(0, |r| r as u64),
            )
        };
        let fertile = u128::from(ages[1]) + u128::from(ages[2]);
        let deaths =
            risk.iter().map(|&risk| daily(of("SP.DYN.CDRT.IN"), u128::from(risk) * 100_000, exposed)).collect();
        let births = daily(of("SP.DYN.CBRT.IN"), 100_000, fertile);

        let adults = people * u64::from(ages[1] + ages[2] + ages[3]) / 100_000;
        let force = self.labour_force(country, people).value.max(0) as u64;
        let employed = force - force * of("SL.UEM.TOTL.ZS").min(100_000) / 100_000;
        let working = (employed * 1000).checked_div(adults).unwrap_or(0).clamp(200, 950) as u32;
        let product = self.production(country, people).value / people as i64;
        let development = development(of("SP.DYN.LE00.IN") as i64, product) as u32;
        Vital { births, deaths, ages, schooled: (development * development / 1000).clamp(50, 950), working }
    }

    fn labour_force(&self, country: &CountryRow, people: u64) -> Known {
        self.published(&country.code, "SL.TLF.TOTL.IN").unwrap_or_else(|| Known {
            value: (people * 48 / 100) as i64,
            source: "Estimate: 48 of every 100 people work or look for work, as in the world".into(),
            period: "2025".into(),
            confidence: Confidence::Generated,
        })
    }

    /// Fills every field of the municipalities of a country.
    pub fn fill(
        &self,
        world: &mut Geography,
        methods: &mut Methods,
        towns: Range<usize>,
        country: &CountryRow,
        brazil: Option<&[BrazilRow]>,
    ) {
        let people: Vec<u64> = world.facts.column(Field::Population)[towns.clone()].iter().map(|&p| p as u64).collect();
        let total: u64 = people.iter().sum();
        let mut table = Table { world, methods, towns };

        let areas: Vec<u64> = people.iter().map(|&p| p.isqrt() + 20).collect();
        if let Some(rows) = brazil {
            let source = |what: &str, year: &str| Known {
                value: 0,
                source: format!("IBGE, {what}"),
                period: year.into(),
                confidence: Confidence::Official,
            };
            table.each(
                Field::Population,
                &source("Censo Demográfico", "2022"),
                "counted in the municipality",
                rows.iter().map(|r| r.population),
            );
            table.each(
                Field::Area,
                &source("Áreas Territoriais", "2022"),
                "measured in the municipality",
                rows.iter().map(|r| r.hectares),
            );
        } else {
            let area = Known {
                value: country.hectares,
                source: "GeoNames, countryInfo".into(),
                period: "2026".into(),
                confidence: Confidence::Official,
            };
            table.share(
                Field::Area,
                &area,
                "area of the country shared out by the square root of the population",
                &areas,
            );
        }

        let production = self.production(country, total);
        let weights: Vec<u64> = people.iter().map(|&p| p * (6 * LOG_ONE + log2(p))).collect();
        match brazil {
            Some(rows) => {
                let reais: Vec<u64> = rows.iter().map(|r| r.product.max(0) as u64).collect();
                let known = Known {
                    value: production.value,
                    source: format!("IBGE, Produto Interno Bruto dos Municípios 2023, and {}", production.source),
                    period: production.period.clone(),
                    confidence: production.confidence,
                };
                let how =
                    "production of the country in dollars shared out by the production of each municipality in reais";
                table.share(Field::Gdp, &known, how, &reais);
            }
            None => table.share(
                Field::Gdp,
                &production,
                "production of the country shared out by population, with more for each person in larger places",
                &weights,
            ),
        }
        let produced: Vec<u64> = table.column(Field::Gdp);
        // Money follows people and production by halves: a place with an oil field and few people does not get all of it.
        let wealth: Vec<u64> =
            people.iter().zip(&produced).map(|(&p, &g)| (u128::from(p) * u128::from(g)).isqrt() as u64).collect();
        let part = |of: &Known, rate: Option<&Known>, percent: i128| {
            let share = i128::from(rate.map_or(100_000, |rate| rate.value.max(0)));
            Known {
                value: (i128::from(of.value) * share * percent / 10_000_000) as i64,
                source: rate.map_or(of.source.clone(), |rate| format!("{}; {}", of.source, rate.source)),
                period: rate.map_or(of.period.clone(), |rate| format!("{}; {}", of.period, rate.period)),
                confidence: rate.map_or(of.confidence, |rate| of.confidence.max(rate.confidence)),
            }
        };
        let rate = |code| self.or_middle(&country.code, code);
        let halves = "shared out half by population and half by production";
        table.share(
            Field::Income,
            &part(&production, None, FAMILIES),
            &format!("{FAMILIES}% of the production goes to families, {halves}"),
            &wealth,
        );
        let local = format!("{LOCAL_BUDGET}% of the national budget goes through municipalities, {halves}");
        table.share(
            Field::Revenue,
            &part(&production, Some(&rate("GC.REV.XGRT.GD.ZS")), LOCAL_BUDGET),
            &local,
            &wealth,
        );
        table.share(
            Field::Spending,
            &part(&production, Some(&rate("GC.XPN.TOTL.GD.ZS")), LOCAL_BUDGET),
            &local,
            &wealth,
        );
        let owed = format!("{LOCAL_DEBT}% of the public debt belongs to municipalities, {halves}");
        table.share(Field::Debt, &part(&production, Some(&rate("GC.DOD.TOTL.GD.ZS")), LOCAL_DEBT), &owed, &wealth);

        let mut force = self.labour_force(country, total);
        // The year of the workers and the year of the population are not always the same.
        force.value = force.value.min((total * 7 / 10) as i64);
        table.share(Field::LabourForce, &force, "shared out by population", &people);
        let workers = table.column(Field::LabourForce);
        let idle = rate("SL.UEM.TOTL.ZS");
        let idle = Known {
            value: (i128::from(force.value) * i128::from(idle.value.clamp(0, 60_000)) / 100_000) as i64,
            ..idle
        };
        table.share(Field::Unemployed, &idle, "unemployment of the country, the same in all of it", &workers);

        let each = |count: u64| Known {
            value: count as i64,
            source: "Estimate".into(),
            period: "2026".into(),
            confidence: Confidence::Generated,
        };
        table.share(
            Field::Companies,
            &each(total / 25),
            &format!("one company for every 25 people, {halves}"),
            &wealth,
        );
        let children = rate("SP.POP.0014.TO.ZS");
        let children =
            Known { value: (i128::from(total) * i128::from(children.value) * 7 / 1_000_000) as i64, ..children };
        table.share(
            Field::SchoolPlaces,
            &children,
            "a place for 7 of every 10 people under 15, shared out by population",
            &people,
        );
        let beds = rate("SH.MED.BEDS.ZS");
        let beds = Known { value: (i128::from(total) * i128::from(beds.value) / 1_000_000) as i64, ..beds };
        let larger: Vec<u64> = people.iter().map(|&p| p * log2(p)).collect();
        table.share(
            Field::HospitalBeds,
            &beds,
            "beds for a thousand people in the country, with more in larger places",
            &larger,
        );
        let killed = rate("VC.IHR.PSRC.P5");
        let killed = Known { value: (i128::from(total) * i128::from(killed.value) / 100_000_000) as i64, ..killed };
        table.share(
            Field::Homicides,
            &killed,
            "homicides for a hundred thousand people in the country, with more in larger places",
            &larger,
        );

        let life = rate("SP.DYN.LE00.IN");
        let income = table.column(Field::Income);
        let values: Vec<i64> = people
            .iter()
            .zip(&income)
            .map(|(&p, &income)| {
                if p == 0 {
                    0
                } else {
                    development(life.value, (i128::from(income) * 100 / FAMILIES / i128::from(p)) as i64)
                }
            })
            .collect();
        let how = "geometric mean of an index of life expectancy in the country and one of income in the municipality";
        let confidence = life.confidence.max(Confidence::Estimated).max(production.confidence);
        table.each(Field::Development, &Known { confidence, ..life }, how, values.into_iter());
    }
}

struct Table<'a> {
    world: &'a mut Geography,
    methods: &'a mut Methods,
    towns: Range<usize>,
}

impl Table<'_> {
    /// Divides a value of the country among its municipalities. An official total becomes an estimate when it is divided.
    fn share(&mut self, field: Field, total: &Known, how: &str, weights: &[u64]) {
        let parts = apportion(total.value.max(0) as u64, weights);
        let confidence =
            if self.towns.len() == 1 { total.confidence } else { total.confidence.max(Confidence::Estimated) };
        self.each(
            field,
            &Known { value: 0, source: total.source.clone(), period: total.period.clone(), confidence },
            how,
            parts.into_iter().map(|p| p as i64),
        );
    }

    fn each(&mut self, field: Field, known: &Known, how: &str, values: impl Iterator<Item = i64>) {
        let method = self.methods.id(&known.source, &known.period, how, known.confidence);
        for (town, value) in self.towns.clone().zip(values) {
            self.world.facts.set(town, field, Fact { value, method });
        }
    }

    fn column(&self, field: Field) -> Vec<u64> {
        self.world.facts.column(field)[self.towns.clone()].iter().map(|&value| value as u64).collect()
    }
}

/// The methods used so far, each one once.
#[derive(Default)]
pub struct Methods {
    pub list: Vec<Method>,
    known: HashMap<Method, MethodId>,
}

impl Methods {
    pub fn id(&mut self, source: &str, period: &str, how: &str, confidence: Confidence) -> MethodId {
        let method = Method { source: source.into(), period: period.into(), how: how.into(), confidence };
        *self.known.entry(method.clone()).or_insert_with(|| {
            self.list.push(method);
            MethodId(u16::try_from(self.list.len() - 1).expect("there are more methods than a package can hold"))
        })
    }
}

fn median(mut values: Vec<i64>) -> i64 {
    values.sort_unstable();
    values.get(values.len() / 2).copied().unwrap_or(0)
}

const LOG_ONE: u64 = 1 << 16;

/// The logarithm in base 2 with 16 bits after the point, worked out by squaring. Zero for zero.
fn log2(value: u64) -> u64 {
    if value == 0 {
        return 0;
    }
    let whole = u64::from(value.ilog2());
    // The number between 1 and 2, with 32 bits after the point.
    let mut rest = (u128::from(value) << 32) >> whole;
    let mut result = whole << 16;
    for bit in (0..16).rev() {
        rest = (rest * rest) >> 32;
        if rest >= 2 << 32 {
            rest >>= 1;
            result |= 1 << bit;
        }
    }
    result
}

/// From 0 to 1000: life from 20 to 85 years and production from US$ 100 to US$ 75,000 a person, as the United Nations measure them.
/// `life` has three digits after the point and `product` is in cents.
fn development(life: i64, product: i64) -> i64 {
    let life = (life - 20_000).clamp(0, 65_000) * 1000 / 65_000;
    let (low, high) = (log2(100 * 100) as i64, log2(75_000 * 100) as i64);
    let income = (log2(product.max(1) as u64) as i64 - low).clamp(0, high - low) * 1000 / (high - low);
    (life * income).isqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_logarithm_is_exact_in_powers_and_close_between_them() {
        assert_eq!(log2(1), 0);
        assert_eq!(log2(1 << 40), 40 << 16);
        assert_eq!(log2(0), 0);
        // log2(10) = 3.3219281, times 65536 = 217706.6
        assert!((217_704..=217_706).contains(&log2(10)), "{}", log2(10));
        assert!((1..5000).all(|n| log2(n) <= log2(n + 1)));
    }

    #[test]
    fn development_follows_life_and_income() {
        assert_eq!(development(85_000, 7_500_000), 1000);
        assert_eq!(development(20_000, 7_500_000), 0);
        assert!(development(76_000, 1_000_000) > development(60_000, 100_000));
    }
}
