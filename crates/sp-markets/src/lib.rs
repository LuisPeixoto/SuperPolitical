//! Fast money and slow work: what is bought and sold every day, the company of the player, and the life of a diplomat.

pub mod firm;
pub mod portfolio;
pub mod posting;
pub mod prices;
pub mod rules;
pub mod step;

use sp_core::{CountryId, EventId, Place, codec};
use sp_institutions::{Hands, Institutions};
use sp_lives::work::{Job, Post, employer};

pub use firm::Firm;
pub use portfolio::Position;
pub use posting::Posting;
pub use prices::{Listing, Market, Price};
pub use rules::market_rules;
pub use step::Venture;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Markets {
    pub markets: Vec<Market>,
    pub listings: Vec<Listing>,
    pub goods: Vec<Price>,
    pub coins: Vec<Price>,
    pub positions: Vec<Position>,
    /// What everything was worth each month, the newest first.
    pub past: Vec<i64>,
    /// Somebody else decides what is bought.
    pub blind: bool,
    pub firm: Option<Firm>,
    pub posting: Option<Posting>,
    pub next: u32,
}

codec!(Markets { markets, listings, goods, coins, positions, past, blind, firm, posting, next });

/// How somebody begins when it is not in politics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Business,
    Diplomat,
}

impl Markets {
    pub fn new(hands: &mut Hands<'_, '_>) -> Self {
        let rules = market_rules();
        let mut all = Self {
            goods: rules.goods.iter().map(|one| Price::new(one.price)).collect(),
            coins: rules.coins.iter().map(|one| Price::new(one.price)).collect(),
            ..Self::default()
        };
        for _ in hands.scene.geography.country_ids() {
            all.markets.push(Market {
                index: Price::new(prices::POINTS),
                property: Price::new(10_000),
                linked: Price::new(10_000),
                fixed: Price::new(10_000),
                crashed: None,
            });
        }
        for country in hands.scene.lived() {
            all.list_companies(hands, country);
        }
        all
    }

    /// Somebody begins with a company, or with a post in another country.
    pub fn begin(&mut self, hands: &mut Hands<'_, '_>, how: Start, name: String, cause: EventId) {
        let Some(career) = hands.elections.career.as_ref() else { return };
        let home = career.home;
        let country = hands.scene.geography.country_of(home);
        let wage = hands.scene.economy.nations[country.index()].average_wage();
        match how {
            Start::Business => {
                let sector = 5;
                let event = self.found(hands, (name, sector, home), 8, cause);
                self.work_for_it(hands, event);
                if let Some(career) = &mut hands.elections.career {
                    career.savings += wage * 6;
                }
            }
            Start::Diplomat => {
                // The closest large country where there is something to do.
                let host = hands.scene.lived().into_iter().filter(|&other| other != country).max_by_key(|&other| {
                    let near = i64::from(hands.affairs.ties.near[sp_geopolitics::ties::pair(country, other)]);
                    (hands.scene.economy.nations[other.index()].people.isqrt() * (1 + near), std::cmp::Reverse(other))
                });
                let day = hands.scene.day;
                if let (Some(host), Some(work)) = (host, &mut hands.lives.work) {
                    work.profession = step::DIPLOMACY;
                    let post = Post {
                        profession: step::DIPLOMACY,
                        level: 1,
                        employer: employer::STATE,
                        which: 0,
                        place: Place::Country(host),
                        pay: wage * 24 / 10,
                    };
                    work.job = Some(Job { post, since: day, record: 56, raised: day, asked: None, event: cause });
                    self.posting = Some(Posting { host, since: day, mission: None, done: [0; 2], event: cause });
                }
            }
        }
    }

    pub fn day(&mut self, _: &mut Institutions, hands: &mut Hands<'_, '_>) {
        self.move_prices(hands);
        self.seat_day(hands);
    }

    /// What a player owns and does. For who was not in their place while the world lived the day, it is the only part.
    pub fn seat_day(&mut self, hands: &mut Hands<'_, '_>) {
        self.end_missions(hands);
        let (_, _, day) = hands.scene.day.parts();
        let Some(home) = hands.home() else {
            (self.firm, self.posting) = (None, None);
            self.positions.clear();
            return;
        };
        if day == 22 {
            // Who opened a company from the list of jobs has one like the others.
            let own =
                hands.lives.work.as_ref().and_then(|work| work.job).filter(|job| job.post.employer == employer::OWN);
            if let (None, Some(job), Some(person)) = (&self.firm, own, hands.home_person()) {
                let name = hands.scene.people.name(hands.scene.geography, person);
                let family = name.rsplit(' ').next().unwrap_or(&name).to_owned();
                let home = hands.elections.career.as_ref().map(|career| career.home);
                if let Some(home) = home {
                    self.found(hands, (family, 5, home), 1, job.event);
                }
            }
            let had = self.firm.is_some();
            self.firm_month(hands);
            if let Some(firm) = &self.firm {
                let (sold, spent) = firm.year();
                let pay = ((sold - spent).max(0) * 4 / 10 * firm.own() / 1000).max(1);
                if let Some(job) = hands.lives.work.as_mut().and_then(|work| work.job.as_mut())
                    && job.post.employer == employer::OWN
                {
                    job.post.pay = pay;
                }
            } else if had {
                self.stop_working(hands);
            }
            self.collect(hands, home);
        }
        // Who left the career has no post any more.
        let serves = hands
            .lives
            .work
            .as_ref()
            .and_then(|work| work.job)
            .is_some_and(|job| job.post.profession == step::DIPLOMACY);
        if !serves {
            self.posting = None;
        }
    }

    pub fn fits(&self, countries: usize, companies: usize, people: usize, towns: usize, next: EventId) -> bool {
        self.prices_fit(countries, companies)
            && self.positions.iter().all(|one| {
                one.kind < portfolio::asset::COUNT && one.units >= 0 && one.paid.abs() < 1 << 56 && one.units < 1 << 60
            })
            && self.past.len() <= 61
            && self.firm.as_ref().is_none_or(|firm| firm.fits(people, towns, next))
            && self.posting.as_ref().is_none_or(|one| one.host.index() < countries && one.event < next)
    }

    /// The companies of a country that are sold.
    pub fn of(&self, country: CountryId) -> impl Iterator<Item = &Listing> {
        self.listings.iter().filter(move |one| one.country == country)
    }
}
