//! The world on other days (MOD-05): the data package with other people, other production and other lives. The places, the borders and the names are
//! the ones of today.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::fact::{Confidence, Field, Measure, Method, MethodId};
use crate::geography::{Country, Geography};

/// A percent for each continent, and for the countries that are different from the rest of theirs.
#[derive(Clone, Debug, Deserialize)]
pub struct Percents {
    continents: BTreeMap<String, i64>,
    countries: BTreeMap<String, i64>,
}

impl Percents {
    fn of(&self, country: &Country) -> i64 {
        self.countries.get(&country.code).or_else(|| self.continents.get(&country.continent)).copied().unwrap_or(100)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Members {
    pub number: u8,
    pub members: Vec<String>,
}

/// Two groups that did not trust each other, and how much tension there was, from 0 to 1000.
#[derive(Clone, Debug, Deserialize)]
pub struct Rivals(pub Vec<String>, pub Vec<String>, pub i16);

/// How the world was on a day.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastYear {
    pub id: String,
    pub start: String,
    pub pt: String,
    pub note_pt: String,
    pub en: String,
    pub note_en: String,
    people: Percents,
    product: Percents,
    /// By the name of a measure, for rich and for poor countries.
    measures: BTreeMap<String, [i64; 2]>,
    births: [i64; 2],
    deaths: [i64; 2],
    ages: [i64; 5],
    /// In tenths of a percent.
    inflation: BTreeMap<String, i64>,
    growth: i64,
    pub warming: i64,
    pub no_votes: Vec<String>,
    pub juntas: Vec<String>,
    pub organizations: Vec<Members>,
    pub friends: Vec<Vec<String>>,
    pub rivals: Vec<Rivals>,
}

#[derive(Deserialize)]
struct File {
    years: Vec<PastYear>,
}

/// As GeoNames calls them.
const CONTINENTS: [&str; 7] = ["AF", "AN", "AS", "EU", "NA", "OC", "SA"];

/// The days a game can begin on, besides today.
///
/// # Panics
///
/// When the file that comes with the program is wrong, which a test makes impossible.
pub fn past_years() -> &'static [PastYear] {
    static READ: OnceLock<Vec<PastYear>> = OnceLock::new();
    READ.get_or_init(|| {
        let file: File =
            serde_json::from_str(include_str!("../../../data/history/history.json")).expect("the past is wrong");
        for year in &file.years {
            let known = |name: &String| Measure::ALL.iter().any(|measure| format!("{measure:?}") == *name);
            assert!(year.measures.keys().all(known), "{}: a measure that does not exist", year.id);
            let whole = |one: &Percents| CONTINENTS.iter().all(|code| one.continents.contains_key(*code));
            assert!(whole(&year.people) && whole(&year.product), "{}: a continent is missing", year.id);
        }
        file.years
    })
}

pub fn past_year(id: &str) -> Option<&'static PastYear> {
    past_years().iter().find(|year| year.id == id)
}

/// A percent is a whole that cannot be more than everybody.
const SHARES: [Measure; 8] = [
    Measure::Electricity,
    Measure::Water,
    Measure::Sanitation,
    Measure::Literacy,
    Measure::Internet,
    Measure::Vaccination,
    Measure::Urban,
    Measure::Hunger,
];

impl Geography {
    /// The same places on another day.
    pub fn as_of(&self, year: &PastYear) -> Self {
        let mut then = self.clone();
        then.methods.push(Method {
            source: "Superpolitical".into(),
            period: year.id.clone(),
            how: "value of today, with a percent for the year written by hand".into(),
            confidence: Confidence::Generated,
        });
        let method = MethodId(then.methods.len() as u16 - 1);
        for id in self.country_ids() {
            let country = self.country(id);
            let towns = self.municipalities_of(id);
            let (people, product) = (year.people.of(country), year.product.of(country));
            // Between 4,000 and 30,000 dollars a year, a country is more and more like the rich ones.
            let count = self.total(towns.clone(), Field::Population).max(1);
            let each = self.total(towns.clone(), Field::Gdp) / count / 100;
            let rich = ((each - 4_000) * 100 / 26_000).clamp(0, 100);
            let mixed = |[wealthy, poor]: [i64; 2]| (wealthy * rich + poor * (100 - rich)) / 100;
            for town in towns {
                for &field in Field::ALL {
                    // In parts of ten thousand: two percent of a third is not nothing.
                    let part = match field {
                        Field::Area => continue,
                        Field::Development => 10_000 - (100 - mixed(year.measures["LifeExpectancy"])) * 120,
                        Field::Gdp | Field::Income | Field::Revenue | Field::Spending | Field::Debt => people * product,
                        Field::HospitalBeds => people * (100 + mixed(year.measures["Doctors"])) / 2,
                        Field::SchoolPlaces => people * mixed(year.measures["Literacy"]),
                        _ => people * 100,
                    };
                    let mut fact = self.facts.get(town, field);
                    fact.value = (i128::from(fact.value) * i128::from(part) / 10_000) as i64;
                    if field == Field::Population && self.facts.get(town, field).value > 0 {
                        fact.value = fact.value.max(1);
                    }
                    then.facts.set(town, field, crate::Fact { value: fact.value, method });
                }
                for place in self.localities_of(sp_core::MunicipalityId::from_index(town)) {
                    let count = &mut then.localities.populations[place];
                    *count = (u64::from(*count) * people as u64 / 100) as u32;
                }
            }
            let one = &mut then.countries[id.index()];
            for (name, factors) in &year.measures {
                let measure = Measure::ALL.iter().find(|measure| format!("{measure:?}") == *name).expect("checked");
                let fact = &mut one.measures[measure.index()];
                fact.value = fact.value * mixed(*factors) / 100;
                if SHARES.contains(measure) {
                    fact.value = fact.value.min(1_000_000);
                }
                fact.method = method;
            }
            let scaled = |fact: &mut crate::Fact, part: i64| {
                fact.value = (i128::from(fact.value) * i128::from(part) / 10_000) as i64;
                fact.method = method;
            };
            scaled(&mut one.measures[Measure::Reserves.index()], people * product);
            scaled(&mut one.measures[Measure::NetMigration.index()], people * 50);
            if let Some(&tenths) = year.inflation.get(&one.code) {
                one.measures[Measure::Inflation.index()] = crate::Fact { value: tenths * 1_000, method };
            }
            let growth = &mut one.measures[Measure::Growth.index()];
            growth.value += year.growth * 1_000;
            // Families were larger, lives were shorter, and there were more young people.
            let vital = &mut one.vital;
            let most = sp_core::Rate::of(105, 1_000 * 365).0;
            vital.births.0 = (vital.births.0 * mixed(year.births) as u64 / 100).min(most.max(vital.births.0));
            for rate in &mut vital.deaths {
                rate.0 = rate.0 * mixed(year.deaths) as u64 / 100;
            }
            let weights: Vec<u64> =
                vital.ages.iter().zip(year.ages).map(|(&share, percent)| u64::from(share) * percent as u64).collect();
            let whole = vital.ages.iter().map(|&share| u64::from(share)).sum();
            vital.ages = sp_core::apportion(whole, &weights).into_iter().map(|share| share as u32).collect();
            vital.schooled = (i64::from(vital.schooled) * mixed(year.measures["SecondarySchool"]) / 100).max(5) as u32;
        }
        then
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_right() {
        assert_eq!(
            past_years().iter().map(|year| year.id.as_str()).collect::<Vec<_>>(),
            ["1945", "1964", "1989", "2008"]
        );
        assert!(past_year("1500").is_none());
    }
}
