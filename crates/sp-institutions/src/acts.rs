//! Illegal acts of who has power (LEI-09, LEI-13). They are abstract: who, what form, how much, and the trail that stays. Nobody hears of one until a
//! watcher finds it, and an act of the player leaves the same trail as any other (LEI-10).

use sp_core::random::stream;
use sp_core::{CountryId, Date, EventId, PersonId, Place, RegionId, Topic, codec, scale};
use sp_economy::Area;

use crate::Hands;
use crate::rules::{WATCHERS, institution_rules, watcher};

/// What is not about any ministry.
pub const NO_BODY: u8 = 255;
/// After this, nobody can be accused of it any more.
const FORGOTTEN: i32 = 12;
/// Acts kept for each country, the ones that left more trail first.
const MOST: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Act {
    pub number: u32,
    /// A form of corruption, by its position in the rules.
    pub kind: u8,
    pub country: CountryId,
    pub person: PersonId,
    pub company: Option<u32>,
    pub body: u8,
    /// In cents of the money of the country.
    pub amount: i64,
    pub since: Date,
    /// What put the person where they could do it.
    pub cause: EventId,
    /// How much there is to be found, from 0 to 1000.
    pub trail: i64,
}

codec!(Act { number, kind, country, person, company, body, amount, since, cause, trail });

/// Where somebody is in a government: 0 the head, 1 a minister, 2 a region, 3 a town, 4 the leader of a party, 5 nobody.
pub fn rank(hands: &Hands<'_, '_>, country: CountryId, person: PersonId) -> u8 {
    let scene = &hands.scene;
    let government = &hands.governments.nations[country.index()];
    match scene.offices.post(scene.geography, person) {
        Some(Place::Country(_)) => 0,
        _ if government.ministries.iter().any(|ministry| ministry.minister == person) => 1,
        Some(Place::Region(_)) => 2,
        Some(Place::Municipality(_)) => 3,
        _ if government.parliament.parties.iter().any(|party| party.leader == Some(person)) => 4,
        _ => 5,
    }
}

/// Money that a form of corruption takes, from the budget of the area where it happens.
fn size_of(hands: &Hands<'_, '_>, country: CountryId, body: u8, size: i64, luck: i64) -> i64 {
    let nation = &hands.scene.economy.nations[country.index()];
    let area = hands.scene.rules.body(body).map_or(nation.areas[Area::Administration.index()], |body| {
        nation.areas[body.budget().index()] * body.share / 100
    });
    // From a third to three times of the usual size.
    (scale(area.max(nation.year() / 60), size, 100_000) * luck / 100).max(nation.average_wage() / 2)
}

/// The company that would take part: the largest of the sector the ministry buys from.
fn partner(hands: &Hands<'_, '_>, country: CountryId, body: u8, luck: u32) -> Option<u32> {
    let sector = match body {
        7 | 14 => 4,
        8 | 15 => 2,
        11 => 0,
        10 => 1,
        13 => 7,
        _ => 5,
    };
    let companies = hands.scene.companies;
    let mut open: Vec<(u32, i64)> = companies
        .of(country)
        .filter(|(_, one)| one.ended.is_none() && one.owner.is_some())
        .map(|(at, one)| (at, one.revenue * if one.sector == sector { 6 } else { 1 }))
        .collect();
    open.sort_by_key(|&(at, weight)| (std::cmp::Reverse(weight), at));
    open.truncate(4);
    open.get(luck as usize % open.len().max(1)).map(|&(at, _)| at)
}

/// Does it. What it brings to who did it is up to who calls.
pub fn commit(
    hands: &mut Hands<'_, '_>,
    number: u32,
    country: CountryId,
    person: PersonId,
    kind: u8,
    body: u8,
    cause: EventId,
) -> Act {
    let rule = &institution_rules().practices[usize::from(kind)];
    let mut random = hands.scene.random(stream::ACTS, number | 1 << 30);
    let amount = size_of(hands, country, body, rule.size, 35 + i64::from(random.below(200)));
    let company = rule.company.then(|| partner(hands, country, body, random.below(8))).flatten();
    // Organized people leave less behind, and nobody leaves nothing.
    let tidy = i64::from(hands.scene.traits(person).skills[5]);
    let trail = rule.trail * 9 - (tidy - 50) * 4 + i64::from(random.below(260)) - 60;
    Act {
        number,
        kind,
        country,
        person,
        company,
        body,
        amount,
        since: hands.scene.day,
        cause,
        trail: trail.clamp(90, 980),
    }
}

/// Somebody with power and few limits may do something this month. Never more than one in each country.
pub fn tempt(hands: &mut Hands<'_, '_>, country: CountryId, control: i64, next: &mut u32) -> Option<Act> {
    let scene = &hands.scene;
    let head = scene.head(country)?;
    let mine = hands.governments.is_held(country);
    let mut random = scene.random(stream::ACTS, country.0);
    let ministries = &hands.governments.nations[country.index()].ministries;
    let (person, body, cause) = match random.below(10) {
        0 | 1 => (head, NO_BODY, scene.people.origin(head)),
        2 | 3 => {
            let regions = scene.geography.regions_of(country);
            let at = regions.start + random.below(regions.len() as u32) as usize;
            let place = Place::Region(RegionId::from_index(at));
            let (person, ..) = scene.offices.holder(scene.geography, place)?;
            (person, NO_BODY, scene.people.origin(person))
        }
        _ => {
            let ministry = random.pick(ministries)?;
            (ministry.minister, ministry.body, ministry.event)
        }
    };
    // The player decides for themself.
    if hands.is_me(person) {
        return None;
    }
    let nature = scene.traits(person).nature.map(i64::from);
    let greed = 100 - nature[1] + (nature[0] - 50) / 2 - (nature[3] - 50) / 3;
    if greed < 34 {
        return None;
    }
    let chance = greed * greed / 60 * (135 - control).max(20) / 100;
    if !random.chance(chance as u32, 1000) {
        return None;
    }
    let rules = institution_rules();
    let kinds: Vec<u64> = rules
        .practices
        .iter()
        .map(|one| if one.bodies.contains(&body) || one.bodies.is_empty() { 6 } else { 1 + u64::from(body == NO_BODY) })
        .collect();
    let kind = sp_government::parliament::pick(&kinds, &mut random)? as u8;
    *next += 1;
    let act = commit(hands, *next, country, person, kind, body, cause);
    gain(hands, &act, mine);
    Some(act)
}

/// What an act gives to who did it, besides the money: a party with funds, or friends in the parliament.
pub fn gain(hands: &mut Hands<'_, '_>, act: &Act, mine: bool) {
    let government = &mut hands.governments.nations[act.country.index()];
    match institution_rules().practices[usize::from(act.kind)].id.as_str() {
        "campaign" | "slush" => {
            let party = government
                .ministries
                .iter()
                .find(|ministry| ministry.minister == act.person)
                .and_then(|ministry| ministry.party)
                .or(government.head)
                .map(usize::from);
            if let Some(party) = party.and_then(|at| government.parliament.parties.get_mut(at)) {
                party.funds = party.funds.saturating_add(act.amount / 4);
            }
        }
        "votes" => {
            let head = government.head.map(usize::from);
            for (_, party) in government.parliament.parties.iter_mut().enumerate().filter(|(at, _)| Some(*at) != head) {
                party.bond = (party.bond + if mine { 45 } else { 25 }).min(900);
            }
        }
        _ => {}
    }
}

/// How well each watcher works in a country, from 0 to 100.
pub fn eyes(independence: i64, speed: i64, press: i64, inquiry: bool) -> [i64; WATCHERS] {
    let mut eyes = [0; WATCHERS];
    eyes[usize::from(watcher::AUDIT)] = independence * 7 / 10 + 10;
    eyes[usize::from(watcher::COMPTROLLER)] = independence * 4 / 10 + 8;
    eyes[usize::from(watcher::PRESS)] = press;
    eyes[usize::from(watcher::POLICE)] = independence * 6 / 10 + speed * 2 / 10;
    eyes[usize::from(watcher::PROSECUTORS)] = independence * 8 / 10 + speed / 10;
    eyes[usize::from(watcher::INQUIRY)] = if inquiry { 90 } else { 0 };
    eyes
}

/// The chance that somebody finds an act this month, in thousandths, and the part of each watcher. The same for everybody.
pub fn risk(act: &Act, eyes: &[i64; WATCHERS]) -> (i64, [u64; WATCHERS]) {
    let found = &institution_rules().practices[usize::from(act.kind)].found;
    let mut parts = [0; WATCHERS];
    let mut sum = 0;
    for (part, (&good, &eye)) in parts.iter_mut().zip(found.iter().zip(eyes)) {
        let one = good * eye * act.trail;
        *part = one as u64;
        sum += one;
    }
    // A clear trail under good watchers is found in about a year and a half.
    ((sum / 26_000).clamp(1, 160), parts)
}

/// The chance of being found within some years, from 0 to 100, for who thinks about doing it.
pub fn risk_in(act: &Act, eyes: &[i64; WATCHERS], months: u32) -> i64 {
    let monthly = risk(act, eyes).0;
    let mut free = 1_000_000_i64;
    for _ in 0..months {
        free = free * (1000 - monthly) / 1000;
    }
    (1_000_000 - free) / 10_000
}

/// Trails get cold, and what is too old is over.
pub fn cool(acts: &mut Vec<Act>, today: Date) {
    acts.retain_mut(|act| {
        act.trail = act.trail * 993 / 1000;
        act.trail > 40 && today < act.since.plus_years(FORGOTTEN)
    });
    // Few are kept for each country, and the oldest of the weak ones are the first to go.
    acts.sort_by_key(|act| (act.country, std::cmp::Reverse(act.trail), act.number));
    let mut count = (CountryId(u32::MAX), 0);
    acts.retain(|act| {
        count = if count.0 == act.country { (act.country, count.1 + 1) } else { (act.country, 1) };
        count.1 <= MOST
    });
    acts.sort_by_key(|act| act.number);
}

/// What the ministry of an act is about, for whoever looks for causes.
pub fn topic_of(act: &Act) -> Topic {
    match act.body {
        7 | 14 => Topic::Works,
        2 | 15 => Topic::Budget,
        4 => Topic::Health,
        8 => Topic::War,
        _ => Topic::Government,
    }
}
