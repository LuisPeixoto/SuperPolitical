//! What the player decides about science, nature and diseases.

use serde::{Deserialize, Serialize};
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, ONE, Topic, scale};
use sp_economy::Area;
use sp_government::Refusal;
use sp_government::state::Relief;
use sp_institutions::Hands;

use crate::Progress;
use crate::rules::{RULES, TECHNOLOGIES, progress_rules};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "plan", rename_all = "camelCase", deny_unknown_fields)]
pub enum Plan {
    /// Pushes a technology, or stops. No more than three at the same time.
    Push {
        technology: u8,
        on: bool,
    },
    /// Research over what the country produces, in millionths.
    Invest {
        share: i64,
    },
    /// Grants and technical schools, for each thousand young people.
    Grants {
        level: i64,
    },
    Technical {
        level: i64,
    },
    /// Pays for who left to come back.
    Back {
        on: bool,
    },
    /// Inspectors, fine, licence, planting and collection, from 0 to 100.
    Rule {
        which: u8,
        level: i64,
    },
    Carbon {
        sell: bool,
    },
    /// Something against a disease.
    Answer {
        which: u8,
    },
}

impl Plan {
    pub fn price(&self) -> i64 {
        match self {
            Self::Push { .. } | Self::Back { .. } | Self::Carbon { .. } => 3,
            Self::Answer { .. } => 5,
            _ => 1,
        }
    }
}

impl Progress {
    pub fn act(&mut self, hands: &mut Hands<'_, '_>, plan: &Plan) -> Result<EventId, Refusal> {
        let career = hands.elections.career.as_ref().ok_or(Refusal::NoOffice)?;
        let (me, strength, country) = (career.person, career.strength, career.country(hands.scene.geography));
        if !hands.governments.is_mine(country) {
            return Err(Refusal::NotYourPower);
        }
        if strength < plan.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let origin = hands.scene.people.origin(me);
        let at = country.index();
        let level_in = |level: i64, most: i64| (0..=most).contains(&level).then_some(level).ok_or(Refusal::OutOfLimits);
        let event = match *plan {
            Plan::Push { technology, on } => {
                if usize::from(technology) >= TECHNOLOGIES {
                    return Err(Refusal::Gone);
                }
                let one = &mut self.knowhow[at];
                if one.picks.contains(&technology) == on || one.has(usize::from(technology)) {
                    return Err(Refusal::Already);
                }
                if on && one.picks.len() >= 3 {
                    return Err(Refusal::OutOfLimits);
                }
                if on && !one.may(usize::from(technology)) {
                    return Err(Refusal::NotNow);
                }
                if on {
                    one.picks.push(technology);
                } else {
                    one.picks.retain(|&pick| pick != technology);
                }
                origin
            }
            Plan::Invest { share } => {
                if !(500..=60_000).contains(&share) {
                    return Err(Refusal::OutOfLimits);
                }
                // The part of the state changes in the budget. Companies follow in some years.
                let nation = &mut hands.scene.economy.nations[at];
                let year = nation.year().max(1);
                let goal = scale(year, share, ONE) * 4 / 10;
                nation.areas[Area::Science.index()] = goal.max(year / 2_000);
                self.chosen_invest[at] = share;
                origin
            }
            Plan::Grants { level } => {
                let level = level_in(level, 600)?;
                self.pay(hands, country, (level - self.knowhow[at].grants).max(0) / 6);
                self.knowhow[at].grants = level;
                origin
            }
            Plan::Technical { level } => {
                let level = level_in(level, 700)?;
                self.pay(hands, country, (level - self.knowhow[at].technical).max(0) / 5);
                self.knowhow[at].technical = level;
                origin
            }
            Plan::Back { on } => {
                if self.knowhow[at].back == on {
                    return Err(Refusal::Already);
                }
                self.knowhow[at].back = on;
                if on {
                    self.pay(hands, country, 8);
                }
                origin
            }
            Plan::Rule { which, level } => {
                let level = level_in(level, 100)?;
                if usize::from(which) >= RULES {
                    return Err(Refusal::Gone);
                }
                let now = self.nature[at].rules[usize::from(which)];
                self.pay(hands, country, (level - now).max(0) / 8);
                self.nature[at].rules[usize::from(which)] = level;
                // Farmers feel it, and students like it.
                let government = &mut hands.governments.nations[at];
                let push = (level - now) / 12;
                government.said[4] = (government.said[4] - push).clamp(-150, 150);
                government.said[6] = (government.said[6] + push).clamp(-150, 150);
                origin
            }
            Plan::Carbon { sell } => {
                if self.nature[at].sells == sell {
                    return Err(Refusal::Already);
                }
                self.nature[at].sells = sell;
                origin
            }
            Plan::Answer { which } => {
                let rule = progress_rules().answers.get(usize::from(which)).ok_or(Refusal::Gone)?;
                let one = self
                    .outbreaks
                    .iter_mut()
                    .find(|one| one.country == country && one.is_open())
                    .ok_or(Refusal::Gone)?;
                if one.answers[usize::from(which)].is_some() {
                    return Err(Refusal::Already);
                }
                one.answers[usize::from(which)] = Some(hands.scene.day);
                let (illness, cause) = (one.illness, one.event);
                self.pay(hands, country, rule.cost);
                let government = &mut hands.governments.nations[at];
                government.said = government.said.map(|said| (said + rule.mood).clamp(-150, 150));
                hands.scene.write(
                    News::of(EventKind::OutbreakAnswered, country)
                        .because(Because::Event(cause))
                        .because(Because::Of(Topic::Government))
                        .about(Topic::Health)
                        .person(me)
                        .with(EffectKind::Choice, which.into())
                        .with(EffectKind::Illness, illness.into()),
                )
            }
        };
        if let Some(career) = &mut hands.elections.career {
            career.strength = (career.strength - plan.price() * 1000).max(0);
        }
        Ok(event)
    }

    /// Money for a year, in hundred-thousandths of what the country produces.
    fn pay(&self, hands: &mut Hands<'_, '_>, country: CountryId, share: i64) {
        if share <= 0 {
            return;
        }
        let nation = &mut hands.scene.economy.nations[country.index()];
        let amount = scale(nation.year(), share, 100_000);
        nation.areas[Area::Assistance.index()] += amount;
        hands.governments.nations[country.index()]
            .relief
            .push(Relief { until: hands.scene.day.plus_days(365), amount });
    }
}
