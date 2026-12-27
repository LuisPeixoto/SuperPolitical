//! Slow forces: what countries learn to make, the climate, disasters, diseases and what is done about them.

pub mod nature;
pub mod outbreaks;
pub mod rules;
pub mod science;
pub mod step;

use sp_core::{CountryId, Date, Event, EventId, codec};
use sp_institutions::Hands;

pub use nature::{Disaster, Lands, Nature};
pub use outbreaks::{Care, Outbreak};
pub use rules::progress_rules;
pub use science::{First, Knowhow};
pub use step::Plan;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub knowhow: Vec<Knowhow>,
    /// What the player decided to put in research, by country. Zero is what the country is used to.
    pub chosen_invest: Vec<i64>,
    pub firsts: Vec<Option<First>>,
    pub nature: Vec<Nature>,
    pub care: Vec<Care>,
    /// Degrees above the time before factories, in thousandths, and what is not a whole thousandth yet.
    pub warming: i64,
    pub heat: i64,
    /// The warming that was told the last time, and the one of each first of January.
    pub told: i64,
    pub past: Vec<(i32, i64)>,
    /// Of the world, in thousands of tonnes in a year.
    pub emissions: i64,
    pub first_emissions: i64,
    /// Cents of dollar for a tonne of carbon.
    pub price: i64,
    pub disasters: Vec<Disaster>,
    pub outbreaks: Vec<Outbreak>,
    told_spread: Vec<CountryId>,
    pub next: u32,
    pub lands: LandsBox,
}

/// The lands come from the geography, so they are not part of a game: two worlds are the same without looking at them.
#[derive(Clone, Debug, Default)]
pub struct LandsBox(std::sync::Arc<Lands>);

impl PartialEq for LandsBox {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for LandsBox {}

impl std::ops::Deref for LandsBox {
    type Target = Lands;

    fn deref(&self) -> &Lands {
        &self.0
    }
}

impl sp_core::codec::Encode for LandsBox {
    fn encode(&self, _: &mut sp_core::codec::Writer) {}
}

impl sp_core::codec::Decode for LandsBox {
    const LEAST: usize = 0;

    fn decode(_: &mut sp_core::codec::Reader<'_>) -> Result<Self, sp_core::codec::DecodeError> {
        Ok(Self::default())
    }
}

codec!(Progress {
    knowhow,
    chosen_invest,
    firsts,
    nature,
    care,
    warming,
    heat,
    told,
    past,
    emissions,
    first_emissions,
    price,
    disasters,
    outbreaks,
    told_spread,
    next,
    lands
});

impl Progress {
    /// The first day of every country.
    pub fn new(hands: &mut Hands<'_, '_>) -> Self {
        let lands = Lands::new(hands.scene.geography);
        let mut all = Self {
            warming: nature::WARMING,
            told: nature::WARMING,
            past: vec![(hands.scene.day.year(), nature::WARMING)],
            price: 1_400,
            firsts: vec![None; rules::TECHNOLOGIES],
            ..Self::default()
        };
        for country in hands.scene.geography.country_ids() {
            all.knowhow.push(Knowhow::new(hands, country));
            all.nature.push(Nature::new(hands, &lands, country));
            all.care.push(Care::new(hands, country));
            all.chosen_invest.push(0);
        }
        all.lands = LandsBox(std::sync::Arc::new(lands));
        all.count_air(hands);
        all
    }

    /// How warm the world is when it begins on another day.
    pub fn begin_at(&mut self, warming: i64) {
        (self.warming, self.told) = (warming, warming);
        self.past.iter_mut().for_each(|(_, value)| *value = warming);
    }

    /// Looks at the geography again after a game is opened.
    pub fn link(&mut self, geography: &sp_geo::Geography) {
        self.lands = LandsBox(std::sync::Arc::new(Lands::new(geography)));
    }

    pub fn day(&mut self, hands: &mut Hands<'_, '_>, news: &[(EventId, Event)]) {
        self.hear_illness(hands, news);
        let (_, _, day) = hands.scene.day.parts();
        if day % 7 == 1 {
            self.outbreaks_week(hands);
        }
        match day {
            18 => self.science_month(hands),
            19 => self.nature_month(hands),
            20 => self.care_month(hands),
            // Not all the disasters of the world on the same day.
            21 => self.disasters_month(hands),
            _ => {}
        }
    }

    pub fn fits(&self, countries: usize, regions: usize, next: EventId) -> bool {
        self.knowhow.len() == countries
            && self.nature.len() == countries
            && self.care.len() == countries
            && self.chosen_invest.len() == countries
            && self.firsts.len() == rules::TECHNOLOGIES
            && self.firsts.iter().flatten().all(|one| one.country.index() < countries && one.event < next)
            && self.knowhow.iter().all(|one| one.fits(countries))
            && self.nature.iter().all(Nature::fits)
            && (0..20_000).contains(&self.warming)
            && self.first_emissions > 0
            && self.disasters.iter().all(|one| {
                usize::from(one.kind) < rules::DANGERS && (one.region as usize) < regions && one.event < next
            })
            && self.outbreaks.iter().all(|one| one.fits(countries, next))
    }

    /// Disasters of a country since a day.
    pub fn since(&self, geography: &sp_geo::Geography, country: CountryId, day: Date) -> Vec<&Disaster> {
        self.disasters
            .iter()
            .filter(|one| one.day >= day && geography.regions[one.region as usize].country == country)
            .collect()
    }
}
