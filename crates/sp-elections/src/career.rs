//! The life of the player in politics: who knows them and where, the party, the offices they had, and the campaign they are in.

use sp_core::codec;
use sp_core::{Date, EventId, MunicipalityId, PersonId, Place, RegionId};
use sp_geo::Geography;
use sp_government::act::Candidate as Name;

use crate::race::Seat;
use crate::rules::{CROWDS, election_rules};

/// An office somebody had, or a vote they lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    /// A `Seat`, or one of the two positions that nobody votes for in public.
    pub seat: u8,
    pub place: Place,
    pub from: Date,
    pub to: Option<Date>,
    pub votes: u64,
    pub won: bool,
}

codec!(Held { seat, place, from, to, votes, won });

/// Who leads a party, and who leads a movement.
pub const LEADS_PARTY: u8 = 100;
pub const LEADS_MOVEMENT: u8 = 101;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FallKind {
    /// Somebody else had more votes.
    Lost,
    /// The term ended, and there was no other.
    Ended,
    /// The government fell.
    Fell,
    /// They left because they wanted.
    Resigned,
    /// The parliament ended the government.
    Removed,
    /// A court condemned them.
    Convicted,
}

/// The day the player was left without what they had or wanted (PER-09).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fall {
    /// A `FallKind`.
    pub kind: u8,
    pub seat: u8,
    pub place: Place,
    pub day: Date,
    pub event: EventId,
    /// The race, when it was a vote.
    pub race: Option<u32>,
    pub seen: bool,
}

codec!(Fall { kind, seat, place, day, event, race, seen });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    pub day: Date,
    /// Its position in the rules.
    pub kind: u8,
    pub region: u32,
}

codec!(Stop { day, kind, region });

/// Money somebody wants to give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub number: u32,
    /// 0 many people, 1 one business person, 2 an allied party, 3 a company.
    pub kind: u8,
    pub amount: i64,
    pub legal: bool,
    pub until: Date,
}

codec!(Offer { number, kind, amount, legal, until });

/// Something said in a debate or to the press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub question: u8,
    pub choice: u8,
    /// Whether a check of the facts found it right.
    pub right: bool,
    /// What it moved, in points of all the crowds together.
    pub points: i16,
}

codec!(Said { question, choice, right, points });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Debate {
    pub day: Date,
    pub questions: Vec<u8>,
    /// How well each candidate is doing, in tenths, after each question. The first line is before the first one.
    pub line: Vec<Vec<i16>>,
    pub said: Vec<Said>,
    pub calm: i16,
    pub done: bool,
}

codec!(Debate { day, questions, line, said, calm, done });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Campaign {
    pub race: u32,
    pub since: Date,
    pub tone: u8,
    pub color: u8,
    pub slogan: String,
    pub vice: Option<Name>,
    /// By role. Who can be hired for one of them is in `names`.
    pub team: Vec<Option<PersonId>>,
    pub names: Vec<Name>,
    pub promises: Vec<u8>,
    /// How the money of each week is divided among the channels, in hundredths.
    pub split: [u8; 4],
    pub cash: i64,
    /// From the party, from people, from allies and from companies.
    pub raised: [i64; 4],
    pub spent: i64,
    pub limit: i64,
    /// Money the law does not allow and nobody found yet.
    pub hidden: i64,
    pub fined: i64,
    pub offers: Vec<Offer>,
    pub agenda: Vec<Stop>,
    pub auto: bool,
    pub tired: i16,
    /// How much effort each region of the country gets, from 0 to 3.
    pub effort: Vec<u8>,
    pub push: [i16; CROWDS],
    pub local: Vec<i16>,
    pub debates: Vec<Debate>,
    pub contested: Option<bool>,
}

codec!(Campaign {
    race,
    since,
    tone,
    color,
    slogan,
    vice,
    team,
    names,
    promises,
    split,
    cash,
    raised,
    spent,
    limit,
    hidden,
    fined,
    offers,
    agenda,
    auto,
    tired,
    effort,
    push,
    local,
    debates,
    contested
});

/// Between the vote and the first day (ELE-11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    pub race: u32,
    pub seat: u8,
    pub starts: Date,
    pub leaves: Option<PersonId>,
    pub names: Vec<Name>,
    pub picks: Vec<Name>,
    /// Numbers of laws, the first one first.
    pub first: Vec<u16>,
    /// How much who leaves helps, in thousandths.
    pub helps: i16,
    pub asked: u8,
}

codec!(Transition { race, seat, starts, leaves, names, picks, first, helps, asked });

/// A party on its way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Founding {
    pub name: String,
    pub short: String,
    pub motto: String,
    pub symbol: u8,
    pub color: u8,
    pub economy: u8,
    pub customs: u8,
    /// Promises of the rules that the party stands for.
    pub flags: Vec<u8>,
    /// Money for the streets each month, in cents.
    pub monthly: i64,
    pub signed: i64,
    pub needed: i64,
    pub since: Date,
}

codec!(Founding { name, short, motto, symbol, color, economy, customs, flags, monthly, signed, needed, since });

/// Somebody asks and the player answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Press {
    pub day: Date,
    pub questions: Vec<u8>,
    pub said: Vec<Said>,
    pub tension: i16,
    pub done: bool,
}

codec!(Press { day, questions, said, tension, done });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Career {
    pub person: PersonId,
    pub home: MunicipalityId,
    /// How many know them in each region of their country and in their town, in thousandths.
    pub regions: Vec<i16>,
    pub town: i16,
    /// What each crowd thinks of them, in points.
    pub opinion: [i16; CROWDS],
    pub party: Option<u8>,
    pub leads: bool,
    /// How much of the party follows them, in thousandths.
    pub hold: i16,
    pub joined: Date,
    /// What is left to act this month, out of 100 000.
    pub strength: i64,
    /// Their own money, in cents.
    pub savings: i64,
    pub held: Vec<Held>,
    pub falls: Vec<Fall>,
    /// Why they are leaving an office today, when it is because they want. A `FallKind`.
    pub left: Option<u8>,
    /// The office they had yesterday.
    pub serving: Option<(u8, Place)>,
    /// How known the office thought they were, to bring here what it changed.
    pub synced: i64,
    pub campaign: Option<Campaign>,
    pub transition: Option<Transition>,
    /// Laws promised for the first days in office, and until when.
    pub promised: Vec<u16>,
    pub judged: Option<Date>,
    pub founding: Option<Founding>,
    /// The party they founded, once it has its papers.
    pub founded: Option<Founding>,
    pub press: Option<Press>,
    pub journalists: Vec<PersonId>,
    /// Until when a court or a parliament does not let them run.
    pub barred: Option<Date>,
    /// How many times they took money for a campaign that nobody may give.
    pub hidden: u32,
}

codec!(Career {
    person,
    home,
    regions,
    town,
    opinion,
    party,
    leads,
    hold,
    joined,
    strength,
    savings,
    held,
    falls,
    left,
    serving,
    synced,
    campaign,
    transition,
    promised,
    judged,
    founding,
    founded,
    press,
    journalists,
    barred,
    hidden
});

impl Career {
    pub fn new(geography: &Geography, person: PersonId, home: MunicipalityId, today: Date, seat: Option<Seat>) -> Self {
        let country = geography.country_of(home);
        let regions = geography.regions_of(country);
        let own = geography.municipalities.regions[home.index()].index() - regions.start;
        // The country, the region and the town of who begins with an office.
        let (all, region, town) = match seat {
            Some(Seat::Head) => (640, 700, 820),
            Some(Seat::Governor) => (190, 640, 760),
            Some(Seat::Senator) => (170, 520, 640),
            Some(Seat::Legislator) => (90, 340, 560),
            Some(Seat::Assembly) => (30, 290, 520),
            Some(Seat::Mayor) => (25, 230, 640),
            Some(Seat::Councillor) => (5, 60, 330),
            None => (0, 15, 90),
        };
        let mut known = vec![all; regions.len()];
        known[own] = region;
        Self {
            person,
            home,
            regions: known,
            town,
            opinion: [0; CROWDS],
            party: None,
            leads: false,
            hold: 80,
            joined: today,
            strength: 60_000,
            savings: 0,
            held: Vec::new(),
            falls: Vec::new(),
            left: None,
            serving: None,
            synced: 0,
            campaign: None,
            transition: None,
            promised: Vec::new(),
            judged: None,
            founding: None,
            founded: None,
            press: None,
            journalists: Vec::new(),
            barred: None,
            hidden: 0,
        }
    }

    pub fn country(&self, geography: &Geography) -> sp_core::CountryId {
        geography.country_of(self.home)
    }

    /// The position of a region inside the country.
    pub fn region_at(&self, geography: &Geography, region: RegionId) -> Option<usize> {
        let regions = geography.regions_of(self.country(geography));
        regions.contains(&region.index()).then(|| region.index() - regions.start)
    }

    /// How many know them in a place, in thousandths. `weights` has the people of each region.
    pub fn known(&self, geography: &Geography, place: Place, weights: &[u64]) -> i64 {
        match place {
            Place::Region(id) => self.region_at(geography, id).map_or(0, |at| self.regions[at].into()),
            Place::Municipality(id) if id == self.home => self.town.into(),
            Place::Municipality(id) => self
                .region_at(geography, geography.municipalities.regions[id.index()])
                .map_or(0, |at| self.regions[at].into()),
            _ => {
                let all: u64 = weights.iter().sum::<u64>().max(1);
                let sum: u64 = self.regions.iter().zip(weights).map(|(&known, &people)| known as u64 * people).sum();
                (sum / all) as i64
            }
        }
    }

    /// More people know them in a place, or fewer. A large place knows everybody of the small ones inside it a little.
    pub fn show(&mut self, geography: &Geography, place: Place, points: i64) {
        let more = |now: &mut i16, points: i64| {
            // Who is known by almost everybody is hard to know better.
            let points = if points > 0 { (points * (1_050 - i64::from(*now)) / 700).max(1) } else { points };
            *now = (i64::from(*now) + points).clamp(0, 1000) as i16;
        };
        match place {
            Place::Region(id) => {
                if let Some(at) = self.region_at(geography, id) {
                    more(&mut self.regions[at], points);
                }
                if geography.municipalities.regions[self.home.index()] == id {
                    more(&mut self.town, points / 2);
                }
            }
            Place::Municipality(id) => {
                if id == self.home {
                    more(&mut self.town, points);
                }
                if let Some(at) = self.region_at(geography, geography.municipalities.regions[id.index()]) {
                    more(&mut self.regions[at], points / 5);
                }
            }
            _ => {
                self.regions.iter_mut().for_each(|now| more(now, points));
                more(&mut self.town, points / 2);
            }
        }
    }

    pub fn hold_office(&mut self, seat: u8, place: Place, today: Date, votes: u64) {
        self.held.push(Held { seat, place, from: today, to: None, votes, won: true });
    }

    /// The last office of a kind ends today.
    pub fn close(&mut self, seat: u8, today: Date) {
        if let Some(held) = self.held.iter_mut().rev().find(|held| held.seat == seat && held.won && held.to.is_none()) {
            held.to = Some(today);
        }
    }

    pub fn think(&mut self, points: &[i64; CROWDS]) {
        for (now, &points) in self.opinion.iter_mut().zip(points) {
            *now = (i64::from(*now) + points).clamp(-70, 70) as i16;
        }
    }

    pub fn fits(&self, geography: &Geography, people: usize, parties: usize, next: EventId) -> bool {
        let rules = election_rules();
        let regions = geography.regions_of(self.country(geography)).len();
        let person = |one: &PersonId| one.index() < people;
        let names = |list: &[Name]| list.iter().all(|one| person(&one.person));
        let text = |text: &str, most: usize| text.chars().count() <= most && !text.chars().any(char::is_control);
        let party = |one: &Founding| {
            text(&one.name, 40) && text(&one.short, 6) && text(&one.motto, 60) && one.flags.len() <= 3 && one.needed > 0
        };
        person(&self.person)
            && self.home.index() < geography.municipalities.names.len()
            && self.regions.len() == regions
            && self.regions.iter().chain([&self.town, &self.hold]).all(|known| (0..=1000).contains(known))
            && self.opinion.iter().all(|points| points.abs() <= 100)
            && self.party.is_none_or(|at| usize::from(at) < parties)
            && (0..=100_000).contains(&self.strength)
            && self.held.iter().all(|one| Seat::from_code(one.seat).is_some() || one.seat >= LEADS_PARTY)
            && self.falls.iter().all(|fall| fall.event < next && fall.kind <= FallKind::Convicted as u8)
            && self.founding.iter().chain(&self.founded).all(party)
            && self.journalists.iter().all(person)
            && self.press.as_ref().is_none_or(|press| {
                press.questions.iter().all(|&number| rules.question(number).is_some())
                    && press.said.len() <= press.questions.len()
            })
            && self.transition.as_ref().is_none_or(|one| names(&one.names) && names(&one.picks) && one.first.len() <= 3)
            && self.campaign.as_ref().is_none_or(|one| {
                text(&one.slogan, 60)
                    && usize::from(one.tone) < rules.campaign.tones.len()
                    && one.team.len() == rules.campaign.roles.len()
                    && one.team.iter().flatten().all(person)
                    && names(&one.names)
                    && one.vice.as_ref().is_none_or(|vice| person(&vice.person))
                    && one.promises.iter().all(|&at| usize::from(at) < rules.campaign.promises.len())
                    && one.split.iter().map(|&part| u32::from(part)).sum::<u32>() == 100
                    && one.effort.len() == regions
                    && one.local.len() == regions
                    && one.agenda.iter().all(|stop| usize::from(stop.kind) < rules.campaign.stops.len())
                    && one.debates.iter().all(|debate| {
                        debate.questions.iter().all(|&number| rules.question(number).is_some())
                            && debate.line.len() == debate.said.len() + 1
                    })
            })
    }
}
