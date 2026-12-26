//! What is written down on the first day of each month, for charts and comparisons.

use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};
use sp_core::{CountryId, Date};

macro_rules! series {
    ($($(#[$doc:meta])* $name:ident = $adds:literal),* $(,)?) => {
        /// One number of each country, month by month. The order is saved, so new ones go to the end.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Series { $($(#[$doc])* $name),* }

        impl Series {
            pub const ALL: &'static [Self] = &[$(Self::$name),*];
            pub const COUNT: usize = Self::ALL.len();

            /// The countries together have the sum of what each one has. A rate or an index does not add up.
            pub fn adds_up(self) -> bool {
                match self { $(Self::$name => $adds),* }
            }
        }
    };
}

series! {
    People = true,
    /// Under 15 years old.
    Children = true,
    /// 65 or more.
    Old = true,
    /// Since the first day, like the next one.
    Births = true,
    Deaths = true,
    /// Of the month, at the prices of the first day, in cents of a dollar. The same for the other amounts of money.
    Product = true,
    Consumption = true,
    Investment = true,
    Public = true,
    Exports = true,
    Imports = true,
    /// What the nation collects and what it pays, with interest.
    Revenue = true,
    Spending = true,
    Interest = true,
    Debt = true,
    Wages = true,
    /// Of all the families.
    Income = true,
    ForeignInvestment = true,
    Reserves = true,
    Credit = true,
    /// People at work and people who want to work.
    Employed = true,
    Force = true,
    /// Prices against the first day, in millionths. The same for the next ones.
    Level = false,
    Dollar = false,
    Policy = false,
    Inflation = false,
    Confidence = false,
    Productivity = false,
    Rating = false,
    Pension = false,
    /// What a person who works for the least receives in a year.
    LeastWage = false,
    Approval = false,
    Trust = false,
    /// Homicides a year for ten million people.
    Violence = false,
    Poverty = false,
    Inequality = false,
    /// In thousandths of a year.
    LifeExpectancy = false,
    /// For a million births.
    InfantMortality = false,
    Literacy = false,
    Schooling = false,
    Hunger = false,
    Sanitation = false,
    HealthAccess = false,
    /// From 0 to 1000, like the next one.
    Development = false,
    Mobility = false,
    /// Since the first day.
    Arrived = true,
    Left = true,
    /// Prices of each part of what families buy.
    FoodPrices = false,
    HousingPrices = false,
    TransportPrices = false,
    HealthPrices = false,
    SchoolPrices = false,
    OtherPrices = false,
    /// Money for defence in a year, how ready the forces are and how strong they are against the strongest, in thousandths.
    Defence = true,
    Readiness = false,
    Power = false,
    /// Trust of all the other countries and the worst of the disputes, in thousandths.
    WorldTrust = false,
    Tension = false,
    /// Power that does not burn anything, grams of carbon for each kilowatt hour and what is left over what is needed.
    Clean = false,
    Carbon = false,
    Margin = false,
    Companies = true,
    Profits = true,
    /// Quality of the roads, the water, the energy and the internet, in thousandths.
    Roads = false,
    Water = false,
    Grid = false,
    Internet = false,
}

/// A line of a country: one value for each `Series`.
pub type Line = [i64; Series::COUNT];

/// For each series, one value for each country in each month.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statistics {
    months: Vec<Date>,
    countries: usize,
    columns: Vec<Vec<i64>>,
}

impl Statistics {
    pub fn new(countries: usize) -> Self {
        Self { months: Vec::new(), countries, columns: vec![Vec::new(); Series::COUNT] }
    }

    /// Writes a month down, with a line for each country.
    pub fn record(&mut self, day: Date, lines: &[Line]) {
        debug_assert_eq!(lines.len(), self.countries);
        self.months.push(day);
        for (at, column) in self.columns.iter_mut().enumerate() {
            column.extend(lines.iter().map(|line| line[at]));
        }
    }

    pub fn months(&self) -> &[Date] {
        &self.months
    }

    /// The values of a country month by month, or of the whole world. Rates and indexes of the world do not exist.
    pub fn of(&self, series: Series, country: Option<CountryId>) -> Vec<i64> {
        self.columns[series as usize]
            .chunks(self.countries.max(1))
            .map(|month| country.map_or_else(|| month.iter().sum(), |country| month[country.index()]))
            .collect()
    }

    /// The value of a country some months ago, or the oldest one there is.
    pub fn ago(&self, series: Series, country: CountryId, months: usize) -> i64 {
        let at = self.months.len().saturating_sub(1 + months);
        self.columns[series as usize].get(at * self.countries + country.index()).copied().unwrap_or(0)
    }

    pub fn fits(&self, countries: usize, today: Date) -> bool {
        !self.months.is_empty() && self.countries == countries && self.months.iter().all(|&month| month <= today)
    }
}

/// Each value is written as its difference from the month before, in as many bytes as it needs. Thirty years would be thirty million bytes.
impl Encode for Statistics {
    fn encode(&self, out: &mut Writer) {
        self.months.encode(out);
        (self.countries as u32).encode(out);
        for column in &self.columns {
            for (at, &value) in column.iter().enumerate() {
                let before = at.checked_sub(self.countries).map_or(0, |before| column[before]);
                let change = value.wrapping_sub(before);
                let mut left = (change.wrapping_shl(1) ^ (change >> 63)).cast_unsigned();
                while left >= 0x80 {
                    (left as u8 | 0x80).encode(out);
                    left >>= 7;
                }
                (left as u8).encode(out);
            }
        }
    }
}

impl Decode for Statistics {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let months = Vec::<Date>::decode(from)?;
        let countries = u32::decode(from)? as usize;
        let count = months.len().checked_mul(countries).ok_or(DecodeError::Invalid("length"))?;
        // Every value takes at least one byte.
        if count.checked_mul(Series::COUNT).is_none_or(|bytes| bytes > from.left()) {
            return Err(DecodeError::Short);
        }
        let mut columns = Vec::with_capacity(Series::COUNT);
        for _ in 0..Series::COUNT {
            let mut column: Vec<i64> = Vec::with_capacity(count);
            for at in 0..count {
                let (mut value, mut shift) = (0_u64, 0);
                loop {
                    let byte = u8::decode(from)?;
                    value |= u64::from(byte & 0x7f).checked_shl(shift).ok_or(DecodeError::Invalid("number"))?;
                    shift += 7;
                    if byte < 0x80 {
                        break;
                    }
                }
                let change = (value >> 1).cast_signed() ^ -((value & 1).cast_signed());
                let before = at.checked_sub(countries).map_or(0, |before| column[before]);
                column.push(before.wrapping_add(change));
            }
            columns.push(column);
        }
        Ok(Self { months, countries, columns })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sp_core::codec::{decode, encode};

    #[test]
    fn what_was_written_down_comes_back_in_little_space() {
        let mut statistics = Statistics::new(3);
        for month in 0..24 {
            let lines: Vec<Line> = (0..3)
                .map(|country| {
                    std::array::from_fn(|at| {
                        (i64::from(month) * 7 - 40) * (at as i64 + 1) * (country * country * 99_999 - 3)
                    })
                })
                .collect();
            statistics.record(Date::from_days(month * 30), &lines);
        }
        let bytes = encode(&statistics);
        assert!(bytes.len() < 24 * 3 * Series::COUNT * 6, "{} bytes", bytes.len());
        assert_eq!(decode::<Statistics>(&bytes), Ok(statistics.clone()));
        assert_eq!(statistics.of(Series::People, Some(CountryId(0)))[..2], [120, 99]);
        assert_eq!(statistics.ago(Series::People, CountryId(0), 23), 120);
        assert!(decode::<Statistics>(&bytes[..bytes.len() / 2]).is_err());
    }
}
