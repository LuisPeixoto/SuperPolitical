//! What the player decides about life outside politics.

use serde::{Deserialize, Serialize};
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, Topic, scale};
use sp_economy::Area;
use sp_government::Refusal;
use sp_government::state::Relief;
use sp_institutions::Hands;

use crate::Culture;
use crate::rules::{FAITHS, NONE, SECTORS};

/// Days after a cup in which receiving the team still means something.
const FRESH: i32 = 45;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "custom", rename_all = "camelCase", deny_unknown_fields)]
pub enum Custom {
    /// Tells the world to come, from 0 to 100.
    Campaign { level: i64 },
    /// No visa for most countries. More visitors, and less control of who comes in.
    Visas { open: bool },
    /// Money for one sector of culture, from 0 to 100.
    Culture { which: u8, level: i64 },
    /// Receives the team after a cup.
    Receive,
    /// Receives the leaders of a faith.
    Meet { faith: u8 },
}

impl Custom {
    pub fn price(&self) -> i64 {
        match self {
            Self::Campaign { .. } | Self::Culture { .. } => 1,
            Self::Visas { .. } => 4,
            Self::Receive | Self::Meet { .. } => 2,
        }
    }
}

impl Culture {
    pub fn act(&mut self, hands: &mut Hands<'_, '_>, custom: &Custom) -> Result<EventId, Refusal> {
        let career = hands.elections.career.as_ref().ok_or(Refusal::NoOffice)?;
        let (me, strength, country) = (career.person, career.strength, career.country(hands.scene.geography));
        if !hands.governments.is_mine(country) {
            return Err(Refusal::NotYourPower);
        }
        if strength < custom.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let origin = hands.scene.people.origin(me);
        let today = hands.scene.day;
        let level_in = |level: i64| (0..=100).contains(&level).then_some(level).ok_or(Refusal::OutOfLimits);
        let at = country.index();
        let event = match *custom {
            Custom::Campaign { level } => {
                let more = level_in(level)? - self.lives[at].campaign;
                self.lives[at].campaign = level;
                pay(hands, country, more / 4);
                origin
            }
            Custom::Culture { which, level } => {
                let which = usize::from(which);
                if which >= SECTORS {
                    return Err(Refusal::Gone);
                }
                let more = level_in(level)? - self.lives[at].culture[which];
                self.lives[at].culture[which] = level;
                pay(hands, country, more / 3);
                origin
            }
            Custom::Visas { open } => {
                if self.lives[at].open == open {
                    return Err(Refusal::Already);
                }
                self.lives[at].open = open;
                // Who guards the border says that it is a risk.
                let policy = &mut hands.affairs.postures[at].doors[0];
                *policy = if open { policy.saturating_add(6).min(100) } else { policy.saturating_sub(6) };
                origin
            }
            Custom::Receive => {
                let cup = self.cup.as_mut().ok_or(Refusal::NotNow)?;
                let place = cup.best.iter().position(|&one| one == country).ok_or(Refusal::NotNow)?;
                if cup.received {
                    return Err(Refusal::Already);
                }
                if today.days() - cup.day.days() > FRESH {
                    return Err(Refusal::NotNow);
                }
                cup.received = true;
                let cause = cup.event;
                self.cheer(hands, country, 0, [7, 5, 3, 3][place]);
                hands.scene.write(
                    News::of(EventKind::TeamReceived, country)
                        .because(Because::Event(cause))
                        .about(Topic::Mood)
                        .person(me)
                        .with(EffectKind::Seat, place as i64),
                )
            }
            Custom::Meet { faith } => {
                let which = usize::from(faith);
                if which >= FAITHS || which == NONE || self.lives[at].faiths[which] < 5 {
                    return Err(Refusal::Gone);
                }
                if self.lives[at].met[which].is_some_and(|day| today.days() - day.days() < 120) {
                    return Err(Refusal::Already);
                }
                self.lives[at].met[which] = Some(today);
                self.lives[at].trust[which] = (self.lives[at].trust[which] + 40).min(1000);
                hands.scene.write(
                    News::of(EventKind::FaithMet, country)
                        .because(Because::Of(Topic::Mood))
                        .about(Topic::Mood)
                        .person(me)
                        .with(EffectKind::Faith, i64::from(faith)),
                )
            }
        };
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - custom.price() * 1000).max(0);
        }
        Ok(event)
    }
}

/// Money for a year, in hundred-thousandths of what the country produces.
fn pay(hands: &mut Hands<'_, '_>, country: CountryId, share: i64) {
    if share <= 0 {
        return;
    }
    let nation = &mut hands.scene.economy.nations[country.index()];
    let amount = scale(nation.year(), share, 100_000);
    nation.areas[Area::Assistance.index()] += amount;
    hands.governments.nations[country.index()].relief.push(Relief { until: hands.scene.day.plus_days(365), amount });
}
