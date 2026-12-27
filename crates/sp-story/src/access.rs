//! Being received by somebody with power. Nobody opens a door because a button was pressed: it takes a name, time, or somebody who asks for you.

use sp_core::{Date, EventId, PersonId, Place, codec};
use sp_government::Refusal;

use crate::{Hands, Story, Told};

/// Knocks that are remembered.
pub const MOST: usize = 60;

/// The ways to somebody, each with its price.
pub mod way {
    /// Waiting for a turn. It costs time.
    pub const LINE: u8 = 0;
    /// The chief of the party asks, and will ask something back.
    pub const GODFATHER: u8 = 1;
    /// The party asks, with political strength.
    pub const PARTY: u8 = 2;
    pub const DONOR: u8 = 3;
    /// A reporter puts the question in public.
    pub const PRESS: u8 = 4;
    /// A handshake at an event.
    pub const EVENT: u8 = 5;
    /// Something they would not like to read about.
    pub const SECRET: u8 = 6;
    pub const COUNT: u8 = 7;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Knock {
    pub who: PersonId,
    pub way: u8,
    pub made: Date,
    pub answer: Date,
    /// 0 waits, 1 was received, 2 was received by somebody else and 3 was refused.
    pub state: u8,
}

codec!(Knock { who, way, made, answer, state });

/// Somebody with power near the player: which place they govern and how high it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Door {
    pub person: PersonId,
    pub place: Place,
    /// 1 a town, 2 a region, 3 a country.
    pub rank: u8,
}

/// Takes political strength, from who has an office or from who only has a name.
pub(crate) fn pay(hands: &mut Hands<'_, '_>, points: i64) -> Result<(), Refusal> {
    let cost = points * 1_000;
    let has = strength(hands);
    if has < cost {
        return Err(Refusal::NoCapital);
    }
    if let Some(me) = &mut hands.governments.me {
        me.capital -= cost;
    } else if let Some(career) = &mut hands.elections.career {
        career.strength -= cost;
    }
    Ok(())
}

pub(crate) fn strength(hands: &Hands<'_, '_>) -> i64 {
    match (&hands.governments.me, &hands.elections.career) {
        (Some(me), _) => me.capital,
        (None, Some(career)) => career.strength,
        _ => 0,
    }
}

/// How high an office is, to be compared with who is behind a door.
pub fn rank(office: Option<&str>) -> i64 {
    match office {
        Some("head") => 4,
        Some("governor" | "senator" | "minister") => 3,
        Some("legislator" | "mayor" | "assembly") => 2,
        Some("councillor") => 1,
        _ => 0,
    }
}

impl Story {
    /// Who governs where the player lives, from the town to the country.
    pub fn doors(sight: &crate::Sight<'_>, offices: &sp_politics::Offices, home: sp_core::MunicipalityId) -> Vec<Door> {
        let geography = sight.geography;
        let me = sight.people.player().map(|player| player.person);
        let region = geography.municipalities.regions[home.index()];
        let places = [
            (Place::Municipality(home), 1),
            (Place::Region(region), 2),
            (Place::Country(geography.country_of(home)), 3),
        ];
        places
            .into_iter()
            .filter_map(|(place, rank)| {
                let (person, ..) = offices.holder(geography, place)?;
                (Some(person) != me && sight.people.is_alive(person)).then_some(Door { person, place, rank })
            })
            .collect()
    }

    /// Who governs the place of the player is somebody in their life, even from far away.
    pub(crate) fn open_doors(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(home) = hands.elections.career.as_ref().map(|career| career.home) else { return };
        let doors = Self::doors(&hands.sight(), hands.world.offices, home);
        for (key, rank) in [("mayor-here", 1), ("governor-here", 2)] {
            let holder = doors.iter().find(|door| door.rank == rank).map(|door| door.person);
            if self.bond(key).map(|bond| bond.person) == holder {
                continue;
            }
            self.circle.retain(|bond| bond.key != key);
            if let Some(holder) = holder.filter(|&holder| self.bond_of(holder).is_none()) {
                self.add(hands, key, holder, 0, 10);
            }
        }
        let today = hands.world.day;
        for at in 0..self.knocks.len() {
            if self.knocks[at].state == 0 && self.knocks[at].answer <= today {
                self.open_door(hands, at);
            }
        }
    }

    /// How much a door wants to open, before it is known. The screen says it in words.
    pub fn welcome(&self, sight: &crate::Sight<'_>, who: PersonId, by: u8) -> i64 {
        let Some(bond) = self.bond_of(who) else { return 0 };
        let there = match bond.key.as_str() {
            "head" => 4,
            "governor-here" | "boss" | "donor" => 3,
            "mayor-here" => 2,
            _ => 1,
        };
        let own = rank(sight.me.map(|me| me.office.as_str()));
        let known = sight.me.map_or(0, |me| me.fame) / 40;
        let way = match by {
            way::LINE => 8,
            way::GODFATHER => 24 + self.bond("boss").map_or(0, |boss| i64::from(boss.trust) / 4),
            way::PARTY => 20,
            way::DONOR => 28 + self.bond("donor").map_or(0, |donor| i64::from(donor.trust) / 5),
            way::PRESS => 10 + self.support("press") / 4 + known,
            way::EVENT => 16,
            way::SECRET => 60,
            _ => 0,
        };
        44 + i64::from(bond.trust) / 2 + i64::from(bond.respect) / 3 + known + (own - there) * 15 + way
            - self.knocks.iter().filter(|one| one.who == who && one.state == 3).count().min(3) as i64 * 5
    }

    pub(crate) fn knock(&mut self, hands: &mut Hands<'_, '_>, who: PersonId, by: u8) -> Result<EventId, Refusal> {
        let bond = self.bond_of(who).ok_or(Refusal::Gone)?;
        if by >= way::COUNT || !hands.world.people.is_alive(who) {
            return Err(Refusal::Gone);
        }
        if self.knocks.iter().any(|one| one.who == who && one.state == 0) {
            return Err(Refusal::Already);
        }
        let today = hands.world.day;
        // Who was just received does not come back the next week.
        let recent = |one: &&Knock| one.who == who && today.days() - one.answer.days() < 75;
        if self.knocks.iter().any(|one| recent(&&one) && one.state == 1) {
            return Err(Refusal::NotNow);
        }
        let event = self.last_event();
        let known = bond.known;
        // The price is paid when the favour is asked, and not when it works.
        let days = match by {
            way::LINE => 24,
            way::GODFATHER => {
                self.owe("boss", 18)?;
                6
            }
            way::PARTY => {
                pay(hands, 8)?;
                9
            }
            way::DONOR => {
                self.owe("donor", 24)?;
                4
            }
            way::PRESS => {
                self.change_trust(hands, who, -6, event);
                3
            }
            way::EVENT => {
                self.inner.tired = (self.inner.tired + 7).min(100);
                5
            }
            _ => {
                if known < 3 || self.bond_of(who).is_none_or(|bond| bond.hides == 0) {
                    return Err(Refusal::NotNow);
                }
                if let Some(bond) = self.bond_mut(who) {
                    bond.fear = (bond.fear + 34).min(100);
                }
                self.change_trust(hands, who, -26, event);
                self.mark("used-a-secret", today);
                1
            }
        };
        let old = self.knocks.len().saturating_sub(MOST - 1);
        self.knocks.drain(..old);
        self.knocks.push(Knock { who, way: by, made: today, answer: today.plus_days(days), state: 0 });
        Ok(event)
    }

    /// The player owes a favour to somebody, who has to like them enough to give it.
    fn owe(&mut self, key: &str, by: i16) -> Result<(), Refusal> {
        let who = self.bond(key).map(|bond| bond.person).ok_or(Refusal::Gone)?;
        let bond = self.bond_mut(who).ok_or(Refusal::Gone)?;
        if bond.trust < -10 || bond.owed < -70 {
            return Err(Refusal::NotWanted);
        }
        bond.owed = (bond.owed - by).max(-100);
        Ok(())
    }

    /// The answer arrives: a meeting, somebody else in their place, or a letter with a no.
    fn open_door(&mut self, hands: &mut Hands<'_, '_>, at: usize) {
        let (who, by) = (self.knocks[at].who, self.knocks[at].way);
        let score = self.welcome(&hands.sight(), who, by);
        let today = hands.world.day;
        let alive = hands.world.people.is_alive(who);
        self.knocks[at].state = match score {
            _ if !alive => 3,
            48.. => 1,
            28..48 => 2,
            _ => 3,
        };
        let scene = ["", "audience", "audience-other", "audience-no"][usize::from(self.knocks[at].state)];
        let cast = vec![("host".to_owned(), who)];
        if self.knocks[at].state == 3 {
            self.told.push(Told { scene: scene.to_owned(), day: today, cast });
        } else if !self.due.iter().any(|due| due.scene == scene) {
            self.due.push(crate::Due { scene: scene.to_owned(), on: today, cast });
        }
    }
}
