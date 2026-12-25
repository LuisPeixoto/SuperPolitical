//! The rules written by hand in `data/rules`: divisions, offices, standing, names.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use sp_core::{Date, Moment, OfficeRule};
use sp_geo::{Confidence, Culture, Offices, RuleOrigin, Standing};

use crate::sources::{Result, json};

pub struct Rules {
    levels: BTreeMap<String, LevelRule>,
    offices: BTreeMap<String, OfficesRule>,
    countries: CountriesRule,
    names: NamesRule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The number of the division of the source.
    Division(usize),
    /// The source does not have it: municipalities are built around towns.
    Towns,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LevelRule {
    level: Option<LevelText>,
    region: String,
    municipality: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LevelText {
    Division(usize),
    Towns(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OfficesRule {
    fiscal: Option<FiscalText>,
    head: Option<OfficeText>,
    legislature: Option<OfficeText>,
    region: Option<OfficeText>,
    municipality: Option<OfficeText>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OfficeText {
    vote: Option<String>,
    start: Option<String>,
    #[serde(default)]
    limit: u8,
    /// Only for what was checked: the page where it was read.
    source: Option<String>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FiscalText {
    start: String,
    source: Option<String>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize)]
struct CountriesRule {
    names: BTreeMap<String, String>,
    areas: BTreeMap<String, String>,
    disputed: Vec<String>,
    dependent: Vec<String>,
}

#[derive(Deserialize)]
struct NamesRule {
    continents: BTreeMap<String, String>,
    cultures: BTreeMap<String, CultureRule>,
}

#[derive(Deserialize)]
struct CultureRule {
    countries: Vec<String>,
    female: Vec<String>,
    male: Vec<String>,
    family: Vec<String>,
    order: String,
    skin: Vec<u32>,
    hair: Vec<u32>,
    scarf: u32,
}

impl Rules {
    pub fn read(folder: &Path) -> Result<Self> {
        fn file<T: DeserializeOwned>(folder: &Path, name: &str) -> Result<T> {
            json(&fs::read(folder.join(name)).map_err(|e| format!("{name}: {e}"))?, name)
        }
        fn by_country<T: DeserializeOwned>(folder: &Path, name: &str) -> Result<BTreeMap<String, T>> {
            let mut all: BTreeMap<String, serde_json::Value> = file(folder, name)?;
            all.remove("$comment");
            all.into_iter()
                .map(|(key, value)| {
                    Ok((key.clone(), serde_json::from_value(value).map_err(|e| format!("{name}, {key}: {e}"))?))
                })
                .collect()
        }
        Ok(Self {
            levels: by_country(folder, "levels.json")?,
            offices: by_country(folder, "offices.json")?,
            countries: file(folder, "countries.json")?,
            names: file(folder, "names.json")?,
        })
    }

    /// Every country named in the rules exists. A typing mistake would otherwise be ignored in silence.
    pub fn check(&self, known: &[&str]) -> Result<()> {
        let named = self.levels.keys().chain(self.offices.keys()).filter(|code| *code != "default");
        let named =
            named.chain(self.countries.names.keys()).chain(&self.countries.disputed).chain(&self.countries.dependent);
        let unknown: Vec<&String> = named
            .chain(self.names.cultures.values().flat_map(|c| &c.countries))
            .filter(|code| !known.contains(&code.as_str()))
            .collect();
        if unknown.is_empty() {
            Ok(())
        } else {
            Err(format!("data/rules has countries that do not exist: {unknown:?}"))
        }
    }

    pub fn level(&self, country: &str) -> Result<Option<Level>> {
        match self.levels.get(country).and_then(|rule| rule.level.as_ref()) {
            None => Ok(None),
            Some(LevelText::Division(level @ 1..=4)) => Ok(Some(Level::Division(*level))),
            Some(LevelText::Towns(text)) if text == "towns" => Ok(Some(Level::Towns)),
            Some(_) => Err(format!("levels.json, {country}: the level is a number from 1 to 4 or “towns”")),
        }
    }

    /// What the country calls its first division and its local government.
    pub fn words(&self, country: &str) -> Result<(String, String)> {
        let rule =
            self.levels.get(country).or_else(|| self.levels.get("default")).ok_or("levels.json has no default")?;
        Ok((rule.region.clone(), rule.municipality.clone()))
    }

    pub fn standing(&self, country: &str) -> Standing {
        let has = |list: &[String]| list.iter().any(|code| code == country);
        match (has(&self.countries.disputed), has(&self.countries.dependent)) {
            (true, _) => Standing::Disputed,
            (_, true) => Standing::Dependent,
            _ => Standing::Sovereign,
        }
    }

    pub fn name_pt(&self, country: &str) -> Option<&String> {
        self.countries.names.get(country)
    }

    pub fn area_pt(&self, area: &str) -> Option<&String> {
        self.countries.areas.get(area)
    }

    /// The offices of a country. `position` spreads the votes of the countries without rules over the years.
    pub fn offices(&self, country: &str, position: usize) -> Result<Offices> {
        let default = self.offices.get("default").ok_or("offices.json has no default")?;
        let own = self.offices.get(country);
        let mut origins = Vec::new();
        let mut office = |name: &str, of: fn(&OfficesRule) -> &Option<OfficeText>| {
            let fail = |e: String| format!("offices.json, {country}, {name}: {e}");
            if let Some(text) = own.and_then(|own| of(own).as_ref()) {
                origins.push(origin(text.source.as_deref(), &text.note));
                return office_rule(text).map_err(fail);
            }
            origins.push(by_default());
            let mut rule = office_rule(of(default).as_ref().ok_or_else(|| fail("no default".into()))?).map_err(fail)?;
            if let Some(vote) = &mut rule.vote {
                vote.from += (position % usize::from(vote.every)) as i32;
            }
            Ok::<OfficeRule, String>(rule)
        };
        let head = office("head", |r| &r.head)?;
        let legislature = office("legislature", |r| &r.legislature)?;
        let region = office("region", |r| &r.region)?;
        let municipality = office("municipality", |r| &r.municipality)?;
        let fiscal = match own.and_then(|own| own.fiscal.as_ref()) {
            Some(text) => {
                origins.push(origin(text.source.as_deref(), &text.note));
                text
            }
            None => {
                origins.push(by_default());
                default.fiscal.as_ref().ok_or("offices.json has no default fiscal year")?
            }
        };
        Ok(Offices { head, legislature, region, municipality, fiscal: fiscal.start.parse()?, origins })
    }

    /// The cultures and, for a country, the position of its own.
    pub fn cultures(&self) -> Vec<Culture> {
        let culture = |(name, rule): (&String, &CultureRule)| Culture {
            name: name.clone(),
            female: rule.female.clone(),
            male: rule.male.clone(),
            family: rule.family.clone(),
            family_first: rule.order == "family-given",
            skin: rule.skin.clone(),
            hair: rule.hair.clone(),
            scarf: rule.scarf,
        };
        self.names.cultures.iter().map(culture).collect()
    }

    pub fn culture_of(&self, country: &str, continent: &str) -> Result<u16> {
        let own = self.names.cultures.iter().position(|(_, rule)| rule.countries.iter().any(|code| code == country));
        let position = own.or_else(|| {
            let fallback = self.names.continents.get(continent)?;
            self.names.cultures.keys().position(|name| name == fallback)
        });
        position.map(|p| p as u16).ok_or_else(|| format!("names.json has no culture for {country}"))
    }
}

fn origin(source: Option<&str>, note: &str) -> RuleOrigin {
    let confidence = if source.is_some() { Confidence::Official } else { Confidence::Estimated };
    let source = source.unwrap_or("general knowledge");
    RuleOrigin { confidence, source: source.into(), note: note.into() }
}

fn by_default() -> RuleOrigin {
    RuleOrigin { confidence: Confidence::Generated, source: "default rule".into(), note: String::new() }
}

/// `jan 5 +1` is 5 January of the year after the vote.
fn office_rule(text: &OfficeText) -> Result<OfficeRule> {
    let start = text.start.as_deref().unwrap_or("jan 1");
    let (start, start_years) = match start.split_once(" +") {
        Some((start, years)) => (start, years.parse().map_err(|_| format!("“{start} +{years}” is not a day"))?),
        None => (start, 0),
    };
    let rule = OfficeRule {
        vote: text.vote.as_deref().map(str::parse).transpose()?,
        start: start.parse::<Moment>()?,
        start_years,
        limit: text.limit,
    };
    check_terms(&rule)?;
    Ok(rule)
}

/// Who wins takes office within nine months, in every election for forty years. A start on the day of the vote or before it would wait for the
/// next year without anybody noticing.
fn check_terms(rule: &OfficeRule) -> Result<()> {
    let Some(cycle) = rule.vote else { return Ok(()) };
    let mut vote = cycle.after(Date::new(2020, 1, 1).ok_or("the first day is wrong")?);
    while vote.year() < 2060 {
        let start = rule.starts_after(vote);
        if start.days() - vote.days() > 270 {
            return Err(format!("the winner of {vote} would only start on {start}"));
        }
        vote = cycle.after(vote);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(vote: &str, start: &str) -> Result<OfficeRule> {
        office_rule(&OfficeText {
            vote: Some(vote.into()),
            start: Some(start.into()),
            limit: 0,
            source: None,
            note: String::new(),
        })
    }

    #[test]
    fn a_winner_who_would_wait_a_year_is_a_mistake_in_the_rule() {
        assert!(rule("4@2026 oct sun1", "jan 5 +1").is_ok());
        // The second Sunday of February goes from the 8th to the 14th: it works in 2026 and fails in other years.
        assert!(rule("4@2026 feb sun2", "feb 12").unwrap_err().contains("would only start"));
        assert!(rule("4@2026 feb sun2", "feb 15").is_ok());
    }
}
