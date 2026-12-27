//! The numbers people talk about, worked out from what the simulation knows (ECO-13, SOC-13). None of them is typed in: each one starts from what
//! was published about the country and moves with the people, the services and the money of the place.

use std::ops::Range;

use sp_core::{CountryId, ONE, part, ratio, scale};
use sp_economy::{Basket, Debtor, Economy, Flow};
use sp_geo::{Geography, Measure};
use sp_geopolitics::Affairs;
use sp_geopolitics::brief::Brief;
use sp_people::{AGES, GROUPS, Group, Population};
use sp_society::{Ground, Service, Society};

use crate::statistics::{Line, Series};

/// The social indicators of a place: a country, a region or a municipality.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Social {
    pub people: i64,
    pub ages: [i64; AGES],
    /// How many have a low, a middle and a high income.
    pub incomes: [i64; 3],
    pub poverty: i64,
    pub inequality: i64,
    /// In thousandths of a year.
    pub life: i64,
    /// For a million births.
    pub babies: i64,
    pub literacy: i64,
    /// Adults who finished school.
    pub schooling: i64,
    pub hunger: i64,
    pub sanitation: i64,
    pub health: i64,
    pub development: i64,
    pub mobility: i64,
    /// Homicides a year for ten million people.
    pub violence: i64,
    /// The average of the services, from 0 to 1000.
    pub offers: [i64; Service::COUNT],
    pub content: i64,
    /// People at work, and people of 15 to 64.
    pub at_work: i64,
    pub adults: i64,
}

/// How unequal three incomes are, when a middle one is three times a low one and a high one is twelve times.
fn spread(incomes: [i64; 3]) -> i64 {
    let people: i64 = incomes.iter().sum();
    if people == 0 {
        return 0;
    }
    let money = [incomes[0], incomes[1] * 3, incomes[2] * 12];
    let all: i64 = money.iter().sum();
    // The Gini index of three steps: one less the double of the area under the line.
    let (mut below, mut area) = (0_i128, 0_i128);
    for (&count, &money) in incomes.iter().zip(&money) {
        area += i128::from(count) * (2 * below + i128::from(money));
        below += i128::from(money);
    }
    ONE - (area * i128::from(ONE) / (i128::from(people) * i128::from(all))) as i64
}

/// What a person of the country produces against the first day, in millionths.
pub fn richer(geography: &Geography, economy: &Economy, population: &Population, country: CountryId) -> i64 {
    let towns = geography.municipalities_of(country);
    let total = |field| geography.total(towns.clone(), field);
    let first = total(sp_geo::Field::Gdp) / total(sp_geo::Field::Population).max(1);
    let now = economy.nations[country.index()].year() / (population.of_towns(towns.clone()) as i64).max(1);
    if first == 0 || now == 0 { ONE } else { ratio(now, first).clamp(ONE / 10, 20 * ONE) }
}

pub fn social(
    geography: &Geography,
    ground: &Ground,
    population: &Population,
    society: &Society,
    country: CountryId,
    towns: Range<usize>,
    richer: i64,
) -> Social {
    let mut place = Social::default();
    let (mut finished, mut offers, mut first) = (0, [0_i64; Service::COUNT], [0_i64; Service::COUNT]);
    let (mut deaths, mut violence, mut content, mut development) = (0, 0, 0, 0);
    for (town, groups) in towns.clone().zip(population.groups_in(towns).as_chunks::<GROUPS>().0) {
        let mut people = 0;
        for (at, &count) in groups.iter().enumerate() {
            let (group, count) = (Group::at(at), i64::from(count));
            people += count;
            place.ages[group.age] += count;
            place.incomes[group.income] += count;
            if group.age > 0 && group.schooled {
                finished += count;
            }
            if (1..AGES - 1).contains(&group.age) {
                place.adults += count;
                place.at_work += if group.working { count } else { 0 };
            }
        }
        let state = &society.towns[town];
        place.people += people;
        for at in 0..Service::COUNT {
            offers[at] += people * i64::from(state.offer[at]);
            first[at] += people * i64::from(ground.offers[town][at]);
        }
        deaths += people * i64::from(state.deaths);
        violence += people * i64::from(state.violence);
        content += people * i64::from(state.content);
        development += people * i64::from(state.development);
    }
    if place.people == 0 {
        return place;
    }
    let known = geography.country(country);
    let of = |measure: Measure| known.measure(measure);
    let average = |sum: i64| sum / place.people;
    let (offers, first) = (offers.map(average), first.map(average));
    let whole = &society.climates[country.index()].average;
    let start = sp_people::population::incomes(
        geography.total(geography.municipalities_of(country), sp_geo::Field::Development),
    )
    .map(|share| share as i64);
    let low = ratio(place.incomes[0], place.people);
    // The line of poverty buys the same as on the first day, so a country that grows leaves people above it.
    let poor = scale(of(Measure::Poverty).max(1_000), low, start[0] * 1000);
    let more_work = ONE + (i64::from(whole.without_work) - 1000) * 200;
    place.poverty = part(scale(poor, ONE, richer), more_work).clamp(500, 950_000);
    place.inequality = (of(Measure::Inequality)
        + (spread(place.incomes) - spread(start)) * 6 / 10
        + society.climates[country.index()].rule.inequality)
        .clamp(180_000, 750_000);
    let missing = |service: Service| ratio(1010 - offers[service.index()], 1010 - first[service.index()].min(1000));
    // A place behind its country has less of a life than the average that was published.
    let behind = (average(development) - i64::from(whole.development)) * 12;
    place.life = (of(Measure::LifeExpectancy) / 10 + (1000 - average(deaths)) * 13 + behind).clamp(35_000, 95_000);
    // Clean water, food and vaccines hold most of the result when hospitals get a little worse.
    place.babies = part(of(Measure::InfantMortality) / 10, (missing(Service::Health) + ONE) / 2).max(1_000);
    // Adults learned long ago. Better schools change them little by little, and `schooling` tells the rest.
    let unread = part(ONE - of(Measure::Literacy).clamp(0, ONE), (missing(Service::Education) + 3 * ONE) / 4);
    place.literacy = (ONE
        - part(unread, ratio(1000 - average(development).min(990), 1000 - i64::from(whole.development).min(990))))
    .clamp(100_000, 999_000);
    place.schooling = ratio(finished, place.people - place.ages[0]);
    place.hunger = part(of(Measure::Hunger).max(5_000), ratio(place.poverty, of(Measure::Poverty).max(1_000)))
        .clamp(1_000, 800_000);
    place.sanitation = offers[Service::Water.index()] * 1000;
    place.health = offers[Service::Health.index()] * 1000;
    place.development = average(development);
    place.mobility = (offers[Service::Education.index()] * 6 + (ONE - place.inequality) / 1000 * 4) / 10;
    place.violence = average(violence);
    place.content = average(content);
    place.offers = offers;
    place
}

/// The line of a country for a month.
/// What a country is for the others, in the line of the month.
pub fn abroad(line: &mut Line, affairs: &Affairs, briefs: &[Brief], at: usize) {
    if !briefs[at].lived {
        return;
    }
    let id = CountryId(at as u32);
    let posture = &affairs.postures[at];
    let others = (0..briefs.len()).filter(|&other| other != at && briefs[other].lived);
    let (trust, count) =
        others.fold((0, 0), |sum, other| (sum.0 + affairs.ties.trust(id, CountryId(other as u32)), sum.1 + 1));
    let mut set = |series: Series, value: i64| line[series as usize] = value;
    set(Series::Readiness, posture.forces.ready.iter().sum::<i64>() / 3);
    set(Series::Power, briefs[at].power);
    set(Series::WorldTrust, trust / count.max(1));
    set(Series::Tension, affairs.tension_of(id));
    set(Series::Clean, posture.energy.clean());
    set(Series::Carbon, posture.energy.carbon);
    set(Series::Margin, posture.energy.margin);
}

pub fn line(
    geography: &Geography,
    ground: &Ground,
    population: &Population,
    society: &Society,
    economy: &Economy,
    country: CountryId,
) -> Line {
    let place = social(
        geography,
        ground,
        population,
        society,
        country,
        geography.municipalities_of(country),
        richer(geography, economy, population, country),
    );
    let nation = &economy.nations[country.index()];
    let currency = economy.currency_of(geography, country);
    let climate = &society.climates[country.index()];
    let ((births, deaths), (arrived, left)) = (population.changes(country), population.moves(country));
    let mut line = [0; Series::COUNT];
    let mut set = |series: Series, value: i64| line[series as usize] = value;
    set(Series::People, place.people);
    set(Series::Children, place.ages[0]);
    set(Series::Old, place.ages[AGES - 1]);
    set(Series::Births, births as i64);
    set(Series::Deaths, deaths as i64);
    set(Series::Arrived, arrived as i64);
    set(Series::Left, left as i64);
    set(Series::Product, nation.months[0]);
    set(Series::Consumption, nation.demand.consumption);
    set(Series::Investment, nation.demand.investment);
    set(Series::Public, nation.demand.public);
    set(Series::Exports, nation.demand.exports);
    set(Series::Imports, nation.demand.imports);
    set(Series::Revenue, nation.revenue());
    set(Series::Spending, nation.nation_spending() + nation.interest());
    set(Series::Interest, nation.interest());
    set(Series::Debt, nation.debt());
    set(Series::Wages, nation.wages + nation.public_wages);
    set(Series::Income, nation.income);
    set(Series::ForeignInvestment, nation.book.flow(Flow::ForeignInvestment));
    // The reserves of a shared currency are counted once, in its largest country.
    let home = currency.home == Some(country.0);
    set(Series::Reserves, if home { currency.reserves } else { 0 });
    set(Series::Credit, nation.book.owed(Debtor::Families) + nation.book.owed(Debtor::Companies));
    set(Series::Employed, nation.employed);
    set(Series::Force, nation.force);
    set(Series::Level, nation.level);
    set(Series::Dollar, currency.dollar);
    set(Series::Policy, currency.policy);
    set(Series::Inflation, nation.inflation());
    set(Series::Confidence, nation.confidence);
    set(Series::Productivity, nation.productivity);
    set(Series::Rating, nation.notch);
    set(Series::Pension, nation.pension);
    set(Series::LeastWage, nation.least_wage());
    set(Series::Approval, climate.approval);
    set(Series::Trust, climate.trust * 1000);
    set(Series::Violence, place.violence);
    set(Series::Poverty, place.poverty);
    set(Series::Inequality, place.inequality);
    set(Series::LifeExpectancy, place.life);
    set(Series::InfantMortality, place.babies);
    set(Series::Literacy, place.literacy);
    set(Series::Schooling, place.schooling);
    set(Series::Hunger, place.hunger);
    set(Series::Sanitation, place.sanitation);
    set(Series::HealthAccess, place.health);
    set(Series::Development, place.development);
    set(Series::Mobility, place.mobility);
    set(Series::Defence, nation.areas[sp_economy::Area::Defence.index()]);
    set(Series::Profits, nation.profits * 12);
    let offer = |service: Service| i64::from(climate.average.offer[service.index()]);
    set(Series::Roads, offer(Service::Transport));
    set(Series::Water, offer(Service::Water));
    set(Series::Grid, offer(Service::Energy));
    set(Series::Internet, offer(Service::Internet));
    let prices = [
        Series::FoodPrices,
        Series::HousingPrices,
        Series::TransportPrices,
        Series::HealthPrices,
        Series::SchoolPrices,
        Series::OtherPrices,
    ];
    for (at, series) in prices.into_iter().enumerate() {
        set(series, nation.parts[Basket::ALL[at].index()]);
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inequality_is_zero_when_all_are_the_same_and_grows_with_the_rich() {
        assert_eq!(spread([0, 900, 0]), 0);
        assert_eq!(spread([0, 0, 0]), 0);
        let (few, more) = (spread([500, 450, 50]), spread([700, 200, 100]));
        assert!((200_000..more).contains(&few) && more < 700_000, "{few} {more}");
    }
}
