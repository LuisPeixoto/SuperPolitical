//! Several people in the same world (MOD-07). The world has one place for who plays: their life, their office, their money. Here it is lent to one
//! person at a time, and what belongs to the others waits in a seat of its own.
//!
//! A day of the world is lived once, with the first person in the place. Then each of the others has the part of the day that is only theirs. The
//! countries they govern are never decided by anybody else while they are here; when somebody goes away for long, their country goes on alone.

use serde::{Deserialize, Serialize};
use sp_core::codec;
use sp_core::{CountryId, Date, EventId, PersonId, Place};
use sp_elections::{Career, Run};
use sp_geopolitics::state::Desk;
use sp_government::Refusal;
use sp_government::act::{Decision, Me};
use sp_government::law::Bill;
use sp_institutions::spies::Agents;
use sp_institutions::{Fraud, Gift, network::Account};
use sp_lives::Past;
use sp_lives::dossier::Dossier;
use sp_lives::work::Working;
use sp_markets::firm::Firm;
use sp_markets::portfolio::Position;
use sp_markets::posting::Posting;
use sp_people::NewPlayer;

use crate::World;
use crate::counsel::Advice;

/// More people than this do not fit in one world.
pub const MOST_SEATS: usize = 60;

/// Everything of a player that is not in the place now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seat {
    /// How the others call them.
    pub name: String,
    /// Gone for long: the world decides for what they govern, as it does for everybody.
    pub away: bool,
    person: Option<PersonId>,
    pub(crate) me: Option<Me>,
    bills: Vec<Bill>,
    decisions: Vec<Decision>,
    career: Option<Career>,
    runs: Vec<Run>,
    desk: Option<Desk>,
    work: Option<Working>,
    dossiers: Vec<Dossier>,
    past: Vec<Past>,
    waiting: bool,
    since: Option<Date>,
    leak: Option<(Date, EventId)>,
    account: Option<Account>,
    gifts: Vec<Gift>,
    agenda: bool,
    agents: Option<Agents>,
    fraud: Option<Fraud>,
    hidden: u32,
    positions: Vec<Position>,
    wealth: Vec<i64>,
    blind: bool,
    firm: Option<Firm>,
    posting: Option<Posting>,
    counsel: Vec<Advice>,
}

codec!(Seat {
    name,
    away,
    person,
    me,
    bills,
    decisions,
    career,
    runs,
    desk,
    work,
    dossiers,
    past,
    waiting,
    since,
    leak,
    account,
    gifts,
    agenda,
    agents,
    fraud,
    hidden,
    positions,
    wealth,
    blind,
    firm,
    posting,
    counsel
});

/// Everybody who plays in a world. Empty is a world of one person, or of nobody.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seats {
    pub all: Vec<Seat>,
    /// Who is in the place now. Their seat is empty meanwhile.
    pub now: u32,
}

codec!(Seats { all, now });

/// A treaty that two people who govern agreed on between them. Whoever asks for it here answers for both having said yes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "agree", rename_all = "camelCase", deny_unknown_fields)]
pub enum Pact {
    Sign {
        treaty: u8,
        with: u32,
    },
    /// Somebody went away for long, or came back. It is written down because it changes who decides for a country.
    Away {
        seat: usize,
        away: bool,
    },
}

/// What the others can see of somebody who plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub name: String,
    pub away: bool,
    pub person: Option<PersonId>,
    /// The office they have, and where.
    pub office: Option<(String, Place)>,
    pub country: Option<CountryId>,
}

impl World {
    /// Makes this world one that several people share. Whoever is playing now has the first seat.
    pub fn share(&mut self, name: &str) {
        if self.state().seats.all.is_empty() {
            self.seats_mut().all.push(Seat { name: name.to_owned(), ..Seat::default() });
        }
    }

    pub fn is_shared(&self) -> bool {
        !self.state().seats.all.is_empty()
    }

    /// Gives the place to somebody else. Nothing of the world changes, only who looks at it.
    pub fn sit(&mut self, seat: usize) {
        let now = self.state().seats.now as usize;
        if seat == now || seat >= self.state().seats.all.len() {
            return;
        }
        self.swap_place(now);
        self.swap_place(seat);
        self.seats_mut().now = seat as u32;
        self.keep_guests();
    }

    /// What is in the place goes to a seat, and what is in the seat goes to the place. One of the two is always empty.
    fn swap_place(&mut self, seat: usize) {
        use std::mem::swap;
        let mut one = std::mem::take(&mut self.seats_mut().all[seat]);
        let state = self.state_mut();
        let person = state.people.player().map(|player| player.person);
        state.people.sit(one.person);
        one.person = person;
        swap(&mut one.me, &mut state.governments.me);
        swap(&mut one.bills, &mut state.governments.local_bills);
        swap(&mut one.decisions, &mut state.governments.decisions);
        swap(&mut one.career, &mut state.elections.career);
        let runs = state.elections.take_runs();
        state.elections.put_runs(std::mem::replace(&mut one.runs, runs));
        swap(&mut one.desk, &mut state.affairs.desk);
        let lives = &mut state.lives;
        swap(&mut one.work, &mut lives.work);
        swap(&mut one.dossiers, &mut lives.dossiers);
        swap(&mut one.past, &mut lives.past);
        swap(&mut one.waiting, &mut lives.waiting);
        swap(&mut one.since, &mut lives.since);
        swap(&mut one.leak, &mut lives.leak);
        let institutions = &mut state.institutions;
        swap(&mut one.account, &mut institutions.account);
        swap(&mut one.gifts, &mut institutions.gifts);
        swap(&mut one.agenda, &mut institutions.agenda);
        swap(&mut one.agents, &mut institutions.agents);
        swap(&mut one.fraud, &mut institutions.fraud);
        swap(&mut one.hidden, &mut institutions.hidden);
        let markets = &mut state.markets;
        swap(&mut one.positions, &mut markets.positions);
        swap(&mut one.wealth, &mut markets.past);
        swap(&mut one.blind, &mut markets.blind);
        swap(&mut one.firm, &mut markets.firm);
        swap(&mut one.posting, &mut markets.posting);
        swap(&mut one.counsel, &mut state.counsel);
        if state.stories.len() <= seat {
            state.stories.resize(seat + 1, None);
        }
        swap(&mut state.stories[seat], &mut state.story);
        self.seats_mut().all[seat] = one;
    }

    /// The countries that nobody decides for: the ones of who plays and is here.
    fn keep_guests(&mut self) {
        let mut guests: Vec<CountryId> = self
            .state()
            .seats
            .all
            .iter()
            .filter(|seat| !seat.away)
            .filter_map(|seat| seat.me.as_ref())
            .filter_map(|me| match me.place {
                Place::Country(country) if me.governs(sp_government::rules::rules()) => Some(country),
                _ => None,
            })
            .collect();
        guests.sort_unstable();
        guests.dedup();
        self.state_mut().governments.guests = guests;
    }

    /// Somebody new in the world, with an office or without one. The answer is their seat.
    pub fn welcome(&mut self, name: &str, player: NewPlayer) -> Result<usize, Refusal> {
        if self.state().seats.all.len() >= MOST_SEATS {
            return Err(Refusal::OutOfLimits);
        }
        let country = self.geography().country_of(player.home);
        if player.office.as_deref() == Some("head") && self.who_governs(country).is_some() {
            return Err(Refusal::Already);
        }
        let back = self.state().seats.now as usize;
        let seat = self.state().seats.all.len();
        self.seats_mut().all.push(Seat { name: name.to_owned(), ..Seat::default() });
        self.sit(seat);
        self.bring(player);
        self.sit(back);
        self.keep_guests();
        Ok(seat)
    }

    /// Two people sign a treaty. The one in the place is one of them, and the other governs the country it is with.
    pub fn agree(&mut self, pact: &Pact) -> Result<EventId, Refusal> {
        let (treaty, with) = match *pact {
            Pact::Sign { treaty, with } => (treaty, with),
            Pact::Away { seat, away } => {
                self.set_away(seat, away);
                return Ok(EventId(0));
            }
        };
        let other = CountryId(with);
        let own = self
            .state()
            .governments
            .me
            .as_ref()
            .and_then(|me| match me.place {
                Place::Country(country) => Some(country),
                _ => None,
            })
            .filter(|&country| self.state().governments.is_mine(country))
            .ok_or(Refusal::NotYourPower)?;
        if own == other || self.who_governs(other).is_none() || !(1..=5).contains(&treaty) {
            return Err(Refusal::Gone);
        }
        let known = self.state().affairs.treaties.iter().any(|one| {
            one.kind == treaty && one.ended.is_none() && one.sides.contains(&own) && one.sides.contains(&other)
        });
        if known {
            return Err(Refusal::Already);
        }
        let event = self.with_affairs(|affairs, _, scene| affairs.sign(scene, treaty, [own, other], Vec::new(), None));
        let (day, seat) = (self.today(), self.state().seats.now);
        let act = serde_json::to_string(pact).unwrap_or_default();
        self.state_mut().orders.push(crate::world::Order { day, seat, act });
        Ok(event)
    }

    /// The seat of who plays as the head of a country.
    pub fn who_governs(&self, country: CountryId) -> Option<usize> {
        self.seen()
            .iter()
            .position(|one| one.office.as_ref().is_some_and(|(_, place)| *place == Place::Country(country)))
    }

    /// Whether somebody is here. Who goes away for long leaves their country to the world until they come back.
    pub fn set_away(&mut self, seat: usize, away: bool) {
        let Some(one) = self.seats_mut().all.get_mut(seat) else { return };
        one.away = away;
        self.keep_guests();
        let act = serde_json::to_string(&Pact::Away { seat, away }).unwrap_or_default();
        let (day, seat) = (self.today(), self.state().seats.now);
        self.state_mut().orders.push(crate::world::Order { day, seat, act });
    }

    /// Everybody who plays, as the others see them.
    pub fn seen(&self) -> Vec<Seen> {
        let state = self.state();
        let now = state.seats.now as usize;
        let seen = |(at, seat): (usize, &Seat)| {
            let (me, career, person) = if at == now {
                (&state.governments.me, &state.elections.career, state.people.player().map(|player| player.person))
            } else {
                (&seat.me, &seat.career, seat.person)
            };
            Seen {
                name: seat.name.clone(),
                away: seat.away,
                person,
                office: me.as_ref().map(|me| (me.office.clone(), me.place)),
                country: career.as_ref().map(|career| career.country(self.geography())),
            }
        };
        state.seats.all.iter().enumerate().map(seen).collect()
    }

    /// The part of today that belongs to each of the others.
    pub(crate) fn live_seats(&mut self, first: EventId) {
        for seat in 1..self.state().seats.all.len() {
            self.sit(seat);
            self.live_place(first);
        }
        self.sit(0);
    }

    /// Whether the seats make sense: no two of them are the same person, and the one that is in the place is empty.
    pub(crate) fn seats_fit(&self) -> bool {
        let state = self.state();
        let seats = &state.seats;
        if seats.all.is_empty() {
            return seats.now == 0 && state.people.guests().is_empty();
        }
        let mut people: Vec<PersonId> = seats.all.iter().filter_map(|seat| seat.person).collect();
        let waiting: Vec<PersonId> = state.people.guests().iter().map(|player| player.person).collect();
        people.sort_unstable();
        seats.all.len() <= MOST_SEATS
            && (seats.now as usize) < seats.all.len()
            && seats.all[seats.now as usize].person.is_none()
            && seats.all[seats.now as usize].me.is_none()
            && seats.all.iter().all(|seat| seat.name.chars().count() <= 40)
            && people.is_sorted_by(|a, b| a < b)
            && people == waiting
    }

    /// Every seat has to be right in the place: what checks one player checks all of them.
    pub(crate) fn each_seat_is(&mut self, right: impl Fn(&Self) -> bool) -> bool {
        let back = self.state().seats.now as usize;
        let mut fine = true;
        for seat in 0..self.state().seats.all.len() {
            self.sit(seat);
            fine &= right(self);
        }
        self.sit(back);
        fine
    }
}
