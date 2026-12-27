//! The life of a diplomat (MOD-04): a post in another country, things to do there, and what they change between the two.

use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, EventId, EventKind, News, Topic, codec};
use sp_institutions::Hands;

use crate::Markets;
use crate::rules::market_rules;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mission {
    pub kind: u8,
    pub due: Date,
    pub chance: i64,
}

codec!(Mission { kind, due, chance });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posting {
    pub host: CountryId,
    pub since: Date,
    pub mission: Option<Mission>,
    /// How many worked and how many did not.
    pub done: [u32; 2],
    pub event: EventId,
}

codec!(Posting { host, since, mission, done, event });

/// Hours of a diplomat bring trust, or do not.
pub fn chance(hands: &Hands<'_, '_>, home: CountryId, host: CountryId, kind: u8) -> i64 {
    let Some(rule) = market_rules().missions.get(usize::from(kind)) else { return 0 };
    let skills = hands.home_person().map_or([50; 6], |person| hands.scene.traits(person).skills);
    let trust = hands.affairs.ties.trust(home, host);
    let name = hands.lives.work.as_ref().map_or(0, |work| work.name);
    (52 + (i64::from(skills[1]) - 50) / 2 + (i64::from(skills[0]) - 50) / 4 + (trust - 500) / 16 + name / 40
        - rule.hard
        + 20)
        .clamp(6, 94)
}

impl Markets {
    /// Missions that end today.
    pub(crate) fn end_missions(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(home) = hands.home() else {
            self.posting = None;
            return;
        };
        let Some(posting) = &mut self.posting else { return };
        let Some(mission) = posting.mission.filter(|one| one.due <= hands.scene.day) else { return };
        posting.mission = None;
        let rule = &market_rules().missions[usize::from(mission.kind)];
        let mut random = hands.scene.random(stream::FIRMS, 1 << 20 | u32::from(mission.kind));
        let worked = i64::from(random.below(100)) < mission.chance;
        posting.done[usize::from(!worked)] += 1;
        let host = posting.host;
        let mut news = News::of(EventKind::MissionDone, home)
            .because(Because::Event(posting.event))
            .because(Because::Of(Topic::Diplomacy))
            .about(Topic::Diplomacy)
            .with(EffectKind::Country, host.0.into())
            .with(EffectKind::Choice, mission.kind.into())
            .with(EffectKind::Worked, i64::from(worked));
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        posting.event = hands.scene.write(news);
        hands.affairs.ties.change(home, host, if worked { rule.trust } else { -rule.trust / 4 });
        if worked && rule.id == "calm" {
            for dispute in hands
                .affairs
                .disputes
                .iter_mut()
                .filter(|one| one.ended.is_none() && one.sides.contains(&home) && one.sides.contains(&host))
            {
                dispute.tension = (dispute.tension - 60).max(0);
            }
        }
        if let Some(work) = &mut hands.lives.work {
            work.name = (work.name + if worked { 14 } else { -6 }).clamp(0, 1000);
            if let Some(job) = &mut work.job {
                job.record = (job.record + if worked { 7 } else { -5 }).clamp(0, 100);
            }
        }
    }
}
