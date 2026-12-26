//! What the player can do with their own life and with the people around them.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, EffectKind, EventId, EventKind, News, PersonId, Topic, part};
use sp_elections::Elections;
use sp_government::{Governments, Refusal, Scene};

use crate::Lives;
use crate::memory::why;
use crate::rules::work_rules;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "life", rename_all = "camelCase", deny_unknown_fields)]
pub enum Deed {
    /// Asks for a place among the openings.
    Apply {
        opening: u32,
    },
    /// Answers the question of the interview.
    Answer {
        choice: u8,
    },
    Quit,
    /// Asks for a better pay.
    Raise,
    /// Opens a company of one's own.
    Business,
    /// Hours of study in a week.
    Study {
        hours: u8,
    },
    /// Enters the public exam that is coming.
    Exam,
    Course {
        course: u8,
    },
    /// Time with the family.
    Family,
    /// Talks to somebody.
    Meet {
        person: u32,
    },
    /// Offers something to somebody, and keeps the word.
    Deal {
        person: u32,
    },
    /// Looks into the life of somebody.
    Investigate {
        person: u32,
    },
    Follow {
        person: u32,
        on: bool,
    },
    /// Leaves public life for good.
    Retire,
    /// Goes on as somebody else, after a death or a farewell.
    GoOn {
        person: u32,
    },
    /// Only watches from now on.
    Watch,
}

/// What somebody else has to do because of a deed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Nothing,
    /// The life of the player ended by choice: history has to judge it.
    Judge,
    GoOn(PersonId),
    Watch,
}

impl Deed {
    /// How much strength it takes, out of 100.
    pub fn price(&self) -> i64 {
        match self {
            Self::Meet { .. } => 5,
            Self::Deal { .. } => 12,
            Self::Investigate { .. } => 9,
            _ => 0,
        }
    }
}

impl Lives {
    pub fn act(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        elections: &mut Elections,
        deed: &Deed,
    ) -> Result<(EventId, After), Refusal> {
        if let Deed::GoOn { person } = *deed {
            let person = PersonId(person);
            let from = self.past.last().filter(|_| self.waiting).ok_or(Refusal::NotNow)?;
            let event = from.event;
            let able = self.successors(&scene.view(), governments, from.person).iter().any(|(one, _)| *one == person);
            return if able { Ok((event, After::GoOn(person))) } else { Err(Refusal::Gone) };
        }
        if let Deed::Watch = deed {
            let event = self.past.last().filter(|_| self.waiting).map(|past| past.event).ok_or(Refusal::NotNow)?;
            return Ok((event, After::Watch));
        }
        let career = elections.career.as_mut().ok_or(Refusal::NoOffice)?;
        if self.waiting || !scene.people.is_alive(career.person) {
            return Err(Refusal::Gone);
        }
        if career.strength < deed.price() * 1000 {
            return Err(Refusal::NoCapital);
        }
        let me = career.person;
        let country = career.country(scene.geography);
        let origin = scene.people.origin(me);
        let known = |scene: &Scene<'_>, id: u32| {
            let person = PersonId(id);
            (person.index() < scene.people.count() && person != me && scene.people.is_alive(person))
                .then_some(person)
                .ok_or(Refusal::Gone)
        };
        let decided = |scene: &mut Scene<'_>, about: Option<PersonId>, cause: EventId| {
            let mut news = News::of(EventKind::PlayerDecided, country).because(Because::Event(cause)).person(me);
            if let Some(about) = about {
                news = news.person(about).with(EffectKind::About, i64::from(about.0));
            }
            scene.write(news)
        };
        let mut after = After::Nothing;
        let event = match *deed {
            Deed::Apply { opening } => self.apply(scene, career, governments, opening)?,
            Deed::Answer { choice } => self.answer(scene, career, choice)?,
            Deed::Quit => self.quit(scene, career)?,
            Deed::Raise => self.ask_raise(scene, career)?,
            Deed::Business => self.open_business(scene, career, governments)?,
            Deed::Study { hours } => {
                let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
                if hours > 40 {
                    return Err(Refusal::OutOfLimits);
                }
                work.hours = hours;
                origin
            }
            Deed::Exam => {
                let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
                let exam = work.exam.as_mut().ok_or(Refusal::Gone)?;
                if exam.entered {
                    return Err(Refusal::Already);
                }
                exam.entered = true;
                origin
            }
            Deed::Course { course } => {
                let rule = work_rules().courses.get(usize::from(course)).ok_or(Refusal::Gone)?;
                let degree = scene.traits(me).degree;
                let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
                if work.course.is_some() || (rule.skill < 0 && degree >= 3) {
                    return Err(Refusal::Already);
                }
                let cost = part(scene.economy.nations[country.index()].average_wage(), rule.months * 14_000);
                if career.savings < cost {
                    return Err(Refusal::NoMoney);
                }
                career.savings -= cost;
                work.course = Some((course, rule.months as u8));
                origin
            }
            Deed::Family => {
                let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
                if work.energy < 8 {
                    return Err(Refusal::NoCapital);
                }
                work.energy -= 6;
                let kin = self.kin.iter_mut().find(|one| one.person == me).ok_or(Refusal::Gone)?;
                if kin.close >= 96 {
                    return Err(Refusal::Already);
                }
                kin.close = (kin.close + 9).min(100);
                origin
            }
            Deed::Meet { person } => {
                let person = known(scene, person)?;
                if self
                    .recalls
                    .of(person)
                    .iter()
                    .any(|one| one.about == me && one.why == why::TALKED && scene.day.days() - one.day.days() < 25)
                {
                    return Err(Refusal::Already);
                }
                let skill = i64::from(scene.traits(me).skills[0]);
                let event = decided(scene, Some(person), origin);
                self.remember(person, me, why::TALKED, 5 + skill / 14, scene.day, event);
                self.see(person, 14, scene.day);
                event
            }
            Deed::Deal { person } => {
                let person = known(scene, person)?;
                if self
                    .recalls
                    .of(person)
                    .iter()
                    .any(|one| one.about == me && one.why == why::HELPED && scene.day.days() - one.day.days() < 120)
                {
                    return Err(Refusal::Already);
                }
                if self.recalls.feeling(person, me) < -45 {
                    return Err(Refusal::NotWanted);
                }
                let skill = i64::from(scene.traits(me).skills[1]);
                let event = decided(scene, Some(person), origin);
                self.remember(person, me, why::HELPED, 14 + skill / 7, scene.day, event);
                self.see(person, 10, scene.day);
                // Who leads a party brings it closer.
                if governments.is_mine(country)
                    && let Some(party) = governments.nations[country.index()]
                        .parliament
                        .parties
                        .iter_mut()
                        .find(|party| party.leader == Some(person))
                {
                    party.bond = (party.bond + 60).min(1000);
                }
                event
            }
            Deed::Investigate { person } => {
                let person = known(scene, person)?;
                let mut random = scene.random(stream::LIVES, person.0 | 1 << 26);
                let caution = i64::from(scene.traits(me).nature[3]);
                // Sometimes the other side finds out.
                let caught = random.chance((34 - caution / 5) as u32, 100);
                let event = scene.write(
                    News::of(EventKind::Investigated, country)
                        .because(Because::Event(origin))
                        .because(Because::Of(Topic::Government))
                        .person(me)
                        .person(person)
                        .with(EffectKind::Worked, i64::from(!caught)),
                );
                self.see(person, 30, scene.day);
                if caught {
                    self.remember(person, me, why::LOOKED_INTO, -24, scene.day, event);
                }
                event
            }
            Deed::Follow { person, on } => {
                let person = known(scene, person)?;
                self.see(person, 0, scene.day);
                for one in self.dossiers.iter_mut().filter(|one| one.person == person) {
                    one.followed = on;
                }
                origin
            }
            Deed::Retire => {
                if scene.people.age(me, scene.day) < 40 {
                    return Err(Refusal::TooYoung);
                }
                after = After::Judge;
                origin
            }
            Deed::GoOn { .. } | Deed::Watch => return Err(Refusal::NotNow),
        };
        if let Some(career) = &mut elections.career {
            career.strength = (career.strength - deed.price() * 1000).max(0);
        }
        Ok((event, after))
    }
}
