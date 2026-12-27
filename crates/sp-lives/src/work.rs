//! A life outside politics: openings, interviews, pay, exams, courses and companies of one's own (PER-08, PER-12).

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, News, PersonId, Place, Random, Topic, scale, toward,
};
use sp_elections::Career;
use sp_government::{Governments, Refusal, Scene};
use sp_people::Traits;

use crate::rules::{LEVELS, work_rules};

/// Who pays.
pub mod employer {
    /// The public service.
    pub const STATE: u8 = 0;
    pub const SCHOOL: u8 = 1;
    pub const COMPANY: u8 = 2;
    pub const OWN: u8 = 3;
    /// An organization of many countries. The number says which.
    pub const WORLD: u8 = 4;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Post {
    pub profession: u8,
    pub level: u8,
    pub employer: u8,
    /// The company or the organization.
    pub which: u32,
    pub place: Place,
    /// In cents of a year.
    pub pay: i64,
}

codec!(Post { profession, level, employer, which, place, pay });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub post: Post,
    pub since: Date,
    /// How well it goes, from 0 to 100.
    pub record: i64,
    pub raised: Date,
    /// When a better pay was asked for the last time.
    pub asked: Option<Date>,
    pub event: EventId,
}

codec!(Job { post, since, record, raised, asked, event });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Before {
    pub post: Post,
    pub from: Date,
    pub to: Date,
    /// 0 left, 1 was dismissed, 2 the place closed, 3 went to an office.
    pub how: u8,
}

codec!(Before { post, from, to, how });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening {
    pub number: u32,
    pub post: Post,
    pub until: Date,
    /// They called first.
    pub invited: bool,
}

codec!(Opening { number, post, until, invited });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interview {
    pub opening: Opening,
    pub day: Date,
    pub question: u8,
    pub answer: Option<u8>,
    pub with: PersonId,
}

codec!(Interview { opening, day, question, answer, with });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exam {
    pub profession: u8,
    pub day: Date,
    pub places: u32,
    pub people: u32,
    pub entered: bool,
}

codec!(Exam { profession, day, places, people, entered });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Working {
    /// What they do now. It starts as what they studied.
    pub profession: u8,
    pub job: Option<Job>,
    pub past: Vec<Before>,
    pub openings: Vec<Opening>,
    pub interview: Option<Interview>,
    pub exam: Option<Exam>,
    /// Hours of study in a week, and how ready they are, in thousandths.
    pub hours: u8,
    pub ready: i64,
    /// The course and the months that are left.
    pub course: Option<(u8, u8)>,
    /// What others of the trade think of them, in thousandths.
    pub name: i64,
    pub contacts: i64,
    pub energy: i64,
    /// Until when they cannot work for companies they had power over.
    pub away: Option<Date>,
    pub retired: bool,
    pub next: u32,
}

codec!(Working {
    profession,
    job,
    past,
    openings,
    interview,
    exam,
    hours,
    ready,
    course,
    name,
    contacts,
    energy,
    away,
    retired,
    next
});

impl Working {
    pub fn new(traits: &Traits, age: i32) -> Self {
        let years = i64::from(age - 22).clamp(0, 40);
        Self {
            profession: traits.profession,
            job: None,
            past: Vec::new(),
            openings: Vec::new(),
            interview: None,
            exam: None,
            hours: 0,
            ready: 200 + i64::from(traits.skills[3]) * 3,
            course: None,
            name: (years * 11 + i64::from(traits.skills[3]) * 2).min(620),
            contacts: 40 + years * 9 + i64::from(traits.nature[4]) * 2,
            energy: 70,
            away: None,
            retired: false,
            next: 0,
        }
    }

    /// How far somebody got in what they do, from 0 to 3.
    pub fn reach(&self) -> u8 {
        let years: i32 = self
            .past
            .iter()
            .filter(|one| one.post.profession == self.profession)
            .map(|one| one.to.days() - one.from.days())
            .sum::<i32>()
            / 365;
        let best =
            self.past.iter().filter(|one| one.post.profession == self.profession).map(|one| one.post.level).max();
        let by_name = (self.name / 260).min(3) as u8;
        by_name.max(best.unwrap_or(0)).min(if years > 12 || self.name > 700 { 3 } else { 2 })
    }

    /// The chance of getting a place, from 0 to 100, before the interview.
    pub fn chance(&self, traits: &Traits, post: &Post, elsewhere: bool) -> i64 {
        let rule = &work_rules().professions[usize::from(post.profession)];
        let same = post.profession == self.profession;
        let needs_degree = matches!(post.profession, 0..=2 | 4 | 6 | 13 | 14);
        let base = 44 + (i64::from(traits.skills[rule.skill]) - 50) / 2 + self.name / 22 + self.contacts / 60;
        let step = i64::from(post.level) * 17 - i64::from(self.reach()) * 9;
        let off = if same { 0 } else { 28 }
            + if needs_degree && traits.degree < 2 { 40 } else { 0 }
            + if elsewhere { 16 } else { 0 };
        (base - step - off).clamp(2, 95)
    }

    /// The same for an opening: who was called has half of the way done.
    pub fn chance_of(&self, traits: &Traits, one: &Opening) -> i64 {
        let own = self.chance(traits, &one.post, one.post.employer == employer::WORLD);
        if one.invited { (own + 30).min(96) } else { own }
    }

    fn close(&mut self, how: u8, today: Date) -> Option<Before> {
        let job = self.job.take()?;
        let before = Before { post: job.post, from: job.since, to: today, how };
        self.past.push(before);
        Some(before)
    }

    /// Leaves for an office that takes the whole day.
    pub fn leave_for_office(&mut self, today: Date) {
        let _ = self.close(3, today);
        self.interview = None;
    }

    pub fn fits(&self, people: usize, places: impl Fn(Place) -> bool, next: EventId) -> bool {
        let rules = work_rules();
        let post = |one: &Post| {
            usize::from(one.profession) < rules.professions.len()
                && usize::from(one.level) < LEVELS
                && one.employer <= employer::WORLD
                && places(one.place)
                && (0..1 << 50).contains(&one.pay)
        };
        usize::from(self.profession) < rules.professions.len()
            && self.job.is_none_or(|job| post(&job.post) && job.event < next)
            && self.past.iter().all(|one| post(&one.post) && one.how < 4)
            && self.openings.iter().all(|one| post(&one.post))
            && self.interview.is_none_or(|one| {
                post(&one.opening.post)
                    && usize::from(one.question) < rules.questions.len()
                    && one.with.index() < people
                    && one.answer.is_none_or(|answer| answer < 3)
            })
            && self.exam.is_none_or(|one| usize::from(one.profession) < rules.professions.len())
            && self.course.is_none_or(|(course, _)| usize::from(course) < rules.courses.len())
            && self.hours <= 40
            && [self.ready, self.name].iter().all(|value| (0..=1000).contains(value))
            && (0..=100).contains(&self.energy)
    }
}

/// What a place pays in a year: the average wage, more for each step, and more where companies have more.
fn pay_of(scene: &Scene<'_>, country: CountryId, profession: u8, level: u8, public: bool, random: &mut Random) -> i64 {
    let wage = scene.economy.nations[country.index()].average_wage();
    let steps = [80, 165, 310, 640][usize::from(level)];
    let trade = [135, 120, 118, 128, 82, 105, 122, 78, 84, 88, 90, 92, 104, 112, 108][usize::from(profession)];
    let public = if public { [118, 108, 92, 74][usize::from(level)] } else { 100 };
    wage * steps / 100 * trade / 100 * public / 100 * i64::from(88 + random.below(30)) / 100
}

/// The day of the next public exam: the middle of April or of October.
fn next_exam(today: Date) -> Date {
    let (year, month, day) = today.parts();
    let (then, at) = if (month, day) < (4, 1) {
        (year, 4)
    } else if (month, day) < (10, 1) {
        (year, 10)
    } else {
        (year + 1, 4)
    };
    Date::new(then, at, 15).unwrap_or(today.plus_days(180))
}

/// Trades that a university teaches: medicine, engineering, law, technology, education, management, economics, communication, politics and research.
const TEACH: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 10, 12, 14];
/// Trades that a government does not hire: farming, industry and commerce.
const PRIVATE: [u8; 3] = [7, 8, 9];

impl crate::Lives {
    /// Openings of the month, for who looks at them.
    fn draw_openings(&mut self, scene: &Scene<'_>, career: &Career) {
        let Some(work) = &mut self.work else { return };
        let country = career.country(scene.geography);
        let rules = work_rules();
        let mut random = scene.random(stream::WORK, career.person.0);
        let reach = work.reach();
        work.openings.retain(|one| one.until > scene.day);
        for _ in 0..60 {
            if work.openings.len() >= 9 {
                break;
            }
            // Most are of the trade of the player, and some are doors to another one.
            let profession =
                if random.chance(3, 4) { work.profession } else { random.below(rules.professions.len() as u32) as u8 };
            let rule = &rules.professions[usize::from(profession)];
            let level = (i64::from(reach) + i64::from(random.below(3)) - 1).clamp(0, 3) as u8;
            let level = if profession == work.profession { level } else { level.min(1) };
            let named: Vec<u32> = scene
                .companies
                .of(country)
                .filter(|(_, company)| company.ended.is_none() && usize::from(company.sector) == rule.sector)
                .map(|(at, _)| at)
                .collect();
            let home = Place::Municipality(career.home);
            let (employer, which, place, public) = match random.below(10) {
                0 if level > 1 && matches!(profession, 2 | 3 | 5 | 6 | 13 | 14) => {
                    (employer::WORLD, [1, 7, 8, 6][random.below(4) as usize], Place::World, false)
                }
                1 | 2 if TEACH.contains(&profession) => (employer::SCHOOL, 0, home, false),
                3 | 4 if !PRIVATE.contains(&profession) => (employer::STATE, 0, home, true),
                _ => match random.pick(&named) {
                    Some(&at) => {
                        let town = scene.companies.list[at as usize].town;
                        (employer::COMPANY, at, Place::Municipality(town), false)
                    }
                    // A trade that no company of the country with a name hires has nobody to offer it.
                    None if PRIVATE.contains(&profession) => continue,
                    None => (employer::STATE, 0, home, true),
                },
            };
            let same = |one: &Opening| {
                let post = &one.post;
                (post.profession, post.level, post.employer, post.which) == (profession, level, employer, which)
            };
            if work.openings.iter().any(same) {
                continue;
            }
            let mut pay = pay_of(scene, country, profession, level, public, &mut random);
            if employer == employer::WORLD {
                // Paid in dollars of the world.
                pay = pay.max(scale(6_000_000, scene.economy.nations[country.index()].worth, sp_core::ONE));
            }
            work.next += 1;
            work.openings.push(Opening {
                number: work.next,
                post: Post { profession, level, employer, which, place, pay },
                until: scene.day.plus_days(25 + random.below(70) as i32),
                invited: false,
            });
        }
        // Who has a name and knows people is called without asking.
        let known = (work.name / 5 + work.contacts / 8).clamp(0, 260);
        if let Some(one) = work.openings.last_mut()
            && !work.retired
            && one.post.profession == work.profession
            && i64::from(random.below(1000)) < known
        {
            one.invited = true;
            one.post.pay = one.post.pay * 112 / 100;
        }
        work.openings.sort_by_key(|one| (!one.invited, one.number));
        if work.exam.is_none_or(|exam| exam.day <= scene.day) {
            let places = 20 + random.below(180);
            work.exam = Some(Exam {
                profession: work.profession,
                day: next_exam(scene.day),
                places,
                people: places * (30 + random.below(160)),
                entered: false,
            });
        }
    }

    /// A month of work: pay, how it goes, a better place or none.
    pub(crate) fn work_month(&mut self, scene: &mut Scene<'_>, career: &mut Career, governments: &Governments) {
        self.draw_openings(scene, career);
        let Some(work) = &mut self.work else { return };
        let country = career.country(scene.geography);
        let traits = scene.traits(career.person);
        let mut random = scene.random(stream::WORK, career.person.0 | 1 << 20);
        let full = governments
            .me
            .as_ref()
            .is_some_and(|me| me.governs(scene.rules) || me.level() == sp_government::Level::Nation);
        if full && work.job.is_some_and(|job| job.post.employer != employer::OWN) {
            work.leave_for_office(scene.day);
        }
        // Everything takes something from the day.
        let load = if full {
            42
        } else if governments.me.is_some() {
            22
        } else {
            0
        } + if work.job.is_some() { 26 } else { 0 }
            + i64::from(work.hours) * 6 / 10
            + if work.course.is_some() { 10 } else { 0 }
            + if career.campaign.is_some() { 18 } else { 0 };
        let rest = 100 - load + (i64::from(traits.skills[4]) - 50) / 3;
        work.energy = toward(work.energy, rest.clamp(8, 98), 3).clamp(3, 100);
        work.contacts += 1 + i64::from(traits.nature[4]) / 30 + if governments.me.is_some() { 6 } else { 0 };
        if let Some(job) = &mut work.job {
            career.savings += job.post.pay / 12 / 5;
            let rule = &work_rules().professions[usize::from(job.post.profession)];
            let goal =
                30 + i64::from(traits.skills[rule.skill]) * 5 / 10 + work.energy / 5 - i64::from(job.post.level) * 5;
            job.record = (toward(job.record, goal.clamp(5, 98), 8) + i64::from(random.below(7)) - 3).clamp(0, 100);
            work.name = (work.name + (job.record - 48) / 9).clamp(0, 1000);
            let (post, since, event, record) = (job.post, job.since, job.event, job.record);
            let closed = post.employer == employer::COMPANY
                && scene.companies.list.get(post.which as usize).is_none_or(|company| company.ended.is_some());
            let months = (scene.day.days() - job.raised.days()) / 30;
            if post.employer == employer::OWN {
                // A company of one's own follows the country, the name and the luck.
                let nation = &scene.economy.nations[country.index()];
                let wind = (nation.confidence - 950_000) / 9_000 + (record - 50) / 2 + i64::from(random.below(31)) - 14;
                job.post.pay = (post.pay + post.pay * wind / 700).max(1);
                if record < 24 && random.chance(1, 5) {
                    let before = work.close(2, scene.day);
                    tell_end(scene, career.person, country, before, event);
                }
            } else if closed || (record < 24 && random.chance(1, 4)) {
                let before = work.close(if closed { 2 } else { 1 }, scene.day);
                work.name = (work.name - if closed { 0 } else { 40 }).max(0);
                tell_end(scene, career.person, country, before, event);
            } else if months >= 22 && record > 63 && usize::from(post.level) + 1 < LEVELS && random.chance(1, 7) {
                job.post.level += 1;
                job.post.pay = job.post.pay * 158 / 100;
                (job.record, job.raised) = (56, scene.day);
                let news = News::of(EventKind::Promoted, country)
                    .because(Because::Event(event))
                    .person(career.person)
                    .with(EffectKind::Profession, i64::from(post.profession))
                    .with(EffectKind::Level, i64::from(post.level) + 1);
                job.event = scene.write(news);
            }
            let _ = since;
        }
        // Study makes somebody ready, and time takes it away.
        let study = i64::from(work.hours) * (40 + i64::from(traits.skills[3])) * work.energy.max(20) / 9_000;
        work.ready = (toward(work.ready, 150, 30) + study).clamp(0, 1000);
        if let Some((course, left)) = work.course {
            if left <= 1 {
                work.course = None;
                self.finish_course(scene, career, course);
            } else {
                work.course = Some((course, left - 1));
            }
        }
    }

    fn finish_course(&mut self, scene: &mut Scene<'_>, career: &Career, course: u8) {
        let country = career.country(scene.geography);
        let rule = &work_rules().courses[usize::from(course)];
        if let Some(player) = scene.people.player_mut() {
            match usize::try_from(rule.skill) {
                Ok(skill) => {
                    let now = i64::from(player.traits.skills[skill]);
                    player.traits.skills[skill] = (now + (110 - now) / 7).min(100) as u8;
                }
                Err(_) => player.traits.degree = (player.traits.degree + 1).min(3),
            }
        }
        let origin = scene.people.origin(career.person);
        scene.write(
            News::of(EventKind::CourseEnded, country)
                .because(Because::Event(origin))
                .person(career.person)
                .with(EffectKind::Topic, i64::from(course)),
        );
    }

    /// Interviews and exams that are today.
    pub(crate) fn work_day(&mut self, scene: &mut Scene<'_>, career: &mut Career) {
        let Some(work) = &mut self.work else { return };
        let country = career.country(scene.geography);
        if let Some(interview) = work.interview.filter(|one| one.day < scene.day.plus_days(-3) && one.answer.is_none())
        {
            // Nobody waits for who does not come.
            work.interview = None;
            work.name = (work.name - 12).max(0);
            let _ = interview;
        }
        let Some(exam) = work.exam.filter(|exam| exam.day == scene.day && exam.entered) else { return };
        let mut random = scene.random(stream::WORK, career.person.0 | 1 << 21);
        let cut = 560 + i64::from(exam.people / exam.places.max(1)) * 14 / 10;
        let result = work.ready + i64::from(random.below(181)) - 90;
        let passed = result >= cut.min(860);
        let traits_origin = scene.people.origin(career.person);
        let event = scene.write(
            News::of(EventKind::ExamTaken, country)
                .because(Because::Event(traits_origin))
                .because(Because::Of(Topic::Jobs))
                .person(career.person)
                .with(EffectKind::Profession, i64::from(exam.profession))
                .with(EffectKind::Worked, i64::from(passed))
                .with(EffectKind::Score, (result / 10).clamp(0, 100)),
        );
        work.exam = None;
        if passed {
            let pay = pay_of(scene, country, exam.profession, 1, true, &mut random);
            let place = Place::Municipality(career.home);
            work.profession = exam.profession;
            let post = Post { profession: exam.profession, level: 1, employer: employer::STATE, which: 0, place, pay };
            let _ = work.close(0, scene.day);
            work.job = Some(Job { post, since: scene.day, record: 58, raised: scene.day, asked: None, event });
            work.name = (work.name + 60).min(1000);
        }
    }

    /// Asks for a place: the interview is some days later.
    pub(crate) fn apply(
        &mut self,
        scene: &mut Scene<'_>,
        career: &Career,
        governments: &Governments,
        number: u32,
    ) -> Result<EventId, Refusal> {
        let country = career.country(scene.geography);
        let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
        let opening = *work.openings.iter().find(|one| one.number == number).ok_or(Refusal::Gone)?;
        if governments.me.as_ref().is_some_and(|me| me.governs(scene.rules)) {
            return Err(Refusal::NotNow);
        }
        if opening.post.employer == employer::COMPANY && work.away.is_some_and(|until| until > scene.day) {
            return Err(Refusal::NotNow);
        }
        if work.interview.is_some() {
            return Err(Refusal::Already);
        }
        let mut random = scene.random(stream::WORK, number | 1 << 22);
        let origin = scene.people.origin(career.person);
        let with = scene.people.invent(scene.geography, country, (38, 66), scene.day, origin, &mut random);
        work.interview = Some(Interview {
            opening,
            day: scene.day.plus_days(4 + random.below(9) as i32),
            question: random.below(work_rules().questions.len() as u32) as u8,
            answer: None,
            with,
        });
        Ok(origin)
    }

    /// Answers in the interview, and hears yes or no.
    pub(crate) fn answer(&mut self, scene: &mut Scene<'_>, career: &Career, choice: u8) -> Result<EventId, Refusal> {
        let country = career.country(scene.geography);
        let traits = scene.traits(career.person);
        let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
        let interview = work.interview.take().ok_or(Refusal::Gone)?;
        let question = &work_rules().questions[usize::from(interview.question)];
        let Some(said) = question.answers.get(usize::from(choice)) else {
            work.interview = Some(interview);
            return Err(Refusal::OutOfLimits);
        };
        let post = interview.opening.post;
        let skill = (i64::from(traits.skills[said.skill]) - 50) / 4;
        let chance = (work.chance_of(&traits, &interview.opening) + said.points + skill).clamp(1, 97);
        let mut random = scene.random(stream::WORK, interview.opening.number | 1 << 23);
        let yes = i64::from(random.below(100)) < chance;
        let origin = scene.people.origin(career.person);
        work.openings.retain(|one| one.number != interview.opening.number);
        let event = scene.write(
            News::of(EventKind::Hired, country)
                .because(Because::Event(origin))
                .because(Because::Of(Topic::Jobs))
                .person(career.person)
                .person(interview.with)
                .with(EffectKind::Profession, i64::from(post.profession))
                .with(EffectKind::Level, i64::from(post.level))
                .with(EffectKind::Worked, i64::from(yes)),
        );
        if yes {
            let _ = work.close(0, scene.day);
            work.profession = post.profession;
            work.job = Some(Job { post, since: scene.day, record: 52, raised: scene.day, asked: None, event });
        } else {
            work.contacts += 3;
        }
        Ok(event)
    }

    /// Asks for a better pay, once in a year. A good year helps, and asking after a bad one does not.
    pub(crate) fn ask_raise(&mut self, scene: &mut Scene<'_>, career: &Career) -> Result<EventId, Refusal> {
        let country = career.country(scene.geography);
        let traits = scene.traits(career.person);
        let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
        let name = work.name;
        let job = work.job.as_mut().filter(|job| job.post.employer != employer::OWN).ok_or(Refusal::Gone)?;
        if job.asked.unwrap_or(job.since).plus_days(330) > scene.day {
            return Err(Refusal::NotNow);
        }
        let mut random = scene.random(stream::WORK, career.person.0 | 1 << 24);
        let chance = (job.record - 30 + name / 25 + (i64::from(traits.skills[1]) - 50) / 2).clamp(4, 90);
        let yes = i64::from(random.below(100)) < chance;
        job.asked = Some(scene.day);
        if yes {
            job.post.pay = job.post.pay * (106 + i64::from(random.below(9))) / 100;
        } else {
            job.record = (job.record - 4).max(0);
        }
        Ok(scene.write(
            News::of(EventKind::RaiseAsked, country)
                .because(Because::Event(job.event))
                .person(career.person)
                .with(EffectKind::Profession, i64::from(job.post.profession))
                .with(EffectKind::Level, i64::from(job.post.level))
                .with(EffectKind::Worked, i64::from(yes)),
        ))
    }

    /// Leaves a job.
    pub(crate) fn quit(&mut self, scene: &mut Scene<'_>, career: &Career) -> Result<EventId, Refusal> {
        let country = career.country(scene.geography);
        let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
        let event = work.job.map(|job| job.event).ok_or(Refusal::Gone)?;
        let before = work.close(0, scene.day);
        Ok(tell_end(scene, career.person, country, before, event))
    }

    /// Opens a company with one's own money.
    pub(crate) fn open_business(
        &mut self,
        scene: &mut Scene<'_>,
        career: &mut Career,
        governments: &Governments,
    ) -> Result<EventId, Refusal> {
        let country = career.country(scene.geography);
        if governments.me.as_ref().is_some_and(|me| me.governs(scene.rules)) {
            return Err(Refusal::NotNow);
        }
        let wage = scene.economy.nations[country.index()].average_wage();
        let work = self.work.as_mut().ok_or(Refusal::NoOffice)?;
        if work.job.is_some_and(|job| job.post.employer == employer::OWN) {
            return Err(Refusal::Already);
        }
        let cost = wage * 2;
        if career.savings < cost {
            return Err(Refusal::NoMoney);
        }
        career.savings -= cost;
        let origin = scene.people.origin(career.person);
        let event = scene.write(
            News::of(EventKind::BusinessOpened, country)
                .because(Because::Event(origin))
                .because(Because::Of(Topic::Production))
                .person(career.person)
                .with(EffectKind::Profession, i64::from(work.profession))
                .with(EffectKind::Cents, cost),
        );
        let _ = work.close(0, scene.day);
        let post = Post {
            profession: work.profession,
            level: 2,
            employer: employer::OWN,
            which: 0,
            place: Place::Municipality(career.home),
            pay: wage,
        };
        work.job = Some(Job { post, since: scene.day, record: 50, raised: scene.day, asked: None, event });
        Ok(event)
    }
}

fn tell_end(
    scene: &mut Scene<'_>,
    person: PersonId,
    country: CountryId,
    before: Option<Before>,
    cause: EventId,
) -> EventId {
    let Some(before) = before else { return cause };
    scene.write(
        News::of(EventKind::JobLost, country)
            .because(Because::Event(cause))
            .because(Because::Of(Topic::Jobs))
            .person(person)
            .with(EffectKind::Profession, i64::from(before.post.profession))
            .with(EffectKind::Level, i64::from(before.post.level))
            .with(EffectKind::Choice, i64::from(before.how)),
    )
}
