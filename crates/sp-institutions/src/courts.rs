//! Courts: how free, how fast and how full they are, what the highest one thinks, and the rules it lets stand (LEI-06, LEI-08, LEI-15).

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, PersonId, Topic, codec, scale, toward,
};
use sp_geopolitics::state::regime;

use crate::{Hands, Institutions};

/// The smallest and the largest number of judges of a highest court.
const JUDGES: [u32; 2] = [7, 11];
/// The areas of the laws.
pub const AREAS: usize = 12;
/// Days that the player has to name a judge.
const TO_NAME: i32 = 75;

/// A rule of a country that somebody took to the highest court.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Challenge {
    pub number: u32,
    pub law: u16,
    /// The kind of rule: a decree falls more.
    pub kind: u8,
    /// 0 the opposition, 1 the prosecutors and 2 the player.
    pub by: u8,
    pub since: Date,
    pub due: Date,
    /// The event that made the rule.
    pub event: EventId,
}

codec!(Challenge { number, law, kind, by, since, due, event });

/// What the highest court said about a rule, which weighs on the next ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ruling {
    pub law: u16,
    pub kept: bool,
    pub day: Date,
    pub event: EventId,
}

codec!(Ruling { law, kept, day, event });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Courts {
    /// All from 0 to 100: free from who governs, fast, prisons full, defenders for who cannot pay, and rights that hold.
    pub independence: i64,
    pub speed: i64,
    pub crowding: i64,
    pub defenders: i64,
    pub rights: i64,
    /// Of each judge, from -100 (stops governments) to 100 (lets them go on).
    pub judges: Vec<i16>,
    pub chief: PersonId,
    /// A chair without a judge, until when it waits, and who could take it.
    pub vacancy: Option<Date>,
    pub names: Vec<(PersonId, i16)>,
    /// What was said before in each area, from -100 (rules fell) to 100 (rules stood).
    pub precedents: Vec<i16>,
    pub challenges: Vec<Challenge>,
    pub rulings: Vec<Ruling>,
    /// Cases that wait: elections, work and crime, for each 1000 people.
    pub waiting: [i64; 3],
}

codec!(Courts {
    independence,
    speed,
    crowding,
    defenders,
    rights,
    judges,
    chief,
    vacancy,
    names,
    precedents,
    challenges,
    rulings,
    waiting
});

impl Courts {
    pub fn new(hands: &mut Hands<'_, '_>, country: CountryId, began: EventId) -> Self {
        let scene = &mut hands.scene;
        let mut random = scene.random(stream::COURTS, country.0);
        let chief = scene.people.invent(scene.geography, country, (54, 74), scene.day, began, &mut random);
        let count = JUDGES[0] + 2 * random.below((JUDGES[1] - JUDGES[0]) / 2 + 1);
        let judges = (0..count).map(|_| (random.below(141) as i32 - 70) as i16).collect();
        let mut courts = Self {
            independence: 0,
            speed: 0,
            crowding: 0,
            defenders: 0,
            rights: 0,
            judges,
            chief,
            vacancy: None,
            names: Vec::new(),
            precedents: vec![0; AREAS],
            challenges: Vec::new(),
            rulings: Vec::new(),
            waiting: [0; 3],
        };
        let goals = courts.goals(hands, country);
        [courts.independence, courts.speed, courts.crowding, courts.defenders, courts.rights] = goals;
        courts
    }

    /// Where each number goes with the country as it is today.
    fn goals(&self, hands: &Hands<'_, '_>, country: CountryId) -> [i64; 5] {
        let scene = &hands.scene;
        let climate = &scene.society.climates[country.index()];
        let nation = &scene.economy.nations[country.index()];
        let posture = &hands.affairs.postures[country.index()];
        // Product by person, in thousands of dollars, says what a state can pay.
        let rich = (scale(nation.year(), ONE, nation.worth.max(1)) / nation.people.max(1) / 100_000).clamp(0, 90);
        let free = match posture.regime {
            regime::VOTES => 26,
            regime::JUNTA => -22,
            _ => 0,
        };
        let independence = climate.trust * 4 / 100 + free + rich / 4 + 8;
        // Homicides for each hundred thousand people.
        let violence = i64::from(climate.average.violence) / 100;
        let speed = 20 + rich * 5 / 10 + climate.trust / 60 - violence / 2;
        let crowding = 92 + violence - rich / 2;
        let defenders = 18 + rich * 7 / 10 + climate.trust / 70;
        let rights = independence * 6 / 10 + free + climate.trust / 40 + 14;
        [
            independence.clamp(4, 96),
            speed.clamp(6, 90),
            crowding.clamp(30, 190),
            defenders.clamp(5, 95),
            rights.clamp(4, 97),
        ]
    }

    /// How the highest court is, from -100 to 100.
    pub fn mood(&self) -> i64 {
        self.judges.iter().map(|&one| i64::from(one)).sum::<i64>() / self.judges.len().max(1) as i64
    }

    /// The chance, from 0 to 100, that a rule falls in the highest court.
    pub fn falls(&self, rules: &sp_government::Rules, law: u16, kind: u8) -> i64 {
        let Some(line) = rules.law(law) else { return 0 };
        let decree = rules.kind(kind).is_some_and(|kind| kind.houses == 0);
        let before = i64::from(self.precedents.get(line.area).copied().unwrap_or(0));
        let rigid = rules.kind(kind).is_some_and(|kind| kind.majority > 550_000);
        let chance = line.risk * 7 / 10 + if decree { 22 } else { 0 } - self.mood() / 3 - before / 4
            + (self.independence - 50) / 3
            - if rigid { 24 } else { 0 };
        chance.clamp(3, 92)
    }

    pub fn fits(&self, people: usize, next: EventId) -> bool {
        let part = |value: i64| (0..=200).contains(&value);
        [self.independence, self.speed, self.crowding, self.defenders, self.rights].into_iter().all(part)
            && (3..=15).contains(&self.judges.len())
            && self.chief.index() < people
            && self.names.iter().all(|(person, _)| person.index() < people)
            && self.precedents.len() == AREAS
            && self.challenges.iter().all(|one| one.event < next)
            && self.rulings.iter().all(|one| one.event < next)
    }
}

impl Institutions {
    /// A month of the courts of every country.
    pub fn courts_month(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let at = country.index();
            let goals = self.courts[at].goals(hands, country);
            let mut random = hands.scene.random(stream::COURTS, country.0 | 1 << 28);
            let courts = &mut self.courts[at];
            courts.independence = toward(courts.independence, goals[0], 30);
            courts.speed = toward(courts.speed, goals[1], 24);
            courts.crowding = toward(courts.crowding, goals[2], 24);
            courts.defenders = toward(courts.defenders, goals[3], 24);
            courts.rights = toward(courts.rights, goals[4], 18);
            let violence = i64::from(hands.scene.society.climates[at].average.violence) / 100;
            courts.waiting = [
                (6 - courts.speed / 20).max(1),
                (48 - courts.speed / 3).max(4),
                (30 + violence / 2 - courts.speed / 4).max(3),
            ];
            for before in &mut courts.precedents {
                *before = (i32::from(*before) * 99 / 100) as i16;
            }
            if !hands.scene.people.is_alive(courts.chief) {
                let origin = hands.scene.memory.of(Some(country), Topic::Justice);
                courts.chief = hands.scene.people.invent(
                    hands.scene.geography,
                    country,
                    (54, 72),
                    hands.scene.day,
                    origin,
                    &mut random,
                );
            }
            // A judge leaves once in about a year and a half.
            if courts.vacancy.is_none() && random.chance(1, 18) {
                self.open_chair(hands, country, &mut random);
            }
        }
    }

    /// Three names for a chair. Who governs chooses, and the player can.
    fn open_chair(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, random: &mut sp_core::Random) {
        let courts = &mut self.courts[country.index()];
        courts.judges.remove(random.below(courts.judges.len() as u32) as usize);
        courts.vacancy = Some(hands.scene.day.plus_days(TO_NAME));
        courts.names.clear();
        if !hands.governments.is_mine(country) {
            courts.vacancy = Some(hands.scene.day.plus_days(20));
            return;
        }
        let origin = hands.scene.memory.of(Some(country), Topic::Justice);
        for side in [-45, 5, 62] {
            let person =
                hands.scene.people.invent(hands.scene.geography, country, (46, 68), hands.scene.day, origin, random);
            courts.names.push((person, (side + random.below(31) as i32 - 15) as i16));
        }
    }

    /// Somebody takes the chair. `choice` is the position among the names.
    pub(crate) fn name_judge(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, choice: usize) -> EventId {
        let mut random = hands.scene.random(stream::COURTS, country.0 | 1 << 27);
        let origin = hands.scene.memory.of(Some(country), Topic::Government);
        let courts = &mut self.courts[country.index()];
        let (person, lean) = courts.names.get(choice).copied().unwrap_or_else(|| {
            let person = hands.scene.people.invent(
                hands.scene.geography,
                country,
                (46, 68),
                hands.scene.day,
                origin,
                &mut random,
            );
            // Governments prefer who does not get in the way, and free courts let them choose less.
            let lean = 34 - courts.independence / 3 + i64::from(random.below(111)) - 55;
            (person, lean.clamp(-95, 95) as i16)
        });
        courts.judges.push(lean);
        courts.vacancy = None;
        courts.names.clear();
        // Somebody chosen only to help is seen as that.
        courts.independence = (courts.independence - i64::from(lean.max(40) - 40) / 9).max(4);
        hands.scene.write(
            News::of(EventKind::JudgeNamed, country)
                .because(Because::Of(Topic::Government))
                .because(Because::Of(Topic::Justice))
                .about(Topic::Justice)
                .person(person)
                .with(EffectKind::Score, i64::from(lean)),
        )
    }

    /// Takes a rule of a country to the highest court.
    pub(crate) fn challenge(
        &mut self,
        hands: &Hands<'_, '_>,
        country: CountryId,
        (law, kind, event): (u16, u8, EventId),
        by: u8,
    ) {
        self.next += 1;
        let mut random = hands.scene.random(stream::COURTS, self.next | 1 << 26);
        let courts = &mut self.courts[country.index()];
        let days = 3_600 / (courts.speed + 20) + i64::from(random.below(30));
        courts.challenges.push(Challenge {
            number: self.next,
            law,
            kind,
            by,
            since: hands.scene.day,
            due: hands.scene.day.plus_days(days as i32),
            event,
        });
    }

    /// Rules of today that somebody does not accept.
    pub(crate) fn hear_laws(&mut self, hands: &Hands<'_, '_>, country: CountryId, law: u16) {
        // What holds only for some weeks is looked at by the parliament first.
        let laws = &hands.governments.nations[country.index()].laws;
        let Some(line) = laws.iter().find(|line| line.law == law && line.until.is_none()) else {
            return;
        };
        let (kind, event) = (line.kind, line.event);
        let falls = self.courts[country.index()].falls(hands.scene.rules, law, kind);
        let decree = hands.scene.rules.kind(kind).is_some_and(|kind| kind.houses == 0);
        let mut random = hands.scene.random(stream::COURTS, country.0 | u32::from(law) << 10 | 1 << 25);
        if random.chance((falls / 3 + if decree { 22 } else { 0 }) as u32, 100) {
            self.challenge(hands, country, (law, kind, event), u8::from(random.chance(1, 3)));
        }
    }

    /// The highest court decides what is due today.
    pub fn judge_rules(&mut self, hands: &mut Hands<'_, '_>) {
        let today = hands.scene.day;
        for at in 0..self.courts.len() {
            let country = CountryId::from_index(at);
            if self.courts[at].vacancy.is_some_and(|until| until <= today) {
                self.name_judge(hands, country, usize::MAX);
            }
            while let Some(position) = self.courts[at].challenges.iter().position(|one| one.due <= today) {
                let one = self.courts[at].challenges.remove(position);
                // It may have been changed or ended by who made it.
                if !hands.governments.nations[at].laws.iter().any(|line| line.event == one.event) {
                    continue;
                }
                let falls = self.courts[at].falls(hands.scene.rules, one.law, one.kind);
                let mut random = hands.scene.random(stream::COURTS, one.number | 1 << 24);
                let kept = !random.chance(falls as u32, 100);
                let news = News::of(EventKind::CourtDecided, country)
                    .because(Because::Event(one.event))
                    .because(Because::Of(Topic::Justice))
                    .about(Topic::Justice)
                    .person(self.courts[at].chief)
                    .with(EffectKind::Law, one.law.into())
                    .with(EffectKind::Worked, i64::from(kept));
                let event = hands.scene.write(news);
                if !kept {
                    hands.governments.nations[at].strike(hands.scene, country, one.law);
                }
                let courts = &mut self.courts[at];
                if let Some(before) = hands.scene.rules.law(one.law).and_then(|law| courts.precedents.get_mut(law.area))
                {
                    *before = (i32::from(*before) + if kept { 16 } else { -16 }).clamp(-90, 90) as i16;
                }
                courts.rulings.insert(0, Ruling { law: one.law, kept, day: today, event });
                courts.rulings.truncate(10);
            }
        }
    }
}
