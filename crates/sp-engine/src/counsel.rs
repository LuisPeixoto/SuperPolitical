//! What advisers said would happen, to see later who was right (IA-01). An adviser looks at the trend of what their own government measures, and gets it
//! wrong as much as they know little.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, PersonId, codec, ratio};
use sp_government::Refusal;

use crate::World;
use crate::statistics::Series;

/// What can be asked about, and how far from the truth is still right, in millionths: prices, people without work, debt, support and poverty.
pub const TOPICS: [i64; 5] = [9_000, 8_000, 22_000, 35_000, 7_000];

/// A topic some months ago, in millionths.
pub fn measure(world: &World, country: CountryId, topic: u8, months: usize) -> i64 {
    let ago = |series| world.state().statistics.ago(series, country, months);
    match topic {
        0 => ago(Series::Inflation),
        1 => ONE - ratio(ago(Series::Employed), ago(Series::Force).max(1)),
        2 => ratio(ago(Series::Debt), ago(Series::Product).max(1) * 12),
        3 => ago(Series::Approval),
        _ => ago(Series::Poverty),
    }
}
/// Six months later, somebody looks at what was said.
const LATER: i32 = 183;
const KEPT: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Advice {
    pub who: PersonId,
    /// The ministry of who said it.
    pub body: u8,
    pub topic: u8,
    pub day: Date,
    pub due: Date,
    /// What it was and what they said it would be, in millionths.
    pub now: i64,
    pub said: i64,
    pub real: Option<i64>,
}

codec!(Advice { who, body, topic, day, due, now, said, real });

impl Advice {
    pub fn right(&self) -> Option<bool> {
        self.real.map(|real| (real - self.said).abs() <= TOPICS[usize::from(self.topic)])
    }

    pub fn fits(&self, people: usize) -> bool {
        self.who.index() < people && usize::from(self.topic) < TOPICS.len()
    }
}

/// Asks an adviser what something will be in six months.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "camelCase", deny_unknown_fields)]
pub enum Ask {
    Future { body: u8, topic: u8 },
}

pub(crate) fn ask(world: &mut World, wanted: &Ask) -> Result<EventId, Refusal> {
    let Ask::Future { body, topic } = *wanted;
    let me = world.state().governments.me.as_ref().ok_or(Refusal::NoOffice)?;
    let country = me.country(world.geography());
    let origin = world.state().people.origin(me.person);
    let government = &world.state().governments.nations[country.index()];
    if !world.state().governments.is_mine(country) {
        return Err(Refusal::NotYourPower);
    }
    let minister = government.ministries.iter().find(|one| one.body == body).ok_or(Refusal::Gone)?;
    let (who, skill) = (minister.minister, i64::from(minister.skill));
    let &margin = TOPICS.get(usize::from(topic)).ok_or(Refusal::OutOfLimits)?;
    let today = world.today();
    if world.state().counsel.iter().any(|one| one.topic == topic && one.who == who && today < one.due) {
        return Err(Refusal::Already);
    }
    let now = measure(world, country, topic, 0);
    // Half of the way of the last six months goes on, and who knows less sees something that is not there.
    let trend = (now - measure(world, country, topic, 6)) / 2;
    let mut random = world.view().random(stream::ADVICE, who.0 << 3 | u32::from(topic));
    let wrong = (108 - skill) * margin / 46;
    let said = now + trend + i64::from(random.below(2 * wrong.max(1) as u32 + 1)) - wrong;
    let state = world.counsel_mut();
    state.insert(
        0,
        Advice { who, body, topic, day: today, due: today.plus_days(LATER), now, said: said.max(0), real: None },
    );
    state.truncate(KEPT);
    Ok(origin)
}

/// What was said six months ago is compared with today.
pub(crate) fn judge(world: &mut World) {
    let today = world.today();
    if !world.state().counsel.iter().any(|one| one.real.is_none() && one.due <= today) {
        return;
    }
    let Some(country): Option<CountryId> =
        world.state().elections.career.as_ref().map(|career| career.country(world.geography()))
    else {
        return;
    };
    for at in 0..world.state().counsel.len() {
        let one = world.state().counsel[at];
        if one.real.is_some() || one.due > today {
            continue;
        }
        let real = measure(world, country, one.topic, 0);
        world.counsel_mut()[at].real = Some(real);
        let right = world.state().counsel[at].right().unwrap_or(false);
        let cause = world.state().people.origin(one.who);
        world.with_lives(|_, _, _, scene| {
            scene.write(
                News::of(EventKind::AdviceJudged, country)
                    .because(Because::Event(cause))
                    .person(one.who)
                    .with(EffectKind::Choice, one.topic.into())
                    .with(EffectKind::Worked, i64::from(right)),
            )
        });
    }
}
