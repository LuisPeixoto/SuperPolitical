//! What each country knows how to make (MUN-07, SOC-15): research goes on at the frontier, spreads with trade and schools, makes work produce more and
//! takes some jobs away.

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, News, ONE, PersonId, Topic, codec, part, ratio, scale,
    toward,
};
use sp_economy::{Area, Sector};
use sp_institutions::Hands;

use crate::Progress;
use crate::rules::{TECHNOLOGIES, progress_rules};

/// Something a country knows how to do.
pub const MASTERED: i64 = 1000;
/// Months until all that something new gives is felt.
const FELT: i64 = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Knowhow {
    /// How much of each technology the country has, from 0 to 1000.
    pub levels: Vec<i64>,
    /// Since when it has each one, to spread what it gives.
    pub since: Vec<Option<Date>>,
    /// What the government chose to push. The others go on alone, slower.
    pub picks: Vec<u8>,
    /// Research of the government and of companies, over a year of production, in millionths.
    pub invest: i64,
    /// People who research.
    pub people: i64,
    /// How many of a thousand young people have a grant, and study in a technical school.
    pub grants: i64,
    pub technical: i64,
    /// Money to bring back who left.
    pub back: bool,
    /// People with a degree who left in the last year, and to which countries the most.
    pub left: i64,
    pub went: Vec<(CountryId, i64)>,
    /// Patents of the last year and of the one before.
    pub patents: [i64; 2],
    /// The strength of science against the best country, from 0 to 100, and its place in the world.
    pub mark: i64,
    pub place: u16,
}

codec!(Knowhow { levels, since, picks, invest, people, grants, technical, back, left, went, patents, mark, place });

/// The first country to master something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct First {
    pub country: CountryId,
    pub day: Date,
    pub event: EventId,
}

codec!(First { country, day, event });

/// Product by person in thousands of dollars.
pub fn richness(hands: &Hands<'_, '_>, country: CountryId) -> i64 {
    let nation = &hands.scene.economy.nations[country.index()];
    (scale(nation.year(), ONE, nation.worth.max(1)) / nation.people.max(1) / 100_000).clamp(0, 140)
}

/// What a country puts in research when nobody changes it: richer countries more, in millionths of what they produce.
pub fn usual_invest(rich: i64, public: i64) -> i64 {
    (1_500 + rich * 280 + public * 2).clamp(500, 48_000)
}

impl Knowhow {
    pub fn new(hands: &Hands<'_, '_>, country: CountryId) -> Self {
        let rich = richness(hands, country);
        let mut random = hands.scene.random(stream::SCIENCE, country.0);
        let nation = &hands.scene.economy.nations[country.index()];
        let public = ratio(nation.areas[Area::Science.index()], nation.year().max(1));
        let invest = usual_invest(rich, public);
        let size = (nation.people / 1_000_000).clamp(0, 400);
        let levels = progress_rules()
            .technologies
            .iter()
            .map(|one| {
                let start = match one.column {
                    0 => rich * 9 + invest / 90 + size,
                    1 => rich * 3 + invest / 260 - 60,
                    _ => rich - 30,
                };
                (start + i64::from(random.below(160)) - 80)
                    .clamp(0, if one.column == 0 { 790 + i64::from(random.below(140)) } else { 900 })
            })
            .collect();
        Self {
            levels,
            since: vec![None; TECHNOLOGIES],
            picks: Vec::new(),
            invest,
            people: 0,
            grants: (rich * 5 + 20).clamp(5, 420),
            technical: (rich * 6 + 40).clamp(20, 480),
            back: false,
            left: 0,
            went: Vec::new(),
            patents: [0, 0],
            mark: 0,
            place: 0,
        }
    }

    pub fn has(&self, at: usize) -> bool {
        self.levels.get(at).is_some_and(|&level| level >= MASTERED)
    }

    /// Whether everything a technology needs is there.
    pub fn may(&self, at: usize) -> bool {
        let rules = progress_rules();
        rules.technologies[at].needs.iter().all(|need| rules.technology(need).is_some_and(|need| self.has(need)))
    }

    pub fn fits(&self, countries: usize) -> bool {
        self.levels.len() == TECHNOLOGIES
            && self.since.len() == TECHNOLOGIES
            && self.levels.iter().all(|level| (0..=MASTERED).contains(level))
            && self.picks.len() <= 3
            && self.picks.iter().all(|&pick| usize::from(pick) < TECHNOLOGIES)
            && self.went.iter().all(|(country, _)| country.index() < countries)
            && (0..=ONE).contains(&self.invest)
    }
}

impl Progress {
    /// A month of research in each country.
    pub fn science_month(&mut self, hands: &mut Hands<'_, '_>) {
        let rules = progress_rules();
        let lived = hands.scene.lived();
        let year = hands.scene.day.year();
        // How much each country can research, against the strongest.
        let powers: Vec<(CountryId, i64)> =
            lived.iter().map(|&country| (country, self.power(hands, country))).collect();
        let best = powers.iter().map(|&(_, power)| power).max().unwrap_or(1).max(1);
        // Of each technology, how many have it, weighed by how much they matter.
        let known: Vec<i64> = (0..TECHNOLOGIES)
            .map(|at| powers.iter().filter(|(country, _)| self.knowhow[country.index()].has(at)).count() as i64)
            .collect();
        let mut order: Vec<(i64, CountryId)> = powers.iter().map(|&(country, power)| (power, country)).collect();
        order.sort_by_key(|&(power, country)| (std::cmp::Reverse(power), country));
        for (place, (power, country)) in order.iter().enumerate() {
            let one = &mut self.knowhow[country.index()];
            // The square root keeps small countries in sight.
            one.mark = (scale(*power, 10_000, best)).isqrt();
            one.place = place as u16 + 1;
        }
        for (country, power) in powers {
            let rich = richness(hands, country);
            let open = hands.affairs.postures[country.index()].regime;
            let mut random = hands.scene.random(stream::SCIENCE, country.0 | 1 << 28);
            let share = scale(power, 10_000, best).isqrt() * 10;
            for (at, rule) in rules.technologies.iter().enumerate() {
                let one = &self.knowhow[country.index()];
                if one.has(at) || !one.may(at) {
                    continue;
                }
                let picked = one.picks.contains(&(at as u8));
                let mut step = MASTERED * share / 1000 / rule.months * if picked { 3 } else { 1 };
                // What others know is easier to learn, with schools and trade.
                step += known[at].min(40) * (6 + rich / 4 + one.technical / 60) / 24 - i64::from(open == 2);
                step = step * i64::from(70 + random.below(61)) / 100;
                let ready = year >= rule.year || known[at] > 0;
                let limit = if ready { MASTERED } else { 930 };
                let level = (one.levels[at] + step.max(0)).min(limit);
                self.knowhow[country.index()].levels[at] = level;
                if level >= MASTERED {
                    self.master(hands, country, at);
                }
            }
            self.reap(hands, country);
            self.schools(hands, country, power);
        }
    }

    /// What a country can put in research in a year, in dollars weighed by who knows how to use them.
    fn power(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let nation = &hands.scene.economy.nations[country.index()];
        let climate = &hands.scene.society.climates[country.index()];
        let dollars = scale(part(nation.year(), self.knowhow[country.index()].invest), ONE, nation.worth.max(1));
        let skilled = 300 + climate.schooled / 2_000 + self.knowhow[country.index()].technical / 3;
        dollars / 1000 * skilled / 1000
    }

    /// Somebody knows how to do something new: it is news, and work changes.
    fn master(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, at: usize) {
        let rule = &progress_rules().technologies[at];
        let today = hands.scene.day;
        self.knowhow[country.index()].since[at] = Some(today);
        let first = self.firsts[at];
        let mut news = News::of(EventKind::TechMastered, country)
            .because(Because::Of(Topic::Production))
            .about(Topic::Production)
            .with(EffectKind::Technology, at as i64)
            .with(EffectKind::Worked, i64::from(first.is_none()));
        // It comes from who did it before, when somebody did.
        if let Some(first) = first {
            news = News { because: vec![Because::Event(first.event)], ..news };
        }
        let event = hands.scene.write(news);
        if first.is_none() {
            self.firsts[at] = Some(First { country, day: today, event });
        }
        let nation = &hands.scene.economy.nations[country.index()];
        let gone = part(nation.jobs()[rule.sector], rule.jobs * 1000);
        if rule.jobs >= 40 && gone > 0 {
            let news = News::of(EventKind::JobsReplaced, country)
                .because(Because::Event(event))
                .about(Topic::Jobs)
                .with(EffectKind::Technology, at as i64)
                .with(EffectKind::Sector, rule.sector as i64)
                .with(EffectKind::People, gone);
            hands.scene.write(news);
        }
    }

    /// Each month a part of what is new arrives: more production, less emissions, and jobs that end.
    fn reap(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let today = hands.scene.day;
        let one = &self.knowhow[country.index()];
        let (mut gain, mut jobs) = (0, 0);
        for (rule, since) in progress_rules().technologies.iter().zip(&one.since) {
            let Some(since) = since else { continue };
            if (i64::from(today.days() - since.days())) / 30 < FELT {
                gain += rule.gain * 10 / FELT;
                let sector = hands.scene.economy.nations[country.index()].jobs()[rule.sector];
                jobs += part(sector, rule.jobs * 1000) / FELT;
            }
        }
        let nation = &mut hands.scene.economy.nations[country.index()];
        nation.capacity += part(nation.capacity, gain);
        nation.productivity += part(nation.productivity, gain);
        nation.employed = (nation.employed - jobs).max(1);
    }

    /// Researchers, patents, who studies and who leaves.
    fn schools(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, power: i64) {
        let rich = richness(hands, country);
        let nation = &hands.scene.economy.nations[country.index()];
        let public = ratio(nation.areas[Area::Science.index()], nation.year().max(1));
        let people = nation.people;
        let dollars = scale(part(nation.year(), self.knowhow[country.index()].invest), ONE, nation.worth.max(1));
        let left = hands.scene.society.climates[country.index()].crossed[3] as i64;
        let picked = self.chosen_invest[country.index()];
        let goal = if picked > 0 { picked } else { usual_invest(rich, public) };
        let one = &mut self.knowhow[country.index()];
        one.invest = toward(one.invest, goal, 18);
        // What a researcher costs in a year follows the wages of the country.
        one.people = dollars / 100 / (45_000 + rich * 8_300);
        one.people = one.people.min(people / 60);
        let patents = power / 560_000 * (100 + one.mark) / 100;
        one.patents[0] = toward(one.patents[0], patents, 12);
        if hands.scene.day.parts().1 == 1 {
            one.patents[1] = one.patents[0];
        }
        // Who has a degree leaves more, and comes back when somebody pays for it.
        let schooled = hands.scene.society.climates[country.index()].schooled;
        let share = (60 + schooled / 12_000 - rich).clamp(20, 170);
        one.left = scale(left, share, 1000) * if one.back { 6 } else { 10 } / 10;
        if one.went.is_empty() || hands.scene.day.parts().1 == 1 {
            let mut best: Vec<(CountryId, i64)> = hands
                .scene
                .geography
                .country_ids()
                .filter(|&other| other != country && hands.scene.is_lived(other))
                .map(|other| {
                    let near = i64::from(hands.affairs.ties.near[sp_geopolitics::ties::pair(country, other)]);
                    let size = (hands.scene.economy.nations[other.index()].people / 1_000_000).clamp(1, 350);
                    (other, richness(hands, other) * size.isqrt() * (3 + near * 2))
                })
                .collect();
            best.sort_by_key(|&(other, pull)| (std::cmp::Reverse(pull), other));
            best.truncate(5);
            let all: i64 = best.iter().map(|&(_, pull)| pull).sum::<i64>().max(1);
            self.knowhow[country.index()].went =
                best.into_iter().map(|(other, pull)| (other, pull * 92 / all)).collect();
        }
    }
}

/// A place where people study and research.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Centre {
    pub region: u32,
    /// The position of its area.
    pub area: u8,
    pub strength: i64,
    pub leader: Option<PersonId>,
}

/// The strongest centres of a country: one for each of its largest regions, each good at one thing.
pub fn centres(view: &sp_government::View<'_>, one: &Knowhow, country: CountryId) -> Vec<Centre> {
    let geography = view.geography;
    let mut regions: Vec<(u64, usize)> = geography
        .regions_of(country)
        .map(|region| {
            let towns = geography.municipalities_of_region(sp_core::RegionId::from_index(region));
            (view.population.of_towns(towns), region)
        })
        .collect();
    regions.sort_by_key(|&(people, region)| (std::cmp::Reverse(people), region));
    let mut found: Vec<Centre> = regions
        .into_iter()
        .take(8)
        .enumerate()
        .map(|(at, (_, region))| {
            let mut random =
                sp_core::Random::new(view.seed, stream::SCIENCE, region as u32 | 1 << 30, Date::from_days(0));
            Centre {
                region: region as u32,
                area: random.below(progress_rules().areas.len() as u32) as u8,
                strength: (one.mark + 34 - at as i64 * 3 + i64::from(random.below(15))).clamp(8, 98),
                leader: None,
            }
        })
        .collect();
    found.sort_by_key(|one| (std::cmp::Reverse(one.strength), one.region));
    found
}

/// The sector of a technology, for who writes about it.
pub fn sector_of(at: usize) -> Sector {
    Sector::ALL[progress_rules().technologies[at].sector]
}
