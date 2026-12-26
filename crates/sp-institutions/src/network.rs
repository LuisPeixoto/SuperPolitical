//! The social network: the account of the player, what they say in it, what strangers say, and what is not true (MID-05, MID-06, MID-07, MID-09).

use sp_core::random::stream;
use sp_core::{Because, CountryId, Date, EffectKind, Event, EventId, EventKind, News, PersonId, Topic, codec, scale};
use sp_government::View;
use sp_government::rules::CROWDS;
use sp_society::Service;

use crate::rules::institution_rules;
use crate::{Hands, Institutions};

/// What a post can be about: prices, work, health, school, safety, nature, roads and power, and the person who writes.
pub const ABOUTS: usize = 8;
/// Posts that are kept.
const KEPT: usize = 40;
pub const LIVE: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Post {
    pub number: u32,
    /// The day it goes out. Later than today, it is waiting.
    pub day: Date,
    pub kind: u8,
    pub tone: u8,
    pub about: u8,
    /// What each group thought, in thousandths.
    pub moods: [i16; CROWDS],
    pub likes: i64,
    pub shares: i64,
    pub replies: i64,
    /// Part of who saw it that understood something else.
    pub twisted: bool,
    pub event: Option<EventId>,
}

codec!(Post { number, day, kind, tone, about, moods, likes, shares, replies, twisted, event });

/// The player is talking to everybody at this moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Live {
    pub day: Date,
    pub watching: i64,
    /// What people ask about, one after the other, and how many were answered.
    pub asks: [u8; 4],
    pub said: u8,
}

codec!(Live { day, watching, asks, said });

pub mod rumour {
    pub const GROWING: u8 = 0;
    pub const DENIED: u8 = 1;
    pub const CHECKED: u8 = 2;
    pub const FADED: u8 = 3;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rumour {
    pub number: u32,
    pub kind: u8,
    pub about: Option<PersonId>,
    pub since: Date,
    pub shares: i64,
    pub state: u8,
    /// Somebody serious is checking it, until this day.
    pub check: Option<Date>,
    pub event: EventId,
}

codec!(Rumour { number, kind, about, since, shares, state, check, event });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub followers: i64,
    pub before: i64,
    /// Part of them that is not people, in thousandths.
    pub bots: i64,
    pub posts: Vec<Post>,
    pub live: Option<Live>,
    /// Whom the player follows.
    pub follows: Vec<PersonId>,
    /// What the player did with the posts of others: the post, and 0 like, 1 reply, 2 comment or 3 share.
    pub reacted: Vec<(u64, u8)>,
    pub rumours: Vec<Rumour>,
}

codec!(Account { followers, before, bots, posts, live, follows, reacted, rumours });

/// What somebody says about something that happened. The interface writes the words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chat {
    pub key: u64,
    pub event: EventId,
    /// Which group of people speaks, and its name in the list of names.
    pub crowd: u8,
    pub handle: u8,
    pub digits: u8,
    /// From -100 to 100.
    pub mood: i64,
    pub words: u8,
    pub hours: u32,
    pub likes: i64,
    pub shares: i64,
    pub replies: i64,
}

/// What only the player knows, or does with their own life: nobody talks about it.
pub fn is_private(kind: EventKind) -> bool {
    matches!(
        kind,
        EventKind::PlayerDecided
            | EventKind::WorldEdited
            | EventKind::Hired
            | EventKind::JobLost
            | EventKind::Promoted
            | EventKind::ExamTaken
            | EventKind::CourseEnded
            | EventKind::Investigated
            | EventKind::BusinessOpened
            | EventKind::RaiseAsked
            | EventKind::OperationEnded
            | EventKind::GroupAnswered
            | EventKind::RumourAnswered
    )
}

/// Days that people go on talking about something.
const WARM: i64 = 45;

/// How much people talk about each kind of event, from 0 to 100.
pub fn heat(event: &Event) -> i64 {
    match event.kind {
        EventKind::ScandalBroke | EventKind::ImpeachmentVoted | EventKind::GovernmentFell => 100,
        EventKind::ImpeachmentAsked | EventKind::Charged | EventKind::CaseDecided => 86,
        EventKind::ElectionHeld | EventKind::RaceDecided | EventKind::ConflictBegan => 88,
        EventKind::StrikeBegan | EventKind::ProtestsBegan | EventKind::EpidemicBegan => 80,
        EventKind::LawPassed | EventKind::LawVetoed | EventKind::LawFell | EventKind::BudgetApproved => 62,
        EventKind::InflationSurged | EventKind::RecessionBegan | EventKind::UnemploymentSurged => 72,
        EventKind::CaseOpened | EventKind::InquiryOpened | EventKind::MinisterLeft | EventKind::SecretLeaked => 58,
        EventKind::RateDecided | EventKind::CompanyMerged | EventKind::CompanyFounded => 18,
        EventKind::CrimeSurged | EventKind::DroughtBegan | EventKind::CyberAttack | EventKind::CompanyFailed => 54,
        EventKind::PlayerPosted => 40,
        _ => 26,
    }
}

/// Whether an event is good (1), bad (-1) or depends on who looks (0).
fn sign(event: &Event) -> i64 {
    match event.kind {
        EventKind::InflationTamed
        | EventKind::RecessionEnded
        | EventKind::WorkOpened
        | EventKind::EpidemicEnded
        | EventKind::CrimeFell
        | EventKind::ProtestsEnded
        | EventKind::CompanyFounded => 1,
        EventKind::ScandalBroke
        | EventKind::CaseOpened
        | EventKind::Charged
        | EventKind::InflationSurged
        | EventKind::RecessionBegan
        | EventKind::UnemploymentSurged
        | EventKind::CrimeSurged
        | EventKind::StrikeBegan
        | EventKind::EpidemicBegan
        | EventKind::CompanyFailed
        | EventKind::SecretLeaked
        | EventKind::CyberAttack => -1,
        _ => 0,
    }
}

/// What strangers say about the news of a country. It does not need the player for anything (MID-06).
pub fn chatter(view: &View<'_>, country: CountryId, news: &[(EventId, Event)], most: usize) -> Vec<Chat> {
    let climate = &view.society.climates[country.index()];
    let people = view.economy.nations[country.index()].people;
    let names = institution_rules().handles.len() as u32;
    let mut all: Vec<Chat> = Vec::new();
    for (id, event) in news.iter().filter(|(_, event)| !is_private(event.kind)) {
        let days = i64::from(view.day.days() - event.day.days());
        let warm = heat(event) * (WARM - days).max(0) / WARM;
        for turn in 0..(warm / 22).min(4) as u32 {
            let mut random = sp_core::Random::new(view.seed, stream::NETWORK, (id.0 as u32) << 3 | turn, event.day);
            let crowd = random.below(CROWDS as u32) as usize;
            let own = (climate.mood[crowd] - 500) / 6;
            let mood = (own + sign(event) * 46 + i64::from(random.below(61)) - 30).clamp(-100, 100);
            let reach = scale(people, warm * i64::from(20 + random.below(200)), 90_000_000).max(3);
            let hours = days as u32 * 24 + random.below(23) + 1;
            all.push(Chat {
                key: id.0 << 3 | u64::from(turn),
                event: *id,
                crowd: crowd as u8,
                handle: random.below(names) as u8,
                digits: random.below(97) as u8,
                mood,
                words: random.below(3) as u8,
                hours,
                likes: reach * 8,
                shares: reach * i64::from(1 + random.below(4)),
                replies: reach,
            });
        }
    }
    all.sort_by_key(|one| (one.hours, one.key));
    all.truncate(most);
    all
}

/// How good things are in each subject of a post, from -100 to 100.
pub fn truth(view: &View<'_>, country: CountryId) -> [i64; ABOUTS] {
    let nation = &view.economy.nations[country.index()];
    let climate = &view.society.climates[country.index()];
    let offer = |service: Service| (i64::from(climate.average.offer[service.index()]) - 560) / 4;
    [
        (55_000 - nation.inflation()) / 900,
        (85_000 - nation.idle()) / 900,
        offer(Service::Health),
        offer(Service::Education),
        (900 - i64::from(climate.average.violence)) / 20,
        12 - i64::from(nation.drought) * 6,
        offer(Service::Transport),
        (climate.trust - 480) / 8,
    ]
    .map(|value| value.clamp(-100, 100))
}

/// The groups that care the most about each subject.
const CARES: [[usize; 2]; ABOUTS] = [[1, 5], [0, 7], [5, 1], [6, 2], [3, 5], [4, 6], [0, 3], [1, 6]];

/// What each group would think of a post, before luck.
pub fn expected(
    view: &View<'_>,
    country: CountryId,
    speaking: i64,
    (kind, tone, about): (u8, u8, u8),
) -> [i64; CROWDS] {
    let rules = institution_rules();
    let (rule, tone) = (&rules.posts[usize::from(kind)], &rules.tones[usize::from(tone)]);
    let good = truth(view, country)[usize::from(about)];
    std::array::from_fn(|crowd| {
        let cares = if CARES[usize::from(about)].contains(&crowd) { 2 } else { 1 };
        // Speaking well of what goes badly is worse than being quiet.
        let points = tone.mean * 2 + good * cares / 16 + (speaking - 50) / 14;
        points * rule.reach / 140
    })
}

impl Account {
    pub fn new(followers: i64) -> Self {
        Self {
            followers,
            before: followers,
            bots: 45,
            posts: Vec::new(),
            live: None,
            follows: Vec::new(),
            reacted: Vec::new(),
            rumours: Vec::new(),
        }
    }

    /// Posts of the last days tire who reads them.
    pub fn tired(&self, today: Date) -> i64 {
        self.posts.iter().filter(|post| post.day <= today && today.days() - post.day.days() < 4).count() as i64
    }

    pub fn fits(&self, people: usize, next: EventId) -> bool {
        let rules = institution_rules();
        self.followers >= 0
            && self.posts.len() <= KEPT + 8
            && self.posts.iter().all(|post| {
                usize::from(post.kind) < rules.posts.len()
                    && usize::from(post.tone) < rules.tones.len()
                    && usize::from(post.about) < ABOUTS
                    && post.event.is_none_or(|event| event < next)
            })
            && self.follows.iter().all(|person| person.index() < people)
            && self.rumours.iter().all(|one| {
                usize::from(one.kind) < rules.rumours.len()
                    && one.event < next
                    && one.about.is_none_or(|person| person.index() < people)
            })
    }
}

impl Institutions {
    /// Posts that go out today, checks that end, and what is said when nobody answers.
    pub fn network_day(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(country) = hands.home() else { return };
        let Some(account) = &mut self.account else { return };
        let today = hands.scene.day;
        if account.live.is_some_and(|live| live.day < today) {
            account.live = None;
        }
        let waiting: Vec<usize> = (0..account.posts.len())
            .filter(|&at| account.posts[at].event.is_none() && account.posts[at].day <= today)
            .collect();
        for at in waiting {
            self.publish(hands, country, at);
        }
        let Some(account) = &mut self.account else { return };
        let mut answered = Vec::new();
        for one in account.rumours.iter_mut().filter(|one| one.check.is_some_and(|until| until <= today)) {
            (one.state, one.check) = (rumour::CHECKED, None);
            answered.push(*one);
        }
        for one in answered {
            answer_rumour(hands, country, &one, true);
        }
        let (_, _, day) = today.parts();
        if day % 7 == 0 {
            self.spread(hands, country);
        }
    }

    /// Sends a post and counts what people think of it.
    pub(crate) fn publish(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, at: usize) -> Option<EventId> {
        let rules = institution_rules();
        let person = hands.elections.career.as_ref()?.person;
        let speaking = i64::from(hands.scene.traits(person).skills[0]);
        let account = self.account.as_mut()?;
        let tired = account.tired(hands.scene.day).max(1);
        let post = &mut account.posts[at];
        let mut random = hands.scene.random(stream::NETWORK, post.number | 1 << 29);
        let expected = expected(&hands.scene.view(), country, speaking, (post.kind, post.tone, post.about));
        let (kind, tone) = (&rules.posts[usize::from(post.kind)], &rules.tones[usize::from(post.tone)]);
        post.twisted = random.chance((kind.risk + tone.spread * 2) as u32, 100);
        let luck = i64::from(random.below(tone.spread as u32 * 2 + 1)) - tone.spread;
        let mut mean = 0;
        for (mood, base) in post.moods.iter_mut().zip(expected) {
            let points = (base + luck - if post.twisted { 7 } else { 0 }) / tired;
            *mood = points.clamp(-40, 40) as i16;
            mean += points;
        }
        mean /= CROWDS as i64;
        let reach = account.followers.max(20) * kind.reach / 100;
        post.likes = scale(reach, 40 + mean.max(0) * 6 + i64::from(random.below(30)), 1000);
        post.replies = post.likes / 7 + 1;
        post.shares = post.likes / if post.twisted { 2 } else { 5 };
        let grown = scale(reach, (4 + mean.abs()).max(1), 2_000);
        let (moods, about, twisted) = (post.moods.map(i64::from), post.about, post.twisted);
        let origin = hands.scene.people.origin(person);
        let news = News::of(EventKind::PlayerPosted, country)
            .because(Because::Event(origin))
            .because(Because::Of(Topic::Mood))
            .about(Topic::Press)
            .person(person)
            .with(EffectKind::Topic, about.into())
            .with(EffectKind::Worked, i64::from(!twisted))
            .with(EffectKind::People, reach);
        let event = hands.scene.write(news);
        account.posts[at].event = Some(event);
        account.followers += grown;
        account.posts.sort_by_key(|post| std::cmp::Reverse((post.day, post.number)));
        account.posts.truncate(KEPT);
        hands.governments.hear_answer(country, &moods, 0);
        if let Some(career) = &mut hands.elections.career {
            career.think(&moods.map(|points| points / 2));
        }
        Some(event)
    }

    /// Once in a week, what is not true grows, or is born.
    fn spread(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let rules = institution_rules();
        let trust = hands.scene.society.climates[country.index()].trust;
        let people = hands.scene.economy.nations[country.index()].people;
        let press = self.press(country);
        let Some(account) = &mut self.account else { return };
        let mut random = hands.scene.random(stream::NETWORK, 1 << 30);
        let mut harm = 0;
        for one in account.rumours.iter_mut().filter(|one| one.state == rumour::GROWING) {
            if random.chance((12 + press / 6) as u32, 100) {
                one.state = rumour::FADED;
                continue;
            }
            one.shares = (one.shares * i64::from(120 + random.below(90)) / 100).min(people / 8);
            // The more people hear it, the more it takes.
            harm +=
                rules.rumours[usize::from(one.kind)].harm * (one.shares * 100 / (people / 60).max(1)).min(100) / 100;
        }
        if harm > 0 {
            let government = &mut hands.governments.nations[country.index()];
            government.said = government.said.map(|said| (said - harm / 5).max(-150));
        }
        let today = hands.scene.day;
        account.rumours.retain(|one| one.state == rumour::GROWING || today.days() - one.since.days() < 60);
        let growing = account.rumours.iter().filter(|one| one.state == rumour::GROWING).count();
        if growing >= 3 || !random.chance((9 + (520 - trust).max(0) / 30) as u32, 100) {
            return;
        }
        let kind = random.below(rules.rumours.len() as u32) as u8;
        let about = if rules.rumours[usize::from(kind)].person {
            let ministries = &hands.governments.nations[country.index()].ministries;
            let Some(one) = random.pick(ministries) else { return };
            Some(one.minister)
        } else {
            None
        };
        if account.rumours.iter().any(|one| one.kind == kind && one.state == rumour::GROWING) {
            return;
        }
        let mut news = News::of(EventKind::RumourSpread, country)
            .because(Because::Of(Topic::Mood))
            .because(Because::Of(Topic::Government))
            .with(EffectKind::Rumour, kind.into());
        if let Some(about) = about {
            news = news.person(about);
        }
        let event = hands.scene.write(news);
        self.next += 1;
        account.rumours.push(Rumour {
            number: self.next,
            kind,
            about,
            since: today,
            shares: scale(people, i64::from(200 + random.below(900)), 1_000_000).max(40),
            state: rumour::GROWING,
            check: None,
            event,
        });
    }
}

/// Says to the country that a rumour is not true.
pub(crate) fn answer_rumour(hands: &mut Hands<'_, '_>, country: CountryId, one: &Rumour, worked: bool) -> EventId {
    let mut news = News::of(EventKind::RumourAnswered, country)
        .because(Because::Event(one.event))
        .with(EffectKind::Rumour, one.kind.into())
        .with(EffectKind::Worked, i64::from(worked));
    if let Some(about) = one.about {
        news = news.person(about);
    }
    if worked {
        let harm = institution_rules().rumours[usize::from(one.kind)].harm / 4;
        let government = &mut hands.governments.nations[country.index()];
        government.said = government.said.map(|said| (said + harm).min(150));
    }
    hands.scene.write(news)
}
