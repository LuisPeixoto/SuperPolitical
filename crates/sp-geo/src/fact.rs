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

macro_rules! measures {
    ($($name:ident, $label:literal, $unit:literal, $code:literal, $places:literal;)*) => {
        /// What is known about a whole country, to start its economy and its services from. Percentages have four digits after the point, so a
        /// million is the whole.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Measure { $($name),* }

        impl Measure {
            pub const ALL: &'static [Self] = &[$(Self::$name),*];
            pub const COUNT: usize = Self::ALL.len();

            pub fn label(self) -> &'static str {
                match self { $(Self::$name => $label),* }
            }

            pub fn unit(self) -> &'static str {
                match self { $(Self::$name => $unit),* }
            }

            /// The name of the indicator in the World Bank.
            pub fn code(self) -> &'static str {
                match self { $(Self::$name => $code),* }
            }

            /// Digits kept after the point.
            pub fn places(self) -> i32 {
                match self { $(Self::$name => $places),* }
            }

            pub fn index(self) -> usize {
                self as usize
            }
        }
    };
}

measures! {
    Inflation, "inflation", "% a year", "FP.CPI.TOTL.ZG", 4;
    ExchangeRate, "exchange rate", "local currency for a dollar", "PA.NUS.FCRF", 6;
    LendingRate, "interest on loans", "% a year", "FR.INR.LEND", 4;
    DepositRate, "interest on deposits", "% a year", "FR.INR.DPST", 4;
    Exports, "exports", "% of GDP", "NE.EXP.GNFS.ZS", 4;
    Imports, "imports", "% of GDP", "NE.IMP.GNFS.ZS", 4;
    Consumption, "household consumption", "% of GDP", "NE.CON.PRVT.ZS", 4;
    PublicConsumption, "government consumption", "% of GDP", "NE.CON.GOVT.ZS", 4;
    Investment, "investment", "% of GDP", "NE.GDI.TOTL.ZS", 4;
    ForeignInvestment, "foreign direct investment", "% of GDP", "BX.KLT.DINV.WD.GD.ZS", 4;
    Reserves, "reserves of the central bank", "cents of US$", "FI.RES.TOTL.CD", 2;
    Credit, "credit to families and companies", "% of GDP", "FS.AST.PRVT.GD.ZS", 4;
    Agriculture, "agriculture", "% of GDP", "NV.AGR.TOTL.ZS", 4;
    Industry, "industry, mining, energy and construction", "% of GDP", "NV.IND.TOTL.ZS", 4;
    Manufacturing, "manufacturing", "% of GDP", "NV.IND.MANF.ZS", 4;
    Services, "services", "% of GDP", "NV.SRV.TOTL.ZS", 4;
    Growth, "growth of the GDP", "% a year", "NY.GDP.MKTP.KD.ZG", 4;
    FoodExports, "food", "% of the goods exported", "TX.VAL.FOOD.ZS.UN", 4;
    FuelExports, "fuel", "% of the goods exported", "TX.VAL.FUEL.ZS.UN", 4;
    OreExports, "ores and metals", "% of the goods exported", "TX.VAL.MMTL.ZS.UN", 4;
    ManufacturedExports, "manufactured goods", "% of the goods exported", "TX.VAL.MANF.ZS.UN", 4;
    FoodImports, "food", "% of the goods imported", "TM.VAL.FOOD.ZS.UN", 4;
    FuelImports, "fuel", "% of the goods imported", "TM.VAL.FUEL.ZS.UN", 4;
    OreImports, "ores and metals", "% of the goods imported", "TM.VAL.MMTL.ZS.UN", 4;
    ManufacturedImports, "manufactured goods", "% of the goods imported", "TM.VAL.MANF.ZS.UN", 4;
    Tariff, "average tariff", "% of the price", "TM.TAX.MRCH.WM.AR.ZS", 4;
    IncomeTax, "taxes on income and profit", "% of the revenue", "GC.TAX.YPKG.RV.ZS", 4;
    ConsumptionTax, "taxes on goods and services", "% of the revenue", "GC.TAX.GSRV.RV.ZS", 4;
    TradeTax, "taxes on trade", "% of the revenue", "GC.TAX.INTT.RV.ZS", 4;
    SocialContributions, "social contributions", "% of the revenue", "GC.REV.SOCL.ZS", 4;
    InterestPaid, "interest on the public debt", "% of the revenue", "GC.XPN.INTP.RV.ZS", 4;
    Revenue, "public revenue", "% of GDP", "GC.REV.XGRT.GD.ZS", 4;
    Spending, "public spending", "% of GDP", "GC.XPN.TOTL.GD.ZS", 4;
    Debt, "public debt", "% of GDP", "GC.DOD.TOTL.GD.ZS", 4;
    Defence, "spending on defence", "% of GDP", "MS.MIL.XPND.GD.ZS", 4;
    HealthSpending, "public spending on health", "% of GDP", "SH.XPD.GHED.GD.ZS", 4;
    EducationSpending, "public spending on education", "% of GDP", "SE.XPD.TOTL.GD.ZS", 4;
    Research, "spending on research", "% of GDP", "GB.XPD.RSDV.GD.ZS", 4;
    Inequality, "Gini index", "of 100", "SI.POV.GINI", 4;
    Poverty, "people below the poverty line of lower middle income countries", "% of the people", "SI.POV.LMIC", 4;
    Literacy, "adults who read and write", "% of the adults", "SE.ADT.LITR.ZS", 4;
    SecondarySchool, "enrolled in secondary school", "% of the age", "SE.SEC.ENRR", 4;
    PupilsPerTeacher, "pupils for each teacher", "pupils", "SE.PRM.ENRL.TC.ZS", 4;
    Sanitation, "basic sanitation", "% of the people", "SH.STA.BASS.ZS", 4;
    Water, "basic drinking water", "% of the people", "SH.H2O.BASW.ZS", 4;
    Electricity, "electricity", "% of the people", "EG.ELC.ACCS.ZS", 4;
    Internet, "people who use the internet", "% of the people", "IT.NET.USER.ZS", 4;
    Doctors, "doctors", "for 1,000 people", "SH.MED.PHYS.ZS", 4;
    Vaccination, "children vaccinated against measles", "% of the children", "SH.IMM.MEAS", 4;
    InfantMortality, "deaths of babies", "for 1,000 births", "SP.DYN.IMRT.IN", 4;
    LifeExpectancy, "life expectancy", "years", "SP.DYN.LE00.IN", 4;
    Hunger, "undernourished people", "% of the people", "SN.ITK.DEFC.ZS", 4;
    Urban, "people in cities", "% of the people", "SP.URB.TOTL.IN.ZS", 4;
    NetMigration, "people who arrived less people who left", "people a year", "SM.POP.NETM", 0;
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

codec!(Fact { value, method });
codec!(Method { source, period, how, confidence });
codec!(Facts { values, methods });
