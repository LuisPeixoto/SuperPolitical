//! How each town was on the first day of the data. It comes from the geography and is not saved.

use sp_core::number::log2;
use sp_core::{CountryId, ONE, scale};
use sp_geo::{Country, Field, Geography, Measure};

use crate::services::{Offer, Service};

pub struct Ground {
    pub offers: Vec<Offer>,
    /// Homicides a year for ten million people.
    pub violence: Vec<u16>,
    pub development: Vec<u16>,
    /// People who leave and who come in a year when nothing changes, in millionths of the ones who live there.
    pub leaving: Vec<i64>,
    pub coming: Vec<i64>,
    /// Production of a person in a year, in cents.
    pub each: Vec<i64>,
}

/// Out of a million people, how many cross a border in a year when there is no special reason.
const WANDER: i64 = 900;

fn offer_of(country: &Country) -> [i64; Service::COUNT] {
    let of = |measure| country.measure(measure);
    let share = |measure| (of(measure) / 1000).clamp(20, 995);
    let doctors = (of(Measure::Doctors) / 40).clamp(20, 980);
    // Twelve deaths for a thousand births are 60 points less, and a hundred are half of everything.
    let babies = 1000 - (of(Measure::InfantMortality) / 2_000).clamp(5, 900);
    let health = (doctors * 3 + share(Measure::Vaccination) * 3 + babies * 4) / 10;
    let education = (share(Measure::Literacy) * 5 + share(Measure::SecondarySchool) * 5) / 10;
    let water = (share(Measure::Sanitation) + share(Measure::Water)) / 2;
    let energy = share(Measure::Electricity);
    let internet = share(Measure::Internet);
    // Nothing published says how good streets and houses are. Places with sewers, light and little poverty have better ones.
    let poor = (of(Measure::Poverty) / 1000).clamp(0, 950);
    let transport = (water * 3 + energy * 2 + (1000 - poor) * 3) / 10 + 60;
    let housing = (water * 4 + (1000 - poor) * 4) / 10 + 80;
    [health, education, transport, water, energy, internet, 0, housing].map(|value| value.clamp(20, 980))
}

impl Ground {
    pub fn new(geography: &Geography) -> Self {
        let towns = geography.municipalities.names.len();
        let mut ground = Self {
            offers: vec![[0; Service::COUNT]; towns],
            violence: vec![0; towns],
            development: geography.facts.column(Field::Development).iter().map(|&d| d.clamp(0, 1000) as u16).collect(),
            leaving: Vec::new(),
            coming: Vec::new(),
            each: Vec::new(),
        };
        let people = geography.facts.column(Field::Population);
        for id in geography.country_ids() {
            ground.fill(geography, id, people);
        }
        ground
    }

    fn fill(&mut self, geography: &Geography, id: CountryId, people: &[i64]) {
        let country = geography.country(id);
        let towns = geography.municipalities_of(id);
        let total: i64 = people[towns.clone()].iter().sum();
        self.each.push(geography.total(towns.clone(), Field::Gdp) / total.max(1));
        let net = country.measure(Measure::NetMigration).clamp(-total / 25, total / 25);
        let rate = scale(net.abs(), ONE, total.max(1));
        self.leaving.push(WANDER + if net < 0 { rate } else { 0 });
        self.coming.push(WANDER + if net > 0 { rate } else { 0 });
        let average = geography.total(towns.clone(), Field::Development);
        let killed =
            scale(geography.total(towns.clone(), Field::Homicides), 10_000_000, total.max(1)).clamp(20, 12_000);
        let base = offer_of(country);
        for town in towns {
            if people[town] <= 0 {
                continue;
            }
            let ahead = i64::from(self.development[town]) - average;
            // Large towns have more violence for each person, and safety is the other side of it.
            let size = (log2(people[town] as u64) >> 16) as i64;
            let violence = (killed * (size + 4) / 20).clamp(5, 20_000);
            self.violence[town] = violence as u16;
            let safety = 960 - ((violence as u64).isqrt() as i64 * 8).min(850);
            self.offers[town] = std::array::from_fn(|at| {
                if at == Service::Safety.index() {
                    return safety as u16;
                }
                // Who is behind the average of the country misses more of everything.
                let missing = (1000 - base[at]) * (1000 - ahead * 3).clamp(300, 2_200) / 1000;
                (1000 - missing).clamp(15, 995) as u16
            });
        }
    }
}
