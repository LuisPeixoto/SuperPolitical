//! Values that know where they came from (DAD-06).

use sp_core::codec;
use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};

macro_rules! fields {
    ($($(#[$doc:meta])* $name:ident, $label:literal, $unit:literal, $adds:literal;)*) => {
        /// What is known about a place.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Field { $($(#[$doc])* $name),* }

        impl Field {
            pub const ALL: &'static [Self] = &[$(Self::$name),*];
            pub const COUNT: usize = Self::ALL.len();

            pub fn label(self) -> &'static str {
                match self { $(Self::$name => $label),* }
            }

            pub fn unit(self) -> &'static str {
                match self { $(Self::$name => $unit),* }
            }

            /// The parts add up to the whole. An index does not.
            pub fn adds_up(self) -> bool {
                match self { $(Self::$name => $adds),* }
            }

            pub fn index(self) -> usize {
                self as usize
            }
        }
    };
}

fields! {
    Population, "population", "people", true;
    /// In hectares, which are whole numbers even for the smallest places.
    Area, "area", "ha", true;
    /// A year of production, in cents of a dollar.
    Gdp, "GDP", "cents of US$ a year", true;
    /// What families receive in a year.
    Income, "household income", "cents of US$ a year", true;
    Revenue, "revenue of the municipality", "cents of US$ a year", true;
    Spending, "spending of the municipality", "cents of US$ a year", true;
    Debt, "debt of the municipality", "cents of US$", true;
    LabourForce, "people who work or look for work", "people", true;
    Unemployed, "unemployed", "people", true;
    Companies, "companies", "companies", true;
    SchoolPlaces, "school places", "places", true;
    HospitalBeds, "hospital beds", "beds", true;
    Homicides, "homicides", "a year", true;
    /// From 0 to 1000, out of life expectancy and income.
    Development, "development index", "of 1000", false;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Confidence {
    /// Published by whoever is responsible for it, for this very place.
    Official,
    /// Worked out from an official value of the level above.
    Estimated,
    /// Made up inside plausible limits, because there is nothing to start from.
    Generated,
}

impl Confidence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Estimated => "estimated",
            Self::Generated => "generated",
        }
    }
}

/// How a value was obtained. Thousands of places share the same method, so each value only points to it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Method {
    pub source: String,
    /// The year, or years, the value is about.
    pub period: String,
    pub how: String,
    pub confidence: Confidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MethodId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Fact {
    pub value: i64,
    pub method: MethodId,
}

/// One column of values and one of methods for each field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    values: Vec<Vec<i64>>,
    methods: Vec<Vec<MethodId>>,
}

impl Facts {
    pub fn new(places: usize) -> Self {
        Self { values: vec![vec![0; places]; Field::COUNT], methods: vec![vec![MethodId(0); places]; Field::COUNT] }
    }

    pub fn get(&self, place: usize, field: Field) -> Fact {
        Fact { value: self.values[field.index()][place], method: self.methods[field.index()][place] }
    }

    pub fn set(&mut self, place: usize, field: Field, fact: Fact) {
        self.values[field.index()][place] = fact.value;
        self.methods[field.index()][place] = fact.method;
    }

    pub fn column(&self, field: Field) -> &[i64] {
        &self.values[field.index()]
    }

    /// Every column has this many places, and every method exists.
    pub(crate) fn fits(&self, places: usize, methods: usize) -> bool {
        self.values.len() == Field::COUNT
            && self.methods.len() == Field::COUNT
            && self.values.iter().all(|column| column.len() == places)
            && self
                .methods
                .iter()
                .all(|column| column.len() == places && column.iter().all(|id| usize::from(id.0) < methods))
    }
}

impl Encode for Confidence {
    fn encode(&self, out: &mut Writer) {
        (*self as u8).encode(out);
    }
}

impl Decode for Confidence {
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::decode(from)? {
            0 => Ok(Self::Official),
            1 => Ok(Self::Estimated),
            2 => Ok(Self::Generated),
            _ => Err(DecodeError::Invalid("confidence")),
        }
    }
}

impl Encode for MethodId {
    fn encode(&self, out: &mut Writer) {
        self.0.encode(out);
    }
}

impl Decode for MethodId {
    const LEAST: usize = 2;

    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u16::decode(from).map(Self)
    }
}

codec!(Method { source, period, how, confidence });
codec!(Facts { values, methods });
