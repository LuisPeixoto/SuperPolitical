//! The rules of a country, and what happens when somebody changes them. A constitution is twelve articles; how a country is governed is only the name of
//! what they say together. It can be changed with votes, with the street or with tanks, and each way leaves who paid for it.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, Place, Topic, codec, toward};
use sp_government::act::Me;
use sp_government::{Governments, Refusal, Scene};

/// The articles, with how many texts each one can have.
pub const ARTICLES: [(&str, u8); 12] = [
    ("head", 5),
    ("term", 4),
    ("again", 3),
    ("parliament", 3),
    ("courts", 3),
    ("press", 3),
    ("federation", 3),
    ("army", 3),
    ("faith", 3),
    ("vote", 3),
    ("parties", 3),
    ("property", 3),
];
mod article {
    pub const HEAD: usize = 0;
    pub const TERM: usize = 1;
    pub const PARLIAMENT: usize = 3;
    pub const COURTS: usize = 4;
    pub const PRESS: usize = 5;
    pub const FEDERATION: usize = 6;
    pub const ARMY: usize = 7;
    pub const FAITH: usize = 8;
    pub const VOTE: usize = 9;
    pub const PARTIES: usize = 10;
}

/// Who holds up a government that nobody voted for, and who can bring any government down.
pub const PILLARS: [&str; 7] = ["barracks", "party", "money", "press", "courts", "street", "abroad"];
const BARRACKS: usize = 0;
const PARTY: usize = 1;
const PRESS: usize = 3;
const COURTS: usize = 4;
const STREET: usize = 5;

/// How a country can be governed.
pub const FORMS: [&str; 9] =
    ["presidential", "mixed", "parliamentary", "crown", "absolute", "party", "junta", "faith", "councils"];
pub mod form {
    pub const PRESIDENTIAL: u8 = 0;
    pub const MIXED: u8 = 1;
    pub const PARLIAMENTARY: u8 = 2;
    pub const CROWN: u8 = 3;
    pub const ABSOLUTE: u8 = 4;
    pub const ONE_PARTY: u8 = 5;
    pub const JUNTA: u8 = 6;
    pub const FAITH: u8 = 7;
    pub const COUNCILS: u8 = 8;
}

/// The ways to change the rules.
pub mod way {
    /// Three fifths of the parliament, one article at a time.
    pub const AMENDMENT: u8 = 0;
    pub const CONVENTION: u8 = 1;
    pub const PLEBISCITE: u8 = 2;
    pub const REVOLUTION: u8 = 3;
    pub const COUP: u8 = 4;
    pub const COUNT: u8 = 5;
}

/// Whoever wears a crown, and whoever waits for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crown {
    pub since: Date,
    /// How old the heir is on the day the crown began. Below eighteen, somebody else rules in their name.
    pub heir: u8,
    /// How much people like to have a crown, out of 100.
    pub love: i16,
}

codec!(Crown { since, heir, love });

/// A change on its way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub way: u8,
    pub articles: Vec<(u8, u8)>,
    pub since: Date,
    pub due: Date,
    /// How much of it the other side already knows, for what is done in the dark.
    pub known: i16,
}

codec!(Change { way, articles, since, due, known });

/// A region that does not feel at home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaving {
    pub region: u32,
    /// Out of 100, how many would leave.
    pub wish: i16,
    /// 0 as the others, 1 decides more alone, 2 voted and lost, 3 is held by who wants to leave.
    pub state: u8,
}

codec!(Leaving { region, wish, state });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charter {
    pub articles: Vec<u8>,
    pub since: Date,
    /// How much each pillar holds up who governs, out of 100.
    pub pillars: Vec<i16>,
    pub change: Option<Change>,
    pub crown: Option<Crown>,
    /// People in prison or abroad for what they said, and how organized the ones who stayed are.
    pub silenced: i32,
    pub resistance: i16,
    /// Somebody was chosen to come after.
    pub heir: bool,
    pub leaving: Vec<Leaving>,
}

codec!(Charter { articles, since, pillars, change, crown, silenced, resistance, heir, leaving });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Regimes {
    pub charters: Vec<Charter>,
}

codec!(Regimes { charters });

/// What the world has to do because the rules changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    /// Votes stop, or come back: 0 votes, 1 no vote and 2 a junta.
    Regime(CountryId, u8, EventId),
    /// The player takes the country without an election.
    Take(CountryId, EventId),
    /// The player loses what they had, and goes to prison or runs.
    Lose(EventId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "regime", rename_all = "camelCase", deny_unknown_fields)]
pub enum Order {
    /// Begins to change the rules.
    Change { way: u8, articles: Vec<(u8, u8)> },
    /// Stops it before it is too late.
    Desist,
    /// Wins somebody who holds up a government.
    Pillar { pillar: u8 },
    /// 0 silences the press, 1 sends away who protests, 2 opens the prisons, 3 names who comes after and 4 calls an election.
    Rule { how: u8 },
    /// 0 lets a region decide more, 1 lets it vote and 2 sends the army.
    Region { region: u32, how: u8 },
    /// Marries the crown to somebody the people like, or gives it to the heir.
    Crown { how: u8 },
}

impl Charter {
    /// The name of what the articles say together.
    pub fn form(&self) -> u8 {
        let of = |at: usize| self.articles[at];
        if of(article::ARMY) == 2 {
            form::JUNTA
        } else if of(article::FAITH) == 2 {
            form::FAITH
        } else if of(article::PARTIES) == 2 {
            form::ONE_PARTY
        } else if of(article::HEAD) == 3 {
            if of(article::PARLIAMENT) == 2 || of(article::VOTE) == 2 { form::ABSOLUTE } else { form::CROWN }
        } else {
            [form::PRESIDENTIAL, form::PARLIAMENTARY, form::MIXED, form::CROWN, form::COUNCILS]
                [usize::from(of(article::HEAD))]
        }
    }

    /// Whether people still choose who governs.
    pub fn votes(&self) -> bool {
        !matches!(self.form(), form::ABSOLUTE | form::ONE_PARTY | form::JUNTA | form::FAITH)
            && self.articles[article::VOTE] < 2
    }

    /// How likely a change is to arrive, from 0 to 100, by who holds it up.
    pub fn hope(&self, way: u8, articles: usize, approval: i64) -> i64 {
        let of = |at: usize| i64::from(self.pillars[at]);
        let many = articles as i64 * 4;
        let hope = match way {
            way::AMENDMENT => of(PARTY) * 7 / 10 + of(COURTS) / 5 + approval / 20 - many * 2,
            way::CONVENTION => of(PARTY) * 4 / 10 + of(PRESS) / 5 + approval * 5 / 10 - many / 2 - 8,
            way::PLEBISCITE => approval + of(PRESS) / 5 - 14 - many,
            way::REVOLUTION => of(STREET) * 9 / 10 + (50 - approval) / 2 + of(BARRACKS) / 4 - 12,
            _ => of(BARRACKS) * 8 / 10 + of(PRESS) / 8 + of(2) / 8 + of(6) / 10 - of(COURTS) / 10 - 14,
        };
        hope.clamp(2, 97)
    }

    fn fits(&self, regions: usize, today: Date) -> bool {
        let right = |&(at, text): &(u8, u8)| ARTICLES.get(usize::from(at)).is_some_and(|(_, texts)| text < *texts);
        self.articles.len() == ARTICLES.len()
            && self.articles.iter().enumerate().all(|(at, &text)| right(&(at as u8, text)))
            && self.since <= today
            && self.pillars.len() == PILLARS.len()
            && self.pillars.iter().all(|by| (0..=100).contains(by))
            && self.change.as_ref().is_none_or(|one| {
                one.way < way::COUNT && one.articles.iter().all(right) && (0..=100).contains(&one.known)
            })
            && (0..=100).contains(&self.resistance)
            && self.silenced >= 0
            && self.leaving.len() <= 6
            && self
                .leaving
                .iter()
                .all(|one| (one.region as usize) < regions && one.state <= 3 && (0..=100).contains(&one.wish))
    }
}

/// The days each way takes, and what it asks of who begins it.
const DAYS: [i32; way::COUNT as usize] = [90, 320, 75, 40, 120];
const PRICE: [i64; way::COUNT as usize] = [14, 26, 18, 30, 24];

impl Regimes {
    fn begin(&mut self, scene: &Scene<'_>, regime: &impl Fn(CountryId) -> u8) {
        self.charters = scene
            .geography
            .country_ids()
            .map(|country| {
                let offices = &scene.geography.country(country).offices;
                let votes = offices.head.vote.is_some();
                let house = offices.legislature.vote.is_some();
                let mut random = scene.random(stream::REGIMES, country.0);
                let mut articles = vec![0_u8; ARTICLES.len()];
                // Who chooses the head says most of it: the people, the parliament, or nobody.
                articles[article::HEAD] = if votes {
                    0
                } else if house {
                    1
                } else {
                    3
                };
                articles[article::TERM] = if votes || house { random.below(2) as u8 } else { 3 };
                articles[article::FEDERATION] = u8::from(scene.geography.regions_of(country).len() > 12);
                match regime(country) {
                    1 => {
                        (articles[article::PARLIAMENT], articles[article::COURTS], articles[article::PRESS]) =
                            (2, 1, 2);
                        articles[article::VOTE] = 2;
                        if random.chance(1, 2) {
                            articles[article::PARTIES] = 2;
                            articles[article::HEAD] = 0;
                        }
                    }
                    2 => (articles[article::ARMY], articles[article::PARLIAMENT], articles[article::PRESS]) = (2, 2, 2),
                    _ => {}
                }
                let firm = i64::from(random.below(24));
                let mut charter = Charter {
                    articles,
                    since: scene.day,
                    pillars: [46, 52, 48, 44, 56, 46, 52].map(|at: i64| (at + firm - 12) as i16).to_vec(),
                    change: None,
                    crown: None,
                    silenced: 0,
                    resistance: 0,
                    heir: false,
                    leaving: restless(scene, country, &mut random),
                };
                if matches!(charter.form(), form::CROWN | form::ABSOLUTE) {
                    charter.crown = Some(Crown { since: scene.day, heir: 8 + random.below(34) as u8, love: 58 });
                }
                charter
            })
            .collect();
    }

    /// A month of every country: who holds it up, what is on its way and who wants to leave.
    pub fn month(
        &mut self,
        governments: &mut Governments,
        scene: &mut Scene<'_>,
        regime: &impl Fn(CountryId) -> u8,
    ) -> Vec<Duty> {
        if self.charters.len() != scene.geography.countries.len() {
            self.begin(scene, regime);
        }
        let mut duties = Vec::new();
        for country in scene.geography.country_ids() {
            if !scene.economy.nations[country.index()].active {
                continue;
            }
            self.hold(scene, country);
            // A coup that nobody asked the player about also writes its own rules.
            let charter = &mut self.charters[country.index()];
            if regime(country) == 2 && charter.form() != form::JUNTA && charter.change.is_none() {
                (
                    charter.articles[article::ARMY],
                    charter.articles[article::PARLIAMENT],
                    charter.articles[article::PRESS],
                ) = (2, 2, 2);
                charter.since = scene.day;
            } else if regime(country) == 0 && charter.form() == form::JUNTA {
                (
                    charter.articles[article::ARMY],
                    charter.articles[article::PARLIAMENT],
                    charter.articles[article::PRESS],
                ) = (0, 0, 0);
                charter.since = scene.day;
            }
            self.leave(governments, scene, country);
            duties.extend(self.arrive(governments, scene, country));
        }
        duties
    }

    fn hold(&mut self, scene: &Scene<'_>, country: CountryId) {
        let approval = scene.society.climates[country.index()].approval * 100 / ONE;
        let charter = &mut self.charters[country.index()];
        let free = charter.votes();
        let mut random = scene.random(stream::REGIMES, country.0 | 1 << 24);
        for (at, pillar) in charter.pillars.iter_mut().enumerate() {
            let goal = match at {
                STREET => approval,
                PRESS if charter.articles[article::PRESS] == 2 => 78,
                COURTS if charter.articles[article::COURTS] == 2 => 82,
                BARRACKS if !free => 62 - i64::from(charter.resistance) / 3,
                _ => 40 + approval / 4,
            };
            *pillar = (toward(i64::from(*pillar), goal, 9) + i64::from(random.below(5)) - 2).clamp(0, 100) as i16;
        }
        if free {
            charter.resistance = toward(charter.resistance.into(), 0, 8) as i16;
        } else {
            // Silence is not peace. Each one who is taken leaves somebody who remembers.
            let goal = 34 + i64::from(charter.silenced).min(4_000) / 90 - approval / 3;
            charter.resistance = toward(charter.resistance.into(), goal.clamp(0, 100), 12) as i16;
        }
        if let Some(crown) = &mut charter.crown {
            crown.love = toward(crown.love.into(), 30 + approval / 2, 20) as i16;
        }
    }

    /// Regions that do not feel at home feel it less when somebody listens, and more when somebody shoots.
    fn leave(&mut self, governments: &mut Governments, scene: &mut Scene<'_>, country: CountryId) {
        let approval = scene.society.climates[country.index()].approval * 100 / ONE;
        let charter = &mut self.charters[country.index()];
        let mut risen = None;
        for one in &mut charter.leaving {
            let base = 58 - approval / 2 + if one.state == 1 { -14 } else { 0 };
            one.wish = toward(one.wish.into(), i64::from(one.wish).midpoint(base), 14).clamp(0, 100) as i16;
            if one.wish > 71 && one.state == 0 && risen.is_none() {
                one.state = 3;
                risen = Some(one.region);
            }
        }
        if let Some(region) = risen {
            let cause = scene.memory.of(Some(country), Topic::Government);
            let mut news =
                News::of(EventKind::RegionRose, country).because(Because::Event(cause)).about(Topic::Government);
            news.place = Place::Region(sp_core::RegionId(region));
            scene.write(news);
            for said in &mut governments.nations[country.index()].said {
                *said = (*said - 25).clamp(-1_000, 1_000);
            }
        }
    }

    /// A change that was begun arrives, or breaks on who did not want it.
    fn arrive(&mut self, governments: &mut Governments, scene: &mut Scene<'_>, country: CountryId) -> Vec<Duty> {
        let approval = scene.society.climates[country.index()].approval * 100 / ONE;
        let charter = &mut self.charters[country.index()];
        let Some(change) = charter.change.clone() else { return Vec::new() };
        let dark = change.way == way::COUP || change.way == way::REVOLUTION;
        if dark {
            // What is planned in the dark is heard, sooner or later, by somebody who was not invited.
            let mut random = scene.random(stream::REGIMES, country.0 | 1 << 25);
            let ears = 5 + (100 - i64::from(charter.pillars[COURTS])) / 20 + i64::from(random.below(9));
            if let Some(change) = &mut charter.change {
                change.known = (change.known + ears as i16).min(100);
            }
        }
        if change.due > scene.day {
            return Vec::new();
        }
        let known = i64::from(charter.change.as_ref().map_or(0, |one| one.known));
        let hope = charter.hope(change.way, change.articles.len(), approval) - if dark { known / 3 } else { 0 };
        charter.change = None;
        let me = governments.me.as_ref().map(|me| (me.person, me.place));
        let head = me.is_some_and(|(_, place)| place == Place::Country(country));
        let worked = hope >= 50;
        let cause = scene.memory.of(Some(country), Topic::Government);
        let mut news = News::of(EventKind::CharterDecided, country)
            .because(Because::Event(cause))
            .about(Topic::Government)
            .with(EffectKind::Worked, i64::from(worked))
            .with(EffectKind::Choice, change.way.into());
        if let Some((person, _)) = me {
            news = news.person(person);
        }
        let event = scene.write(news);
        let charter = &mut self.charters[country.index()];
        if !worked {
            charter.pillars[PARTY] = (charter.pillars[PARTY] - 12).max(0);
            charter.pillars[BARRACKS] = (charter.pillars[BARRACKS] - if dark { 20 } else { 0 }).max(0);
            // Who loses with votes tries again. Who loses with tanks does not come back to the office.
            return if dark { vec![Duty::Lose(event)] } else { Vec::new() };
        }
        let before = charter.votes();
        for (at, text) in change.articles {
            charter.articles[usize::from(at)] = text;
        }
        if change.way == way::COUP {
            (charter.articles[article::ARMY], charter.articles[article::PARLIAMENT]) = (2, 2);
        }
        charter.since = scene.day;
        let crowned = matches!(charter.form(), form::CROWN | form::ABSOLUTE);
        charter.crown = crowned.then(|| charter.crown.unwrap_or(Crown { since: scene.day, heir: 6, love: 40 }));
        let mut duties = Vec::new();
        if charter.form() == form::JUNTA {
            duties.push(Duty::Regime(country, 2, event));
        } else if before != charter.votes() {
            duties.push(Duty::Regime(country, u8::from(before), event));
        }
        if dark && !head {
            duties.push(Duty::Take(country, event));
        }
        duties
    }

    pub fn act(
        &mut self,
        governments: &mut Governments,
        scene: &mut Scene<'_>,
        order: &Order,
    ) -> Result<EventId, Refusal> {
        let me = governments.me.clone().ok_or(Refusal::NoOffice)?;
        let country = me.country(scene.geography);
        let head = me.place == Place::Country(country) && me.governs(scene.rules);
        let charter = self.charters.get(country.index()).ok_or(Refusal::NotNow)?;
        let (price, amount) = match order {
            Order::Change { way, articles } => {
                if *way >= way::COUNT || articles.is_empty() || articles.len() > ARTICLES.len() {
                    return Err(Refusal::OutOfLimits);
                }
                let right =
                    |&(at, text): &(u8, u8)| ARTICLES.get(usize::from(at)).is_some_and(|(_, texts)| text < *texts);
                if !articles.iter().all(right)
                    || articles.iter().all(|&(at, text)| charter.articles[usize::from(at)] == text)
                {
                    return Err(Refusal::OutOfLimits);
                }
                // One article at a time is what the parliament swallows.
                if *way == way::AMENDMENT && articles.len() > 1 {
                    return Err(Refusal::WrongKind);
                }
                if charter.change.is_some() {
                    return Err(Refusal::Already);
                }
                if !head && !matches!(*way, way::COUP | way::REVOLUTION) {
                    return Err(Refusal::NotYourPower);
                }
                (PRICE[usize::from(*way)], i64::from(*way))
            }
            Order::Desist => {
                charter.change.as_ref().ok_or(Refusal::Gone)?;
                (0, 10)
            }
            Order::Pillar { pillar } if usize::from(*pillar) < PILLARS.len() => (6, 20 + i64::from(*pillar)),
            Order::Rule { how } if *how < 5 => {
                if !head || (charter.votes() && *how != 0) {
                    return Err(Refusal::NotYourPower);
                }
                ([5, 6, 4, 8, 4][usize::from(*how)], 30 + i64::from(*how))
            }
            Order::Region { region, how } if *how < 3 => {
                if !head {
                    return Err(Refusal::NotYourPower);
                }
                let one = charter.leaving.iter().find(|one| one.region == *region).ok_or(Refusal::Gone)?;
                if one.state == 1 && *how == 0 {
                    return Err(Refusal::Already);
                }
                ([8, 12, 9][usize::from(*how)], 40 + i64::from(*how))
            }
            Order::Crown { how } if *how < 2 => {
                charter.crown.ok_or(Refusal::Gone)?;
                if !head {
                    return Err(Refusal::NotYourPower);
                }
                ([5, 7][usize::from(*how)], 50 + i64::from(*how))
            }
            _ => return Err(Refusal::OutOfLimits),
        };
        spend(governments, price)?;
        let day = scene.day;
        let charter = &mut self.charters[country.index()];
        match order {
            Order::Change { way, articles } => {
                let due = day.plus_days(DAYS[usize::from(*way)]);
                charter.change = Some(Change { way: *way, articles: articles.clone(), since: day, due, known: 0 });
            }
            Order::Desist => charter.change = None,
            Order::Pillar { pillar } => {
                let at = usize::from(*pillar);
                charter.pillars[at] = (charter.pillars[at] + 13).min(100);
                // What is given to one is seen by another.
                let other = [STREET, COURTS, STREET, 2, PARTY, 2, BARRACKS][at];
                charter.pillars[other] = (charter.pillars[other] - 4).max(0);
            }
            Order::Rule { how: 0 } => {
                charter.articles[article::PRESS] = 2;
                charter.pillars[PRESS] = 78;
                charter.pillars[6] = (charter.pillars[6] - 14).max(0);
                charter.silenced += 60;
            }
            Order::Rule { how: 1 } => {
                charter.silenced += 900;
                charter.resistance = (charter.resistance - 14).max(0);
                charter.pillars[6] = (charter.pillars[6] - 18).max(0);
            }
            Order::Rule { how: 2 } => {
                charter.silenced = 0;
                charter.resistance = (charter.resistance / 2).max(0);
                charter.pillars[STREET] = (charter.pillars[STREET] + 14).min(100);
                charter.pillars[BARRACKS] = (charter.pillars[BARRACKS] - 9).max(0);
            }
            Order::Rule { how: 3 } => {
                charter.heir = true;
                charter.pillars[PARTY] = (charter.pillars[PARTY] - 10).max(0);
            }
            Order::Rule { .. } => {
                (
                    charter.articles[article::ARMY],
                    charter.articles[article::VOTE],
                    charter.articles[article::PARLIAMENT],
                ) = (0, 0, 0);
                (charter.articles[article::PARTIES], charter.articles[article::FAITH]) = (0, 0);
                charter.since = day;
            }
            Order::Region { region, how } => {
                if let Some(one) = charter.leaving.iter_mut().find(|one| one.region == *region) {
                    match how {
                        0 => (one.state, one.wish) = (1, (one.wish - 18).max(0)),
                        // They vote, and people who are asked are less angry, whatever the answer is.
                        1 => {
                            (one.state, one.wish) =
                                if one.wish > 52 { (3, one.wish) } else { (2, (one.wish - 24).max(0)) }
                        }
                        _ => (one.state, one.wish) = (0, (one.wish + 6).min(68)),
                    }
                }
                if *how == 2 {
                    charter.pillars[6] = (charter.pillars[6] - 10).max(0);
                    charter.silenced += 240;
                }
            }
            Order::Crown { how } => {
                if let Some(crown) = &mut charter.crown {
                    crown.love = (crown.love + if *how == 0 { 18 } else { 9 }).min(100);
                    if *how == 1 {
                        (crown.since, crown.heir) = (day, 2);
                    }
                }
            }
        }
        Ok(decided(scene, &me, country, amount))
    }

    pub fn fits(&self, countries: usize, regions: usize, today: Date) -> bool {
        (self.charters.is_empty() || self.charters.len() == countries)
            && self.charters.iter().all(|one| one.fits(regions, today))
    }
}

/// The regions that may want to leave: large, far from who governs, and few.
fn restless(scene: &Scene<'_>, country: CountryId, random: &mut sp_core::Random) -> Vec<Leaving> {
    let regions = scene.geography.regions_of(country);
    if regions.len() < 4 {
        return Vec::new();
    }
    let first = regions.start;
    let many = regions.len() as u32;
    let mut chosen: Vec<u32> = (0..3.min(many / 4 + 1)).map(|_| first as u32 + random.below(many)).collect();
    chosen.sort_unstable();
    chosen.dedup();
    chosen.into_iter().map(|region| Leaving { region, wish: 12 + random.below(30) as i16, state: 0 }).collect()
}

fn spend(governments: &mut Governments, points: i64) -> Result<(), Refusal> {
    let me = governments.me.as_mut().ok_or(Refusal::NoOffice)?;
    if me.capital < points * 1_000 {
        return Err(Refusal::NoCapital);
    }
    me.capital -= points * 1_000;
    Ok(())
}

fn decided(scene: &mut Scene<'_>, me: &Me, country: CountryId, amount: i64) -> EventId {
    let cause = scene.memory.of(Some(country), Topic::Government);
    let mut news = News::of(EventKind::RegimeOrder, country)
        .because(Because::Event(cause))
        .person(me.person)
        .with(EffectKind::Choice, amount);
    news.place = me.place;
    scene.write(news)
}
