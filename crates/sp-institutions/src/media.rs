//! Outlets with a line, owners and readers, and the journalists who dig (MID-02, MID-04).

use sp_core::random::stream;
use sp_core::{CountryId, Date, PersonId, Topic, codec, scale, toward};

use crate::acts::Act;
use crate::rules::{institution_rules, watcher};
use crate::{Hands, Institutions};

/// How many outlets each country has.
pub const OUTLETS: usize = 5;

/// A journalist looking for something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dig {
    pub act: u32,
    /// How much is ready to be told, from 0 to 100.
    pub done: i64,
    pub since: Date,
}

codec!(Dig { act, done, since });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outlet {
    pub country: CountryId,
    /// Its name in the rules.
    pub name: u8,
    /// The company that has it. None is its own.
    pub owner: Option<u32>,
    /// What it believes, as the ideas of a person.
    pub economy: u8,
    pub customs: u8,
    /// From -100 (against the government) to 100.
    pub stance: i64,
    /// How much it is believed, from 0 to 100.
    pub credit: i64,
    /// Thousandths of the adults who hear it.
    pub reach: i64,
    /// The journalist who looks into things. Only the country of the player has them with a name.
    pub reporter: Option<PersonId>,
    pub dig: Option<Dig>,
}

codec!(Outlet { country, name, owner, economy, customs, stance, credit, reach, reporter, dig });

/// Outlets of a country, all different.
pub fn found(hands: &Hands<'_, '_>, country: CountryId) -> Vec<Outlet> {
    let rules = institution_rules();
    let mut random = hands.scene.random(stream::PRESS, country.0);
    let mut names: Vec<usize> = (0..rules.outlets.len()).collect();
    for at in (1..names.len()).rev() {
        names.swap(at, random.below(at as u32 + 1) as usize);
    }
    // At least one that people see and one that people read.
    for (place, kind) in ["tv", "paper"].into_iter().enumerate() {
        if let Some(at) = names.iter().position(|&name| rules.outlets[name].kind == kind) {
            names.swap(place, at);
        }
    }
    let companies: Vec<u32> = hands
        .scene
        .companies
        .of(country)
        .filter(|(_, one)| one.ended.is_none() && one.owner.is_some())
        .map(|(at, _)| at)
        .collect();
    names
        .into_iter()
        .take(OUTLETS)
        .map(|name| {
            let kind = rules.outlet_kind(name);
            let owned = !matches!(kind.id.as_str(), "independent" | "agency") && random.chance(3, 5);
            let owner = if owned { random.pick(&companies).copied() } else { None };
            let economy = (30 + random.below(41) + if owner.is_some() { 14 } else { 0 }) as u8;
            Outlet {
                country,
                name: name as u8,
                owner,
                economy,
                customs: (22 + random.below(57)) as u8,
                stance: i64::from(random.below(61)) - 30,
                credit: (kind.credit + i64::from(random.below(23)) - 11).clamp(20, 95),
                reach: kind.reach * i64::from(70 + random.below(61)) / 100,
                reporter: None,
                dig: None,
            }
        })
        .collect()
}

impl Institutions {
    pub fn outlets_of(&self, country: CountryId) -> impl Iterator<Item = (usize, &Outlet)> {
        self.outlets.iter().enumerate().filter(move |(_, one)| one.country == country)
    }

    /// How good the press of a country is at finding things, from 0 to 100.
    pub fn press(&self, country: CountryId) -> i64 {
        let rights = self.courts_of(country).rights;
        let (sum, count) = self
            .outlets_of(country)
            .fold((0, 0), |(sum, count), (_, one)| (sum + one.credit - one.stance.max(0) / 3, count + 1));
        if count == 0 { 0 } else { (sum / count * rights / 80).clamp(0, 95) }
    }

    /// A month of the outlets: whom they like, what they find and what that does to what people think.
    pub fn press_month(&mut self, hands: &mut Hands<'_, '_>) {
        let mut heads = vec![None; self.courts.len()];
        for country in hands.scene.lived() {
            heads[country.index()] = hands.scene.head(country).map(|head| hands.scene.traits(head).beliefs);
        }
        let mut sway = vec![(0_i64, 0_i64); self.courts.len()];
        for at in 0..self.outlets.len() {
            let country = self.outlets[at].country;
            let Some(ideas) = heads[country.index()] else { continue };
            let mine = hands.governments.is_mine(country) || hands.is_home(country);
            let approval = hands.scene.approval(country);
            let shame = self.shame(hands, country);
            let rights = self.courts[country.index()].rights;
            let mut random = hands.scene.random(stream::PRESS, at as u32 | 1 << 28);
            let one = &mut self.outlets[at];
            let far = (i64::from(one.economy) - i64::from(ideas[0])).abs()
                + (i64::from(one.customs) - i64::from(ideas[1])).abs();
            // Where rights do not hold, nobody says much against who governs.
            let fear = (55 - rights).max(0);
            let goal = 34 - far + (approval / 10_000 - 45) / 2 - shame / 2 + fear + i64::from(random.below(21)) - 10;
            one.stance = toward(one.stance, goal.clamp(-90, 90), 6);
            // Who is always in favour, or always against, is believed less.
            let kind = institution_rules().outlet_kind(usize::from(one.name));
            one.credit = toward(one.credit, (kind.credit + 8 - one.stance.abs() / 4).clamp(15, 95), 40);
            let line = &mut sway[country.index()];
            line.0 += one.stance * one.credit * one.reach / 100;
            line.1 += one.reach;
            if mine && one.reporter.is_none_or(|person| !hands.scene.people.is_alive(person)) {
                let origin = hands.scene.memory.of(Some(country), Topic::Press);
                one.reporter = Some(hands.scene.people.invent(
                    hands.scene.geography,
                    country,
                    (26, 58),
                    hands.scene.day,
                    origin,
                    &mut random,
                ));
            }
            self.dig(hands, at, &mut random);
        }
        for (at, &(sum, reach)) in sway.iter().enumerate() {
            if reach == 0 {
                continue;
            }
            // A press that is all against takes two or three points of support in a year.
            let push = (sum / reach / 22).clamp(-4, 4);
            let government = &mut hands.governments.nations[at];
            government.said = government.said.map(|said| (said + push).clamp(-150, 150));
        }
    }

    /// A journalist goes on with what they are looking at.
    fn dig(&mut self, hands: &mut Hands<'_, '_>, at: usize, random: &mut sp_core::Random) {
        let Some(mut dig) = self.outlets[at].dig else { return };
        let Some(position) = self.acts.iter().position(|act| act.number == dig.act) else {
            self.outlets[at].dig = None;
            return;
        };
        let act = self.acts[position];
        dig.done += (self.outlets[at].credit / 5 + act.trail / 50) * i64::from(50 + random.below(101)) / 100;
        if dig.done >= 100 {
            let (name, reporter) = (self.outlets[at].name, self.outlets[at].reporter);
            self.outlets[at].dig = None;
            self.outlets[at].credit = (self.outlets[at].credit + 3).min(95);
            self.acts.remove(position);
            self.discover(hands, act, watcher::PRESS, Some((name, reporter)));
        } else {
            self.outlets[at].dig = Some(dig);
        }
    }

    /// The outlet that would look at an act: believed, not a friend, and not owned by who took part.
    pub(crate) fn who_digs(&self, act: &Act) -> Option<usize> {
        self.outlets_of(act.country)
            .filter(|(_, one)| one.dig.is_none() && (one.owner.is_none() || one.owner != act.company))
            .max_by_key(|&(at, one)| (one.credit - one.stance, std::cmp::Reverse(at)))
            .map(|(at, _)| at)
    }
}

/// People who hear an outlet.
pub fn audience(hands_people: i64, one: &Outlet) -> i64 {
    scale(hands_people, one.reach, 1000)
}
