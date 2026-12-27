//! The path of a law, from who proposes it to who regulates it, and what it moves once it holds (LEI-01 to LEI-05, LEI-12).

use sp_core::codec;
use sp_core::random::stream;
use sp_core::{CountryId, Date, EventId, ONE, PersonId, Place, Random, Seed, scale, toward};

use crate::parliament::{Motion, Parliament, Tally, streets};
use crate::rules::{CROWDS, Kind, Law, Lever, Rules};

/// The steps everybody sees, in order.
pub const STAGES: [&str; 10] = [
    "problem",
    "draft",
    "introduction",
    "analysis",
    "committees",
    "negotiation",
    "vote",
    "approval",
    "sanction",
    "regulation",
];
pub const ANALYSIS: u8 = 3;
pub const COMMITTEES: u8 = 4;
pub const NEGOTIATION: u8 = 5;
pub const VOTE: u8 = 6;
pub const SANCTION: u8 = 8;
pub const REGULATION: u8 = 9;
/// Days a provisional measure holds without a vote.
const PROVISIONAL: i32 = 120;

/// A law on its way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bill {
    pub number: u32,
    pub law: u16,
    pub kind: u8,
    /// Where it will hold: a country, a region or a town.
    pub place: Place,
    /// Of each parameter, what it is today and what it will be, in thousandths.
    pub before: Vec<i64>,
    pub values: Vec<i64>,
    pub author: PersonId,
    /// The party that brought it. `None` came from who governs.
    pub party: Option<u8>,
    pub stage: u8,
    /// The house that votes, or voted last.
    pub house: u8,
    pub since: Date,
    /// When the next step happens.
    pub due: Date,
    /// What each party was promised, in points.
    pub offers: Vec<i16>,
    pub tallies: [Tally; 2],
    /// The committees changed it.
    pub amended: bool,
    /// The event of the proposal.
    pub event: EventId,
}

codec!(Bill {
    number,
    law,
    kind,
    place,
    before,
    values,
    author,
    party,
    stage,
    house,
    since,
    due,
    offers,
    tallies,
    amended,
    event
});

/// A law that holds. One that nobody ever changed is not here: the country is where the data says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InForce {
    pub law: u16,
    pub kind: u8,
    pub values: Vec<i64>,
    pub before: Vec<i64>,
    /// How much of the change is already felt, in millionths.
    pub felt: i64,
    pub since: Date,
    /// A provisional measure stops holding on this day.
    pub until: Option<Date>,
    pub party: Option<u8>,
    pub event: EventId,
}

codec!(InForce { law, kind, values, before, felt, since, until, party, event });

/// How a bill ended or moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Moved,
    Voted {
        house: u8,
        tally: Tally,
        passed: bool,
    },
    Rejected,
    /// It waits for who governs.
    Waits,
    Holds,
}

/// How much of its range each parameter moves, in thousandths, with the sign of more or less of the law.
pub fn shares(law: &Law, before: &[i64], values: &[i64]) -> Vec<i64> {
    law.parameters
        .iter()
        .zip(before.iter().zip(values))
        .map(|(parameter, (&before, &value))| scale(value - before, 1000, parameter.most - parameter.least))
        .collect()
}

/// How much more or less of the law it is as a whole, from -1000 to 1000.
pub fn push(law: &Law, shares: &[i64]) -> i64 {
    let moved: Vec<i64> = law
        .parameters
        .iter()
        .zip(shares)
        .filter(|&(_, &share)| share != 0)
        .map(|(parameter, &share)| if parameter.against { -share } else { share })
        .collect();
    if moved.is_empty() { 0 } else { moved.iter().sum::<i64>() / moved.len() as i64 }
}

/// The values of a law nobody changed.
pub fn starting(law: &Law) -> Vec<i64> {
    law.parameters.iter().map(|parameter| parameter.start).collect()
}

/// Values inside the limits of the law and on its steps, or what is wrong with them.
pub fn check(law: &Law, values: &[i64]) -> Result<Vec<i64>, &'static str> {
    if values.len() != law.parameters.len() {
        return Err("This law has another number of parameters.");
    }
    values
        .iter()
        .zip(&law.parameters)
        .map(|(&value, parameter)| {
            if !(parameter.least..=parameter.most).contains(&value) {
                return Err("One of the values is out of the limits of this law.");
            }
            let steps = (value - parameter.least + parameter.step / 2) / parameter.step;
            Ok((parameter.least + steps * parameter.step).min(parameter.most))
        })
        .collect()
}

impl InForce {
    /// Where each parameter is today: what was decided yesterday is not felt at once.
    pub fn now(&self) -> Vec<i64> {
        self.before
            .iter()
            .zip(&self.values)
            .map(|(&before, &value)| before + scale(value - before, self.felt, ONE))
            .collect()
    }

    pub fn month(&mut self, law: &Law) {
        // After `delay` months most of it is felt.
        self.felt = toward(self.felt, ONE, (law.delay * 2 / 5).max(1));
        if self.felt > 985_000 {
            self.felt = ONE;
        }
    }
}

/// What the laws of a place move today against its first day.
pub fn effects(rules: &Rules, in_force: &[InForce]) -> [i64; Lever::COUNT] {
    let mut sums = [0; Lever::COUNT];
    for line in in_force {
        let Some(law) = rules.law(line.law) else { continue };
        for (parameter, value) in law.parameters.iter().zip(line.now()) {
            for &(lever, full) in &parameter.effects {
                sums[lever as usize] += scale(full, value - parameter.start, parameter.most - parameter.least);
            }
        }
    }
    sums
}

/// The same for the mood of each group, in thousandths. People get used to what is old, so only the change counts.
pub fn moods(law: &Law, shares: &[i64]) -> [i64; CROWDS] {
    let mut sums = [0; CROWDS];
    for (parameter, &share) in law.parameters.iter().zip(shares) {
        for (sum, mood) in sums.iter_mut().zip(parameter.moods) {
            *sum += mood * share / 1000;
        }
    }
    sums
}

/// What a bill needs from the world to move.
pub struct Floor<'a> {
    pub rules: &'a Rules,
    pub parliament: &'a Parliament,
    pub seed: Seed,
    pub country: CountryId,
    pub day: Date,
    pub approval: i64,
    pub sizes: [i64; CROWDS],
}

impl Bill {
    #[expect(clippy::too_many_arguments, reason = "a bill is born with all of it")]
    pub fn new(
        number: u32,
        law: &Law,
        kind: &Kind,
        place: Place,
        before: Vec<i64>,
        values: Vec<i64>,
        author: PersonId,
        party: Option<u8>,
        day: Date,
        event: EventId,
    ) -> Self {
        let voted = kind.houses > 0;
        Self {
            number,
            law: law.number,
            kind: kind.number,
            place,
            before,
            values,
            author,
            party,
            stage: ANALYSIS,
            house: 0,
            since: day,
            due: day.plus_days(i32::from(kind.days[0].max(1))),
            offers: Vec::new(),
            tallies: [Tally::default(); 2],
            amended: false,
            event,
        }
        .with(voted)
    }

    fn with(mut self, voted: bool) -> Self {
        if !voted {
            // An act of who governs goes from the analysis to the regulation.
            self.house = 1;
        }
        self
    }

    pub fn author_at(&self, parliament: &Parliament) -> Option<usize> {
        self.party.and_then(|kind| parliament.parties.iter().position(|party| party.kind == kind))
    }

    /// What the members will vote on.
    pub fn motion<'a>(&'a self, law: &'a Law, floor: &Floor<'_>) -> Motion<'a> {
        let shares = shares(law, &self.before, &self.values);
        Motion {
            law,
            push: push(law, &shares),
            author: self.author_at(floor.parliament),
            offers: &self.offers,
            approval: floor.approval,
            streets: streets(law, &shares, &floor.sizes),
            number: self.number,
        }
    }

    /// The votes as they are today.
    pub fn count(&self, floor: &Floor<'_>, house: usize) -> Vec<Tally> {
        let Some(law) = floor.rules.law(self.law) else { return Vec::new() };
        floor.parliament.count(floor.rules, floor.seed, floor.country, house, &self.motion(law, floor))
    }

    fn wait(&mut self, stage: u8, days: u16, today: Date) {
        self.stage = stage;
        self.due = today.plus_days(i32::from(days.max(1)));
    }

    /// The next step, when its day comes.
    pub fn advance(&mut self, floor: &Floor<'_>) -> Step {
        let (Some(law), Some(kind)) = (floor.rules.law(self.law), floor.rules.kind(self.kind)) else {
            return Step::Rejected;
        };
        let today = floor.day;
        match self.stage {
            ..=ANALYSIS if kind.houses == 0 => {
                self.wait(REGULATION, kind.days[5], today);
                Step::Moved
            }
            ..=ANALYSIS => {
                self.wait(COMMITTEES, kind.days[1], today);
                Step::Moved
            }
            COMMITTEES => {
                self.amend(law, kind, floor);
                self.wait(NEGOTIATION, kind.days[2], today);
                Step::Moved
            }
            NEGOTIATION => {
                self.wait(VOTE, kind.days[3], today);
                Step::Moved
            }
            VOTE => {
                let house = self.house;
                let motion = self.motion(law, floor);
                let tally =
                    floor.parliament.vote(floor.rules, floor.seed, floor.country, usize::from(house), &motion, today);
                let passed = tally.passes(kind.majority);
                self.tallies[usize::from(house)] = tally;
                if passed && house == 0 && kind.houses > 1 && floor.parliament.members(1) > 0 {
                    self.house = 1;
                    self.wait(VOTE, kind.days[3] * 2, today);
                } else if passed && kind.sanction {
                    self.wait(SANCTION, kind.days[4], today);
                } else if passed {
                    self.wait(REGULATION, kind.days[5], today);
                }
                Step::Voted { house, tally, passed }
            }
            SANCTION => Step::Waits,
            _ => Step::Holds,
        }
    }

    /// The committees meet in the middle when the text has too few friends.
    fn amend(&mut self, law: &Law, kind: &Kind, floor: &Floor<'_>) {
        let tally = self.count(floor, 0).iter().fold(Tally::default(), |a, b| Tally {
            yes: a.yes + b.yes,
            open: a.open + b.open,
            no: a.no + b.no,
        });
        let mut random = Random::new(floor.seed, stream::LAWS, self.number | 1 << 30, floor.day);
        if tally.passes(kind.majority) || !random.chance(3, 5) {
            return;
        }
        let less = 15 + i64::from(random.below(26));
        for ((value, before), parameter) in self.values.iter_mut().zip(&self.before).zip(&law.parameters) {
            let moved = *value - (*value - before) * less / 100;
            *value = parameter.least + (moved - parameter.least + parameter.step / 2) / parameter.step * parameter.step;
        }
        self.amended = true;
    }

    /// Signed: only the regulation is missing.
    pub fn sign(&mut self, kind: &Kind, today: Date) {
        self.wait(REGULATION, kind.days[5], today);
    }

    /// The law it becomes. A provisional measure holds before the vote, for some months.
    pub fn becomes(&self, today: Date, event: EventId, provisional: bool) -> InForce {
        InForce {
            law: self.law,
            kind: self.kind,
            values: self.values.clone(),
            before: self.before.clone(),
            felt: 0,
            since: today,
            until: provisional.then(|| today.plus_days(PROVISIONAL)),
            party: self.party,
            event,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::rules;

    fn law(id: &str) -> &'static Law {
        rules().laws.iter().find(|law| law.id == id).unwrap()
    }

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    fn bill(id: &str, kind: &str, values: Vec<i64>) -> Bill {
        let law = law(id);
        let kind = rules().kind_called(kind).unwrap();
        let place = Place::Country(CountryId(3));
        Bill::new(1, law, kind, place, starting(law), values, PersonId(0), None, day("2026-03-01"), EventId(0))
    }

    fn parliament() -> Parliament {
        let mut parliament = Parliament::new(
            rules(),
            Seed::new(7),
            CountryId(3),
            "BR",
            203_000_000,
            Some(day("2022-10-02")),
            day("2026-01-01"),
        );
        for party in &mut parliament.parties {
            (party.inside, party.bond) = (true, 900);
        }
        parliament
    }

    fn floor(parliament: &Parliament, day: Date) -> Floor<'_> {
        Floor {
            rules: rules(),
            parliament,
            seed: Seed::new(7),
            country: CountryId(3),
            day,
            approval: 600_000,
            sizes: [1000; 8],
        }
    }

    #[test]
    fn an_ordinary_law_goes_through_every_step_and_both_houses() {
        let parliament = parliament();
        let mut bill = bill("minimum-wage", "ordinary", vec![48_000]);
        let mut seen = Vec::new();
        for _ in 0..12 {
            let today = bill.due;
            let step = bill.advance(&floor(&parliament, today));
            seen.push((bill.stage, bill.house));
            match step {
                Step::Waits => bill.sign(rules().kind(bill.kind).unwrap(), today),
                Step::Holds => break,
                Step::Voted { passed, tally, .. } => assert!(passed, "{tally:?}"),
                _ => {}
            }
        }
        assert_eq!(seen.first(), Some(&(COMMITTEES, 0)));
        assert!(seen.contains(&(NEGOTIATION, 0)) && seen.contains(&(VOTE, 1)) && seen.contains(&(SANCTION, 1)));
        assert_eq!(seen.last(), Some(&(REGULATION, 1)));
        assert_eq!((bill.tallies[0].all(), bill.tallies[1].all()), (513, 81));
        assert!(bill.since.days() + 100 < bill.due.days(), "it takes months");
    }

    #[test]
    fn a_decree_needs_no_vote() {
        let parliament = parliament();
        let mut bill = bill("tariffs", "decree", vec![150_000]);
        assert_eq!(bill.advance(&floor(&parliament, bill.due)), Step::Moved);
        assert_eq!(bill.advance(&floor(&parliament, bill.due)), Step::Holds);
        assert_eq!(bill.tallies[0], Tally::default());
    }

    #[test]
    fn a_law_is_felt_little_by_little_and_undone_by_its_repeal() {
        let law = law("minimum-wage");
        let mut line = bill("minimum-wage", "ordinary", vec![53_000]).becomes(day("2026-09-01"), EventId(1), false);
        let wages = |line: &InForce| effects(rules(), std::slice::from_ref(line))[Lever::Wages as usize];
        assert_eq!(wages(&line), 0);
        line.month(law);
        let first = wages(&line);
        (0..30).for_each(|_| line.month(law));
        // Eleven points of a range of fifty-five.
        assert_eq!(wages(&line), 9_000);
        assert!(first > 0 && first < 9_000);
        let back = InForce { before: line.now(), values: starting(law), felt: ONE, ..line };
        assert_eq!(wages(&back), 0);
    }

    #[test]
    fn values_stay_inside_the_limits_and_on_the_steps() {
        let law = law("spending-limit");
        assert_eq!(check(law, &[2_240]), Ok(vec![2_000]));
        assert!(check(law, &[7_000]).is_err() && check(law, &[]).is_err());
        assert_eq!(push(law, &shares(law, &[6_000], &[3_000])), 500, "less growth is more of the limit");
    }
}
