//! Life outside politics (EXT-01): visitors, sport, culture, faith, homes, shops and phones. Each part is here only because it changes something
//! else: money that comes from abroad, work, what a country can make, or what people think of who governs.

pub mod cup;
pub mod month;
pub mod rules;
pub mod step;

use sp_core::{CountryId, Date, EventId, codec};
use sp_institutions::Hands;

pub use rules::culture_rules;
pub use step::Custom;

use rules::{FAITHS, SECTORS};

/// How many months of rents and wages are kept.
pub(crate) const PAST: usize = 61;

/// What a country lives outside politics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Life {
    /// People who come to see the country in a year, and how many there were on the last first of January.
    pub visitors: i64,
    pub visitors_before: i64,
    pub(crate) first_visitors: i64,
    /// What visitors and licences of patents already give more than on the first day, over the production, in millionths.
    pub(crate) given: i64,
    /// Money spent telling the world to come, from 0 to 100.
    pub campaign: i64,
    /// No visa for who comes from most countries.
    pub open: bool,
    /// How proud people are of their country, from 0 to 1000.
    pub pride: i64,
    pub pride_before: i64,
    pub(crate) first_pride: i64,
    /// What is still remembered of the last cup.
    pub(crate) glory: i64,
    /// Strength of the national team, from 0 to 100.
    pub team: i64,
    pub titles: u8,
    /// What the state gives to each sector of culture, from 0 to 100.
    pub culture: [i64; SECTORS],
    /// People of each faith, in thousandths.
    pub faiths: [i64; FAITHS],
    /// What the leaders of each faith think of who governs, from 0 to 1000.
    pub trust: [i64; FAITHS],
    /// The last time that who governs received them.
    pub met: [Option<Date>; FAITHS],
    /// Rents and wages of the last months against the first day, in thousandths, the newest first.
    pub rents: Vec<(i64, i64)>,
    /// The last time that people read that rents ran away.
    pub(crate) squeezed: Option<Date>,
    pub(crate) first_wage: i64,
    /// People with a fast signal of telephone, in thousandths.
    pub signal: i64,
    /// Sales made without a shop, in thousandths.
    pub online: i64,
    /// Minutes that somebody who lives in a city loses in the traffic each day.
    pub traffic: i64,
    pub(crate) first_traffic: i64,
    /// Work in culture and tourism that did not exist on the first day, already counted in the country.
    pub(crate) hired: i64,
    pub(crate) first_worth: i64,
    /// What made people come on the first day.
    pub(crate) usual: i64,
}

codec!(Life {
    visitors,
    visitors_before,
    first_visitors,
    given,
    campaign,
    open,
    pride,
    pride_before,
    first_pride,
    glory,
    team,
    titles,
    culture,
    faiths,
    trust,
    met,
    rents,
    squeezed,
    first_wage,
    signal,
    online,
    traffic,
    first_traffic,
    hired,
    first_worth,
    usual
});

/// The last world cup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cup {
    pub event: EventId,
    pub day: Date,
    /// The first four, the winner first.
    pub best: Vec<CountryId>,
    /// Whether the player already received the team.
    pub received: bool,
}

codec!(Cup { event, day, best, received });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Culture {
    pub lives: Vec<Life>,
    pub cup: Option<Cup>,
    /// What the world made in the first year that was counted, in cents of a dollar.
    pub(crate) first_world: i64,
}

codec!(Culture { lives, cup, first_world });

impl Culture {
    pub fn new(hands: &mut Hands<'_, '_>) -> Self {
        let lives = hands.scene.geography.country_ids().map(|country| Life::new(hands, country)).collect();
        Self { lives, cup: None, first_world: 0 }
    }

    /// `patents` are the ones of each country in the last year.
    pub fn day(&mut self, hands: &mut Hands<'_, '_>, patents: &[i64]) {
        self.play_cup(hands);
        if hands.scene.day.parts().2 == 23 {
            self.month(hands, patents);
        }
    }

    pub fn fits(&self, countries: usize, next: EventId) -> bool {
        self.lives.len() == countries
            && self.lives.iter().all(Life::fits)
            && self.cup.as_ref().is_none_or(|cup| {
                cup.event < next && cup.best.len() <= 4 && cup.best.iter().all(|country| country.index() < countries)
            })
    }
}
