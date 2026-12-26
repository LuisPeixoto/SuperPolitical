//! What the player buys, sells, builds and negotiates.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, EffectKind, EventId, EventKind, MunicipalityId, News, ONE, PersonId, Place, Topic, part, ratio,
    scale,
};
use sp_government::Refusal;
use sp_institutions::acts::{self, NO_BODY};
use sp_institutions::{Hands, Institutions};
use sp_lives::work::{Job, Post, employer};

use crate::Markets;
use crate::firm::{Branch, Partner, dial, first_capacity};
use crate::portfolio::{Position, asset};
use crate::posting::{Mission, Posting, chance};
use crate::rules::market_rules;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "venture", rename_all = "camelCase", deny_unknown_fields)]
pub enum Venture {
    /// Puts some money in something, in cents.
    Buy {
        kind: u8,
        which: u32,
        money: i64,
    },
    /// Sells a part of what is owned, in thousandths.
    Sell {
        kind: u8,
        which: u32,
        part: i64,
    },
    /// Somebody else decides, and does not say what. It avoids a conflict of interests.
    Blind {
        on: bool,
    },
    Open {
        name: String,
        sector: u8,
    },
    /// Price, pay, use of the capacity and advertising.
    Dial {
        which: u8,
        value: i64,
    },
    Branch {
        town: u32,
    },
    /// Puts money of the company in more capacity.
    Grow,
    /// Somebody buys a part of the company.
    Investor,
    /// Buys the part of a partner back.
    BuyOut {
        person: u32,
    },
    Close,
    Borrow {
        money: i64,
    },
    Repay {
        money: i64,
    },
    /// Takes what appeared, or lets it go.
    Chance {
        number: u32,
        take: bool,
    },
    /// Asks for a post in another country.
    Post {
        country: u32,
    },
    Mission {
        kind: u8,
    },
    /// 0 talks to who leads the central bank, 1 criticizes in public and 2 asks to sell reserves.
    Banker {
        how: u8,
    },
}

impl Venture {
    pub fn price(&self) -> i64 {
        match self {
            Self::Banker { how: 1 } => 6,
            Self::Banker { .. } => 4,
            Self::Post { .. } | Self::Open { .. } => 5,
            _ => 0,
        }
    }
}

/// How many cents of the money of a country a person can lose without thinking.
const LEAST: i64 = 100;

impl Markets {
    pub fn act(
        &mut self,
        institutions: &mut Institutions,
        hands: &mut Hands<'_, '_>,
        venture: &Venture,
    ) -> Result<EventId, Refusal> {
        let career = hands.elections.career.as_ref().ok_or(Refusal::NoOffice)?;
        let (me, home_town, strength, savings) = (career.person, career.home, career.strength, career.savings);
        if hands.lives.waiting || !hands.scene.people.is_alive(me) {
            return Err(Refusal::Gone);
        }
        if strength < venture.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let home = hands.scene.geography.country_of(home_town);
        let origin = hands.scene.people.origin(me);
        let governs = hands.governments.is_mine(home);
        let event = match venture {
            Venture::Buy { kind, which, money } => {
                if self.blind {
                    return Err(Refusal::NotYourPower);
                }
                if *money < LEAST || *money > savings {
                    return Err(Refusal::NoMoney);
                }
                let price = self.price_of(hands, home, *kind, *which).ok_or(Refusal::Gone)?;
                let units = ratio(*money, price);
                self.pay(hands, -money);
                match self.positions.iter_mut().find(|one| (one.kind, one.which) == (*kind, *which)) {
                    Some(one) => (one.units, one.paid) = (one.units + units, one.paid + money),
                    None => self.positions.push(Position { kind: *kind, which: *which, units, paid: *money }),
                }
                if *kind == asset::SHARE && governs {
                    // Who makes the rules and buys what they change leaves a trail.
                    institutions.next += 1;
                    let mut act = acts::commit(hands, institutions.next, home, me, 10, NO_BODY, origin);
                    (act.company, act.amount) = (Some(*which), *money);
                    institutions.acts.push(act);
                }
                self.told(hands, home, origin, *kind, *money, true)
            }
            Venture::Sell { kind, which, part: share } => {
                if self.blind {
                    return Err(Refusal::NotYourPower);
                }
                if !(1..=1000).contains(share) {
                    return Err(Refusal::OutOfLimits);
                }
                let price = self.price_of(hands, home, *kind, *which).ok_or(Refusal::Gone)?;
                let at = self
                    .positions
                    .iter()
                    .position(|one| (one.kind, one.which) == (*kind, *which))
                    .ok_or(Refusal::Gone)?;
                let one = &mut self.positions[at];
                let units = scale(one.units, *share, 1000);
                let money = scale(units, price, ONE);
                one.paid -= scale(one.paid, *share, 1000);
                one.units -= units;
                if *share == 1000 || one.units <= 0 {
                    self.positions.remove(at);
                }
                self.pay(hands, money);
                self.told(hands, home, origin, *kind, money, false)
            }
            Venture::Blind { on } => {
                if self.blind == *on {
                    return Err(Refusal::Already);
                }
                self.blind = *on;
                origin
            }
            Venture::Open { name, sector } => {
                if self.firm.is_some() {
                    return Err(Refusal::Already);
                }
                if governs {
                    return Err(Refusal::NotNow);
                }
                let name = name.trim();
                if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) || *sector > 7 {
                    return Err(Refusal::OutOfLimits);
                }
                let cost = first_capacity(hands, home_town, 1) / 13;
                if savings < cost {
                    return Err(Refusal::NoMoney);
                }
                self.pay(hands, -cost);
                let event = self.found(hands, (name.to_owned(), *sector, home_town), 1, origin);
                self.work_for_it(hands, event);
                event
            }
            Venture::Dial { which, value } => {
                let at = usize::from(*which);
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                if at >= dial::COUNT || !(dial::LEAST[at]..=dial::MOST[at]).contains(value) {
                    return Err(Refusal::OutOfLimits);
                }
                firm.dials[at] = *value;
                origin
            }
            Venture::Branch { town } => {
                let town = MunicipalityId(*town);
                if town.index() >= hands.scene.geography.municipalities.names.len()
                    || !hands.scene.is_lived(hands.scene.geography.country_of(town))
                {
                    return Err(Refusal::Gone);
                }
                let capacity = first_capacity(hands, town, 1);
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                if firm.branches.iter().any(|one| one.town == town) || firm.branches.len() >= 12 {
                    return Err(Refusal::Already);
                }
                let cost = capacity / 5;
                if firm.cash < cost {
                    return Err(Refusal::NoMoney);
                }
                firm.cash -= cost;
                let (own, staff) = (firm.capacity().max(1), firm.staff());
                let staff = scale(staff, capacity, own).max(1);
                firm.branches.push(Branch { town, capacity, staff, since: hands.scene.day });
                self.changed(hands, home, 1)
            }
            Venture::Grow => {
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                let money = firm.cash * 6 / 10;
                if money < firm.capacity() / 80 {
                    return Err(Refusal::NoMoney);
                }
                firm.cash -= money;
                // Three of each four coins become capacity, in the parts that already exist.
                let all = firm.capacity().max(1);
                let more = money * 3;
                for branch in &mut firm.branches {
                    let grows = scale(more, branch.capacity, all);
                    branch.staff += scale(branch.staff, grows, branch.capacity.max(1));
                    branch.capacity += grows;
                }
                origin
            }
            Venture::Investor => {
                let day = hands.scene.day;
                let firm = self.firm.as_ref().ok_or(Refusal::Gone)?;
                if firm.own() <= 300 {
                    return Err(Refusal::OutOfLimits);
                }
                if firm.months.len() < 3 {
                    return Err(Refusal::NotNow);
                }
                let mut random = hands.scene.random(stream::FIRMS, firm.partners.len() as u32 | 1 << 21);
                if i64::from(random.below(100)) > 88 - firm.risk() {
                    return Err(Refusal::NotWanted);
                }
                let share = 120 + i64::from(random.below(100));
                let money = part(firm.value().max(firm.capacity() / 6), share * 1000);
                let person = hands.scene.people.invent(hands.scene.geography, home, (34, 66), day, origin, &mut random);
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                firm.cash += money;
                firm.partners.push(Partner { person, share, mood: 66, since: day });
                self.changed(hands, home, 2)
            }
            Venture::BuyOut { person } => {
                let person = PersonId(*person);
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                let at = firm.partners.iter().position(|one| one.person == person).ok_or(Refusal::Gone)?;
                // Who is happy asks for more.
                let cost = part(firm.value(), firm.partners[at].share * 1000) * (90 + firm.partners[at].mood / 2) / 100;
                if firm.cash < cost {
                    return Err(Refusal::NoMoney);
                }
                firm.cash -= cost;
                firm.partners.remove(at);
                self.changed(hands, home, 2)
            }
            Venture::Close => {
                let firm = self.firm.as_ref().ok_or(Refusal::Gone)?;
                let money = part(firm.value(), firm.own() * 1000);
                let event = self.changed(hands, home, 3);
                self.firm = None;
                self.pay(hands, money);
                self.stop_working(hands);
                event
            }
            Venture::Borrow { money } => {
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                if *money <= 0 || firm.debt + money > firm.capacity() * 4 / 10 {
                    return Err(Refusal::OutOfLimits);
                }
                (firm.debt, firm.cash) = (firm.debt + money, firm.cash + money);
                origin
            }
            Venture::Repay { money } => {
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                if *money <= 0 || *money > firm.cash || *money > firm.debt {
                    return Err(Refusal::NoMoney);
                }
                (firm.debt, firm.cash) = (firm.debt - money, firm.cash - money);
                origin
            }
            Venture::Chance { number, take } => {
                let firm = self.firm.as_mut().ok_or(Refusal::Gone)?;
                let at = firm.chances.iter().position(|one| one.number == *number).ok_or(Refusal::Gone)?;
                let one = firm.chances[at];
                let rule = &market_rules().chances[usize::from(one.kind)];
                if *take && matches!(rule.id.as_str(), "brand" | "machines") && firm.cash < one.value {
                    return Err(Refusal::NoMoney);
                }
                firm.chances.remove(at);
                if *take {
                    match rule.id.as_str() {
                        "brand" => (firm.cash, firm.brand) = (firm.cash - one.value, (firm.brand + 9).min(98)),
                        "machines" => {
                            firm.cash -= one.value;
                            for branch in &mut firm.branches {
                                branch.capacity = branch.capacity * 108 / 100;
                            }
                        }
                        _ => firm.contracts.push((one.value, hands.scene.day.plus_years(1))),
                    }
                    if rule.public && hands.governments.me.is_some() {
                        institutions.next += 1;
                        let mut act = acts::commit(hands, institutions.next, home, me, 9, NO_BODY, origin);
                        act.amount = one.value;
                        institutions.acts.push(act);
                    }
                }
                origin
            }
            Venture::Post { country } => {
                let host = CountryId(*country);
                if host.index() >= hands.scene.geography.countries.len() || host == home || !hands.scene.is_lived(host)
                {
                    return Err(Refusal::Gone);
                }
                if self.posting.as_ref().is_some_and(|one| one.host == host) {
                    return Err(Refusal::Already);
                }
                let work = hands.lives.work.as_ref().ok_or(Refusal::NoOffice)?;
                if work.job.is_none_or(|job| job.post.profession != DIPLOMACY) {
                    return Err(Refusal::NotYourPower);
                }
                self.posting = Some(Posting {
                    host,
                    since: hands.scene.day,
                    mission: None,
                    done: self.posting.as_ref().map_or([0; 2], |one| one.done),
                    event: origin,
                });
                origin
            }
            Venture::Mission { kind } => {
                let rule = market_rules().missions.get(usize::from(*kind)).ok_or(Refusal::Gone)?;
                let host = self.posting.as_ref().ok_or(Refusal::Gone)?.host;
                let chance = chance(hands, home, host, *kind);
                let posting = self.posting.as_mut().ok_or(Refusal::Gone)?;
                if posting.mission.is_some() {
                    return Err(Refusal::Already);
                }
                posting.mission = Some(Mission { kind: *kind, due: hands.scene.day.plus_days(rule.days), chance });
                origin
            }
            Venture::Banker { how } => {
                if !governs {
                    return Err(Refusal::NotYourPower);
                }
                self.press_banker(hands, home, *how, origin)?
            }
        };
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - venture.price() * 1000).max(0);
        }
        Ok(event)
    }

    fn pay(&self, hands: &mut Hands<'_, '_>, money: i64) {
        if let Some(career) = &mut hands.elections.career {
            career.savings = career.savings.saturating_add(money);
        }
    }

    fn told(
        &self,
        hands: &mut Hands<'_, '_>,
        home: CountryId,
        cause: EventId,
        kind: u8,
        money: i64,
        bought: bool,
    ) -> EventId {
        let mut news = News::of(EventKind::AssetTraded, home)
            .because(Because::Event(cause))
            .with(EffectKind::Asset, kind.into())
            .with(EffectKind::Cents, hands.dollars(home, money))
            .with(EffectKind::Worked, i64::from(bought));
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        hands.scene.write(news)
    }

    fn changed(&mut self, hands: &mut Hands<'_, '_>, home: CountryId, what: i64) -> EventId {
        let cause = self.firm.as_ref().map_or(EventId(0), |firm| firm.event);
        let mut news = News::of(EventKind::FirmChanged, home)
            .because(Because::Event(cause))
            .with(EffectKind::Choice, what)
            .with(EffectKind::People, self.firm.as_ref().map_or(0, crate::firm::Firm::staff));
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        let event = hands.scene.write(news);
        if let Some(firm) = &mut self.firm {
            firm.event = event;
        }
        event
    }

    /// Who has a company works in it.
    pub(crate) fn work_for_it(&self, hands: &mut Hands<'_, '_>, event: EventId) {
        let Some(firm) = &self.firm else { return };
        let Some(work) = &mut hands.lives.work else { return };
        let post = Post {
            profession: work.profession,
            level: 2,
            employer: employer::OWN,
            which: 0,
            place: Place::Municipality(firm.branches[0].town),
            pay: 1,
        };
        let day = hands.scene.day;
        work.job = Some(Job { post, since: day, record: 50, raised: day, asked: None, event });
    }

    pub(crate) fn stop_working(&self, hands: &mut Hands<'_, '_>) {
        if let Some(work) = &mut hands.lives.work
            && work.job.is_some_and(|job| job.post.employer == employer::OWN)
        {
            work.job = None;
        }
    }

    /// What the government asks from the central bank. It listens as much as it is not independent, and everybody watches.
    fn press_banker(
        &self,
        hands: &mut Hands<'_, '_>,
        home: CountryId,
        how: u8,
        origin: EventId,
    ) -> Result<EventId, Refusal> {
        let at = usize::from(hands.scene.geography.country(home).currency);
        let skill = hands.home_person().map_or(50, |person| i64::from(hands.scene.traits(person).skills[1]));
        let currency = &mut hands.scene.economy.currencies[at];
        if currency.home != Some(home.0) {
            return Err(Refusal::NotYourPower);
        }
        let deaf = currency.independence;
        match how {
            0 => {
                // A talk moves a quarter of a point, at most.
                let step = part(2_500, ONE - deaf) * (40 + skill) / 100;
                currency.policy = (currency.policy - step).max(0);
            }
            1 => {
                currency.policy = (currency.policy - part(5_000, ONE - deaf)).max(0);
                currency.credibility = (currency.credibility - 30_000).max(50_000);
                let nation = &mut hands.scene.economy.nations[home.index()];
                nation.confidence = (nation.confidence - 9_000).max(600_000);
            }
            2 => {
                let sells = currency.reserves / 60;
                if sells <= 0 || currency.reserves < 1_000 {
                    return Err(Refusal::NoMoney);
                }
                currency.reserves -= sells;
                let nation = &mut hands.scene.economy.nations[home.index()];
                // The dollar gets cheaper for some weeks.
                nation.confidence = (nation.confidence + 4_000).min(1_200_000);
            }
            _ => return Err(Refusal::OutOfLimits),
        }
        let mut news = News::of(EventKind::PlayerDecided, home)
            .because(Because::Event(origin))
            .because(Because::Of(Topic::Interest))
            .about(Topic::Interest);
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        Ok(hands.scene.write(news))
    }
}

/// The position of diplomacy among the professions.
pub const DIPLOMACY: u8 = 13;
