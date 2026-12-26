//! Offices, terms and elections, by the calendar of each country (SIM-04).

use sp_core::codec::{Decode, DecodeError, Encode, Reader, Writer};
use sp_core::random::stream;
use sp_core::{
    CountryId, Date, Effect, EffectKind, Event, EventId, EventKind, EventLog, MunicipalityId, OfficeRule, PersonId,
    Place, Random, RegionId, Seed, ratio,
};
use sp_geo::{Field, Geography};
use sp_people::People;

const TOO_OLD_TO_RUN: i32 = 80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The head of the country.
    Head,
    /// The parliament. Its members do not have names yet.
    Legislature,
    Region,
    Municipality,
}

impl Tier {
    pub const ALL: [Self; 4] = [Self::Head, Self::Legislature, Self::Region, Self::Municipality];

    pub fn rule(self, offices: &sp_geo::Offices) -> OfficeRule {
        match self {
            Self::Head => offices.head,
            Self::Legislature => offices.legislature,
            Self::Region => offices.region,
            Self::Municipality => offices.municipality,
        }
    }

    /// The youngest and the oldest a newcomer can be.
    fn ages(self) -> (u32, u32) {
        match self {
            Self::Head | Self::Legislature => (40, 75),
            Self::Region => (35, 72),
            Self::Municipality => (25, 70),
        }
    }
}

/// One line for each office: first the countries, then the regions, then the municipalities. Where nobody lives, nobody governs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offices {
    holders: Vec<Option<PersonId>>,
    since: Vec<Date>,
    /// Terms in a row of the holder. Zero for who is finishing the term of somebody else.
    terms: Vec<u8>,
    /// Who won and has not started yet.
    elected: Vec<Option<PersonId>>,
    /// The last election of each tier of each country in the record.
    elections: Vec<Option<EventId>>,
    /// The last fiscal year of each country in the record.
    fiscal: Vec<Option<EventId>>,
    /// The office of each person. It comes from `holders` and is not saved.
    posts: Vec<Option<u32>>,
}

/// What offices need from the rest of the world for a day.
pub struct Today<'a> {
    pub geography: &'a Geography,
    pub people: &'a mut People,
    pub log: &'a mut EventLog,
    pub seed: Seed,
    pub day: Date,
    /// How many people approve who governs a place, in millionths.
    pub approval: &'a dyn Fn(Place) -> i64,
    /// What happened in the streets of a country, if it is newer than its last election.
    pub streets: &'a dyn Fn(CountryId) -> Option<EventId>,
    /// Who won an office today, when its votes were counted one by one. The others are decided by how people live there.
    pub chosen: &'a dyn Fn(Place) -> Option<PersonId>,
    /// Whether a country does not vote now, because somebody took the power by force.
    pub suspended: &'a dyn Fn(CountryId) -> bool,
}

impl Offices {
    /// Fills every office with somebody whose term is already running.
    pub fn new(today: &mut Today<'_>, began: EventId) -> Self {
        let geography = today.geography;
        let countries = geography.countries.len();
        let count = countries + geography.regions.len() + geography.municipalities.names.len();
        let mut offices = Self {
            holders: vec![None; count],
            since: vec![today.day; count],
            terms: vec![0; count],
            elected: vec![None; count],
            elections: vec![None; countries * Tier::ALL.len()],
            fiscal: vec![None; countries],
            posts: Vec::new(),
        };
        for country in geography.country_ids() {
            for tier in [Tier::Head, Tier::Region, Tier::Municipality] {
                let rule = tier.rule(&geography.country(country).offices);
                for office in range(geography, country, tier) {
                    if geography.total(towns_of(geography, office), Field::Population) == 0 {
                        continue;
                    }
                    let mut random = Random::new(today.seed, stream::BEGINNING, office as u32, today.day);
                    // Old enough to have been elected years ago.
                    let (youngest, oldest) = tier.ages();
                    let person =
                        today.people.invent(geography, country, (youngest + 12, oldest), today.day, began, &mut random);
                    offices.since[office] =
                        running_since(&rule, today.day).unwrap_or(today.day.plus_days(-(random.below(3650) as i32)));
                    offices.terms[office] = 1 + random.below(u32::from(rule.limit).clamp(1, 3)) as u8;
                    offices.holders[office] = Some(person);
                    offices.seat(person, office);
                }
            }
        }
        offices
    }

    /// One day: the dead are replaced, the fiscal years begin, countries vote and winners take office.
    pub fn advance(&mut self, today: &mut Today<'_>, began: EventId, deaths: &[(PersonId, EventId)]) {
        for &(person, death) in deaths {
            if let Some(office) = self.posts.get(person.index()).copied().flatten() {
                self.succeed(today, office as usize, death);
            }
        }
        for country in today.geography.country_ids() {
            let rules = &today.geography.country(country).offices;
            if rules.fiscal.in_year(today.day.year()) == today.day {
                let cause = self.fiscal[country.index()].unwrap_or(began);
                self.fiscal[country.index()] =
                    Some(record(today, EventKind::FiscalYearBegan, Place::Country(country), None, cause, vec![]));
            }
            // The calendar goes on, and the votes of these years do not happen.
            if (today.suspended)(country) {
                continue;
            }
            for tier in Tier::ALL {
                let rule = tier.rule(rules);
                let Some(vote) = rule.vote else { continue };
                if vote.is_on(today.day) {
                    self.vote(today, country, tier, &rule, began);
                }
                if vote.latest(today.day).is_some_and(|last| rule.starts_after(last) == today.day) {
                    self.begin(today, country, tier, began);
                }
            }
        }
    }

    fn vote(&mut self, today: &mut Today<'_>, country: CountryId, tier: Tier, rule: &OfficeRule, began: EventId) {
        let last = country.index() * Tier::ALL.len() + tier as usize;
        let disputed: Vec<usize> =
            range(today.geography, country, tier).filter(|&office| self.holders[office].is_some()).collect();
        if today.geography.total(today.geography.municipalities_of(country), Field::Population) == 0 {
            return;
        }
        let mut effects = vec![Effect { what: EffectKind::Tier, amount: tier as i64 }];
        if tier != Tier::Legislature {
            effects.push(Effect { what: EffectKind::Offices, amount: disputed.len() as i64 });
        }
        let cause = self.elections[last].unwrap_or(began);
        // Who wins again depends on how people live. The luck of each office is drawn before the event, so it can say how many lost.
        let counted: Vec<Option<PersonId>> =
            disputed.iter().map(|&office| (today.chosen)(describe(today.geography, office).2)).collect();
        let wins: Vec<bool> = disputed
            .iter()
            .zip(&counted)
            .map(|(&office, counted)| {
                if counted.is_some() {
                    return *counted == self.holders[office];
                }
                let mut random = Random::new(today.seed, stream::ELECTIONS, office as u32, today.day);
                random.chance(chance_to_return((today.approval)(describe(today.geography, office).2)), 100)
            })
            .collect();
        if !wins.is_empty() {
            let kept = wins.iter().filter(|&&won| won).count() as i64;
            effects.push(Effect { what: EffectKind::Share, amount: ratio(kept, wins.len() as i64) });
        }
        let causes = match (today.streets)(country).filter(|&protest| protest > cause) {
            Some(protest) if tier != Tier::Legislature => vec![protest, cause],
            _ => vec![cause],
        };
        let election = today.log.record(Event {
            day: today.day,
            kind: EventKind::ElectionHeld,
            place: Place::Country(country),
            people: vec![],
            causes,
            effects,
        });
        self.elections[last] = Some(election);
        for ((office, won), counted) in disputed.into_iter().zip(wins).zip(counted) {
            if counted.is_some() {
                self.elected[office] = counted;
                continue;
            }
            let mut random = Random::new(today.seed, stream::ELECTIONS, office as u32 | 1 << 31, today.day);
            let may_run = |person: &PersonId| {
                (rule.limit == 0 || self.terms[office] < rule.limit)
                    && today.people.age(*person, today.day) < TOO_OLD_TO_RUN
            };
            let returned = self.holders[office].filter(may_run).filter(|_| won);
            self.elected[office] = Some(returned.unwrap_or_else(|| {
                today.people.invent(today.geography, country, tier.ages(), today.day, election, &mut random)
            }));
        }
    }

    fn begin(&mut self, today: &mut Today<'_>, country: CountryId, tier: Tier, began: EventId) {
        let election = self.elections[country.index() * Tier::ALL.len() + tier as usize].unwrap_or(began);
        if tier == Tier::Legislature {
            if election != began {
                record(today, EventKind::LegislatureBegan, Place::Country(country), None, election, vec![]);
            }
            return;
        }
        for office in range(today.geography, country, tier) {
            let Some(before) = self.holders[office] else { continue };
            // Nobody was elected when the vote came before the first day of the game, or the winner died before starting.
            let winner =
                self.elected[office].take().filter(|&winner| today.people.is_alive(winner)).unwrap_or_else(|| {
                    let mut random = Random::new(today.seed, stream::SUCCESSION, office as u32, today.day);
                    today.people.invent(today.geography, country, tier.ages(), today.day, election, &mut random)
                });
            let terms = if winner == before { self.terms[office].saturating_add(1) } else { 1 };
            self.take(today, office, winner, terms, election);
        }
    }

    /// The last election of a kind of office of a country, if the game has seen one.
    pub fn last_election(&self, country: CountryId, tier: Tier) -> Option<EventId> {
        self.elections[country.index() * Tier::ALL.len() + tier as usize]
    }

    /// Who governs a country has to leave, and somebody else finishes the term.
    pub fn fall(&mut self, today: &mut Today<'_>, country: CountryId, cause: EventId) {
        if self.holders[country.index()].is_some() {
            self.succeed(today, country.index(), cause);
        }
    }

    /// Who was chosen in a second round will take the office instead of who was ahead in the first one.
    pub fn elect(&mut self, geography: &Geography, place: Place, person: PersonId) {
        if let Some(office) = place_of(geography, place) {
            self.elected[office] = Some(person);
        }
    }

    /// Who won an office and waits for its first day.
    pub fn waiting(&self, geography: &Geography, place: Place) -> Option<PersonId> {
        self.elected[place_of(geography, place)?]
    }

    /// Whoever has an office leaves it before the end, and somebody else finishes the term.
    pub fn vacate(&mut self, today: &mut Today<'_>, place: Place, cause: EventId) {
        if let Some(office) = place_of(today.geography, place).filter(|&office| self.holders[office].is_some()) {
            self.succeed(today, office, cause);
        }
    }

    /// Puts somebody in an office from today, whoever was there before. It is how a player begins.
    pub fn install(&mut self, today: &mut Today<'_>, place: Place, person: PersonId, cause: EventId) {
        let Some(office) = place_of(today.geography, place) else { return };
        let since = self.since[office];
        self.take(today, office, person, 1, cause);
        // The term that was running goes on.
        self.since[office] = since;
    }

    /// Somebody finishes the term of who died.
    fn succeed(&mut self, today: &mut Today<'_>, office: usize, death: EventId) {
        let (country, tier, _) = describe(today.geography, office);
        let mut random = Random::new(today.seed, stream::SUCCESSION, office as u32, today.day);
        let successor = today.people.invent(today.geography, country, tier.ages(), today.day, death, &mut random);
        self.take(today, office, successor, 0, death);
    }

    fn take(&mut self, today: &mut Today<'_>, office: usize, person: PersonId, terms: u8, cause: EventId) {
        let place = describe(today.geography, office).2;
        let mut effects = vec![Effect { what: EffectKind::Holder, amount: i64::from(person.0) }];
        if let Some(before) = self.holders[office].filter(|&before| before != person) {
            effects.push(Effect { what: EffectKind::Vacancy, amount: i64::from(before.0) });
            self.posts[before.index()] = None;
        }
        self.holders[office] = Some(person);
        self.since[office] = today.day;
        self.terms[office] = terms;
        self.seat(person, office);
        record(today, EventKind::TookOffice, place, Some(person), cause, effects);
    }

    fn seat(&mut self, person: PersonId, office: usize) {
        if self.posts.len() <= person.index() {
            self.posts.resize(person.index() + 1, None);
        }
        self.posts[person.index()] = Some(office as u32);
    }

    /// Finds the office of each person again, after the columns were read.
    pub fn link(&mut self) {
        self.posts.clear();
        for office in 0..self.holders.len() {
            if let Some(person) = self.holders[office] {
                self.seat(person, office);
            }
        }
    }

    /// Who governs a place, since when, and for how many terms in a row.
    pub fn holder(&self, geography: &Geography, place: Place) -> Option<(PersonId, Date, u8)> {
        let office = place_of(geography, place)?;
        Some((self.holders[office]?, self.since[office], self.terms[office]))
    }

    /// The place a person governs.
    pub fn post(&self, geography: &Geography, person: PersonId) -> Option<Place> {
        self.posts.get(person.index()).copied().flatten().map(|office| describe(geography, office as usize).2)
    }

    pub fn holders(&self) -> impl Iterator<Item = PersonId> {
        self.holders.iter().flatten().copied()
    }

    /// Every column has its length, everyone named exists, and every event and day is in the past. Data from outside passes here first.
    pub fn fits(&self, geography: &Geography, people: usize, today: Date, next: EventId) -> bool {
        let (countries, count) = (geography.countries.len(), self.holders.len());
        count == countries + geography.regions.len() + geography.municipalities.names.len()
            && [self.since.len(), self.terms.len(), self.elected.len()].iter().all(|&length| length == count)
            && self.elections.len() == countries * Tier::ALL.len()
            && self.fiscal.len() == countries
            && self.holders.iter().chain(&self.elected).flatten().all(|person| person.index() < people)
            && self.elections.iter().chain(&self.fiscal).flatten().all(|&event| event < next)
            && self.since.iter().all(|since| (today.days() - 366 * 200..=today.days()).contains(&since.days()))
    }
}

fn record(
    today: &mut Today<'_>,
    kind: EventKind,
    place: Place,
    person: Option<PersonId>,
    cause: EventId,
    effects: Vec<Effect>,
) -> EventId {
    today.log.record(Event {
        day: today.day,
        kind,
        place,
        people: person.into_iter().collect(),
        causes: vec![cause],
        effects,
    })
}

/// In a hundred, how many of the ones who may run again win, by how many approve them.
fn chance_to_return(approval: i64) -> u32 {
    (60 + (approval / 10_000 - 45) * 17 / 10).clamp(6, 95) as u32
}

/// The offices of a tier in a country. The parliament has none with a name.
fn range(geography: &Geography, country: CountryId, tier: Tier) -> std::ops::Range<usize> {
    let regions = geography.countries.len();
    let towns = regions + geography.regions.len();
    let shift = |range: std::ops::Range<usize>, by: usize| range.start + by..range.end + by;
    match tier {
        Tier::Head => country.index()..country.index() + 1,
        Tier::Legislature => 0..0,
        Tier::Region => shift(geography.regions_of(country), regions),
        Tier::Municipality => shift(geography.municipalities_of(country), towns),
    }
}

/// The line of the office that governs a place.
fn place_of(geography: &Geography, place: Place) -> Option<usize> {
    let regions = geography.countries.len();
    match place {
        Place::Country(id) => Some(id.index()),
        Place::Region(id) => Some(regions + id.index()),
        Place::Municipality(id) => Some(regions + geography.regions.len() + id.index()),
        Place::World | Place::Locality(_) => None,
    }
}

fn describe(geography: &Geography, office: usize) -> (CountryId, Tier, Place) {
    let regions = geography.countries.len();
    let towns = regions + geography.regions.len();
    if office < regions {
        let id = CountryId::from_index(office);
        (id, Tier::Head, Place::Country(id))
    } else if office < towns {
        let id = RegionId::from_index(office - regions);
        (geography.regions[id.index()].country, Tier::Region, Place::Region(id))
    } else {
        let id = MunicipalityId::from_index(office - towns);
        (geography.country_of(id), Tier::Municipality, Place::Municipality(id))
    }
}

/// The municipalities an office governs.
fn towns_of(geography: &Geography, office: usize) -> std::ops::Range<usize> {
    match describe(geography, office).2 {
        Place::Country(id) => geography.municipalities_of(id),
        Place::Region(id) => geography.municipalities_of_region(id),
        Place::Municipality(id) => id.index()..id.index() + 1,
        Place::World | Place::Locality(_) => 0..0,
    }
}

/// The first day of the term that is running, when there are votes.
fn running_since(rule: &OfficeRule, today: Date) -> Option<Date> {
    let vote = rule.vote?;
    let last = vote.latest(today)?;
    [Some(last), vote.latest(last.plus_days(-1))]
        .into_iter()
        .flatten()
        .map(|vote| rule.starts_after(vote))
        .find(|&start| start <= today)
}

impl Encode for Offices {
    fn encode(&self, out: &mut Writer) {
        self.holders.encode(out);
        self.since.encode(out);
        self.terms.encode(out);
        self.elected.encode(out);
        self.elections.encode(out);
        self.fiscal.encode(out);
    }
}

impl Decode for Offices {
    /// `link` must be called after `fits` says that the people exist.
    fn decode(from: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            holders: Decode::decode(from)?,
            since: Decode::decode(from)?,
            terms: Decode::decode(from)?,
            elected: Decode::decode(from)?,
            elections: Decode::decode(from)?,
            fiscal: Decode::decode(from)?,
            posts: Vec::new(),
        })
    }
}
