//! The numbers of a place as they are today, each with where it came from. They start from what was published and move with the simulation.

use std::ops::Range;

use serde_json::{Map, Value, json};
use sp_core::{CountryId, MunicipalityId, ONE, part, ratio, scale};
use sp_economy::Sector;
use sp_engine::{Social, World};
use sp_geo::{Confidence, Field, Geography};
use sp_society::Service;

/// Everything about money and services in some municipalities of a country, in a year.
pub struct Now {
    pub social: Social,
    pub product: i64,
    pub income: i64,
    pub revenue: i64,
    pub spending: i64,
    pub debt: i64,
    pub force: i64,
    pub idle: i64,
    pub companies: i64,
    pub school_places: i64,
    pub beds: i64,
    pub homicides: i64,
    pub area: i64,
}

/// What each municipality of a country makes in a year. Working it out once serves all of them.
pub type Outputs = Vec<[i64; Sector::COUNT]>;

pub fn outputs(world: &World, country: CountryId) -> Outputs {
    world
        .state()
        .economy
        .outputs_of(world.geography(), world.links(), country)
        .into_iter()
        .map(|sectors| sectors.map(|month| month * 12))
        .collect()
}

pub fn now(world: &World, country: CountryId, towns: Range<usize>, outputs: &Outputs) -> Now {
    let (geography, state) = (world.geography(), world.state());
    let nation = &state.economy.nations[country.index()];
    let first = geography.municipalities_of(country).start;
    let social = world.social(country, towns.clone());
    let product: i64 = outputs[towns.start - first..towns.end - first].iter().flatten().sum();
    // Families receive half by what is made there and half by how many they are.
    let whole = nation.income * 12;
    let people = state.population.of_towns(geography.municipalities_of(country)) as i64;
    let income =
        (scale(whole, product, (nation.months[0] * 12).max(1)) + scale(whole, social.people, people.max(1))) / 2;
    let sum = |column: &[i64]| column[towns.clone()].iter().sum::<i64>();
    let locals = &state.economy.towns;
    let force = part(social.adults, world.willing(country)).max(social.at_work);
    let known = |field: Field| geography.total(towns.clone(), field);
    let better = |service: Service| {
        let start: i64 = towns
            .clone()
            .map(|town| {
                i64::from(world.ground().offers[town][service.index()])
                    * geography.facts.column(Field::Population)[town]
            })
            .sum::<i64>()
            / known(Field::Population).max(1);
        ratio(social.offers[service.index()], start.max(1))
    };
    let crowd = &state.companies.crowds[country.index()];
    let all_companies = geography.total(geography.municipalities_of(country), Field::Companies).max(1);
    Now {
        product,
        income,
        revenue: sum(&locals.revenue) * 12,
        spending: sum(&locals.spending) * 12,
        debt: sum(&locals.debt),
        force,
        idle: force - social.at_work,
        companies: scale(known(Field::Companies), crowd.count, all_companies),
        school_places: part(known(Field::SchoolPlaces), better(Service::Education)),
        beds: part(known(Field::HospitalBeds), better(Service::Health)),
        homicides: scale(social.violence, social.people, 10_000_000),
        area: known(Field::Area),
        social,
    }
}

/// Where the first value of a field came from. In a country the municipalities can have several origins: the weakest one is shown.
pub fn origin(geography: &Geography, towns: Range<usize>, field: Field) -> Value {
    let mut worst = geography.facts.get(towns.start, field).method;
    for town in towns {
        let method = geography.facts.get(town, field).method;
        if geography.methods[usize::from(method.0)].confidence > geography.methods[usize::from(worst.0)].confidence {
            worst = method;
        }
    }
    let method = &geography.methods[usize::from(worst.0)];
    json!({ "confidence": method.confidence.label(), "source": method.source, "period": method.period, "how": method.how })
}

/// Every figure of a place, with its origin. The ones for each person are worked out here, never in the interface.
pub fn figures(world: &World, country: CountryId, towns: Range<usize>) -> Map<String, Value> {
    let geography = world.geography();
    let now = now(world, country, towns.clone(), &outputs(world, country));
    let mut out = Map::new();
    let people = now.social.people;
    let mut put = |key: &str, field: Field, value: Option<f64>| {
        // The area is what was measured. Everything else is as old as the game.
        let mut origin = origin(geography, towns.clone(), field);
        origin["live"] = json!(field != Field::Area);
        out.insert(key.into(), json!({ "value": value, "origin": origin }));
    };
    let money = |cents: i64| Some(cents as f64 / 100.0);
    let count = |value: i64| Some(value as f64);
    let each = |value: i64, whole: i64, scale: f64| (whole > 0).then_some(value as f64 * scale / whole as f64);
    put("population", Field::Population, count(people));
    put("area", Field::Area, count(now.area));
    put("gdp", Field::Gdp, money(now.product));
    put("income", Field::Income, money(now.income));
    put("revenue", Field::Revenue, money(now.revenue));
    put("spending", Field::Spending, money(now.spending));
    put("debt", Field::Debt, money(now.debt));
    put("labourForce", Field::LabourForce, count(now.force));
    put("unemployed", Field::Unemployed, count(now.idle));
    put("companies", Field::Companies, count(now.companies));
    put("schoolPlaces", Field::SchoolPlaces, count(now.school_places));
    put("hospitalBeds", Field::HospitalBeds, count(now.beds));
    put("homicides", Field::Homicides, count(now.homicides));
    put("development", Field::Development, count(now.social.development));
    put("gdpPerPerson", Field::Gdp, each(now.product, people, 0.01));
    put("incomePerPerson", Field::Income, each(now.income, people, 0.01));
    put("unemployment", Field::Unemployed, each(now.idle, now.force, 100.0));
    put("bedsPerTenThousand", Field::HospitalBeds, each(now.beds, people, 10_000.0));
    put("homicidesPerHundredThousand", Field::Homicides, Some(now.social.violence as f64 / 100.0));
    put("debtOfRevenue", Field::Debt, each(now.debt, now.revenue, 100.0));
    put("density", Field::Population, each(people, now.area, 100.0));
    out
}

/// How much of what a place makes comes from each sector, in percent.
pub fn makes(world: &World, country: CountryId, towns: Range<usize>) -> [f64; Sector::COUNT] {
    let first = world.geography().municipalities_of(country).start;
    let mut sectors = [0; Sector::COUNT];
    for town in &outputs(world, country)[towns.start - first..towns.end - first] {
        sectors.iter_mut().zip(town).for_each(|(sum, &made)| *sum += made);
    }
    let whole: i64 = sectors.iter().sum::<i64>().max(1);
    sectors.map(|made| percent(ratio(made, whole)))
}

/// The services and the social indicators of a place, ready to be read.
pub fn social(social: &Social) -> Value {
    json!({
        "poverty": percent(social.poverty), "inequality": percent(social.inequality), "life": social.life as f64 / 1000.0,
        "babies": social.babies as f64 / 1000.0, "literacy": percent(social.literacy), "schooling": percent(social.schooling),
        "hunger": percent(social.hunger), "sanitation": percent(social.sanitation), "health": percent(social.health),
        "development": social.development, "mobility": social.mobility, "violence": social.violence as f64 / 100.0,
        "content": social.content as f64 / 10.0, "offers": social.offers.map(|offer| offer as f64 / 10.0),
    })
}

/// Millionths as a number of a hundred.
pub fn percent(value: i64) -> f64 {
    value as f64 * 100.0 / ONE as f64
}

/// Cents as dollars.
pub fn dollars(cents: i64) -> f64 {
    cents as f64 / 100.0
}

pub fn country_of(geography: &Geography, town: usize) -> CountryId {
    geography.country_of(MunicipalityId::from_index(town))
}

/// How well a published measure of a country is known.
pub fn confidence_of(geography: &Geography, country: CountryId, measure: sp_geo::Measure) -> (Confidence, Value) {
    let fact = geography.country(country).measures[measure.index()];
    let method = &geography.methods[usize::from(fact.method.0)];
    (
        method.confidence,
        json!({ "confidence": method.confidence.label(), "source": method.source, "period": method.period, "how": method.how }),
    )
}
