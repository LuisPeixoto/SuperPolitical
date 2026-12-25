//! What is written down on the first day of each month, for charts and comparisons.

use sp_core::codec;
use sp_core::{Cadence, CountryId, Date};
use sp_geo::Geography;
use sp_people::{AGES, GROUPS, Group, Population};

/// One line for each month and, inside it, one value for each country.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statistics {
    months: Vec<Date>,
    people: Vec<u64>,
    children: Vec<u64>,
    old: Vec<u64>,
    /// Since the first day.
    births: Vec<u64>,
    deaths: Vec<u64>,
}

codec!(Statistics { months, people, children, old, births, deaths });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Series {
    People,
    /// Under 15 years old.
    Children,
    /// 65 or more.
    Old,
    Births,
    Deaths,
}

impl Statistics {
    /// Writes the month down when it begins, and also the first day.
    pub fn record(&mut self, geography: &Geography, population: &Population, day: Date) {
        if !self.months.is_empty() && !day.is_due(Cadence::Monthly) {
            return;
        }
        self.months.push(day);
        for country in geography.country_ids() {
            let mut ages = [0_u64; AGES];
            for groups in population.groups_in(geography.municipalities_of(country)).as_chunks::<GROUPS>().0 {
                for (age, counts) in groups.as_chunks::<{ GROUPS / AGES }>().0.iter().enumerate() {
                    ages[age] += counts.iter().map(|&count| u64::from(count)).sum::<u64>();
                }
            }
            debug_assert_eq!(Group::at(GROUPS / AGES).age, 1);
            let (births, deaths) = population.changes(country);
            self.people.push(ages.iter().sum());
            self.children.push(ages[0]);
            self.old.push(ages[AGES - 1]);
            self.births.push(births);
            self.deaths.push(deaths);
        }
    }

    pub fn months(&self) -> &[Date] {
        &self.months
    }

    /// The values of a country month by month, or of the whole world.
    pub fn of(&self, series: Series, country: Option<CountryId>) -> Vec<u64> {
        let column = match series {
            Series::People => &self.people,
            Series::Children => &self.children,
            Series::Old => &self.old,
            Series::Births => &self.births,
            Series::Deaths => &self.deaths,
        };
        let width = column.len() / self.months.len().max(1);
        column
            .chunks(width.max(1))
            .map(|month| country.map_or_else(|| month.iter().sum(), |country| month[country.index()]))
            .collect()
    }

    pub fn fits(&self, geography: &Geography, today: Date) -> bool {
        let count = self.months.len() * geography.countries.len();
        !self.months.is_empty()
            && self.months.iter().all(|&month| month <= today)
            && [&self.people, &self.children, &self.old, &self.births, &self.deaths]
                .iter()
                .all(|column| column.len() == count)
    }
}
