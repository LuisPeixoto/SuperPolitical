//! A disease that goes from region to region, and what a government does about it (SOC-07, SOC-14).

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, Event, EventId, EventKind, News, RegionId, Topic, codec, scale, toward,
};
use sp_institutions::Hands;
use sp_society::Service;

use crate::Progress;
use crate::rules::{ANSWERS, progress_rules};

/// Sixty ill people for each hundred thousand put a region on alert.
pub const ALERT: i64 = 6_000;
const CROWD: i64 = 10_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outbreak {
    pub country: CountryId,
    pub illness: u8,
    /// People ill in each region, for each ten million.
    pub regions: Vec<i64>,
    /// How many people each one makes ill, in thousandths, with what is done.
    pub pace: i64,
    /// New cases of each week, the oldest first.
    pub weeks: Vec<i64>,
    /// People who had it, and who died.
    pub had: i64,
    pub dead: i64,
    pub since: Date,
    /// The day of each answer of the government.
    pub answers: Vec<Option<Date>>,
    pub event: EventId,
    pub ended: Option<Date>,
}

codec!(Outbreak { country, illness, regions, pace, weeks, had, dead, since, answers, event, ended });

/// Medicine outside and inside the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Care {
    /// People with a health plan, people who find their medicine at the health centre, and money for research against what was asked, all from 0 to 1000.
    pub plans: i64,
    pub medicines: i64,
    pub research: i64,
}

codec!(Care { plans, medicines, research });

impl Outbreak {
    /// Regions where many people are ill.
    pub fn alert(&self) -> usize {
        self.regions.iter().filter(|&&ill| ill > ALERT).count()
    }

    pub fn is_open(&self) -> bool {
        self.ended.is_none()
    }

    pub fn fits(&self, countries: usize, next: EventId) -> bool {
        self.country.index() < countries
            && usize::from(self.illness) < progress_rules().illnesses.len()
            && self.answers.len() == ANSWERS
            && self.event < next
            && self.regions.iter().chain(&self.weeks).all(|&value| value >= 0)
    }
}

impl Care {
    pub fn new(hands: &Hands<'_, '_>, country: CountryId) -> Self {
        let rich = crate::science::richness(hands, country);
        let health = i64::from(hands.scene.society.climates[country.index()].average.offer[Service::Health.index()]);
        Self {
            plans: (rich * 9 + 60).clamp(20, 780),
            medicines: (health * 8 / 10 + 60).clamp(80, 970),
            research: (rich * 8 + 120).clamp(60, 900),
        }
    }
}

impl Progress {
    /// Diseases that began today somewhere.
    pub fn hear_illness(&mut self, hands: &Hands<'_, '_>, news: &[(EventId, Event)]) {
        for (id, event) in news.iter().filter(|(_, event)| event.kind == EventKind::EpidemicBegan) {
            let sp_core::Place::Country(country) = event.place else { continue };
            if self.outbreaks.iter().any(|one| one.country == country && one.is_open()) {
                continue;
            }
            let rules = progress_rules();
            let regions = hands.scene.geography.regions_of(country);
            let mut random = hands.scene.random(stream::OUTBREAKS, country.0);
            let start = random.below(regions.len() as u32) as usize;
            let latitude = crate::nature::point(hands.scene.geography, regions.start + start).map_or(0, |(lat, _)| lat);
            let able: Vec<usize> = (0..rules.illnesses.len())
                .filter(|&at| (rules.illnesses[at].place[0]..=rules.illnesses[at].place[1]).contains(&latitude))
                .collect();
            let illness = random.pick(&able).copied().unwrap_or(0) as u8;
            let mut ill = vec![0; regions.len()];
            ill[start] = 2_400;
            self.outbreaks.insert(
                0,
                Outbreak {
                    country,
                    illness,
                    regions: ill,
                    pace: rules.illnesses[usize::from(illness)].pace,
                    weeks: Vec::new(),
                    had: 0,
                    dead: 0,
                    since: hands.scene.day,
                    answers: vec![None; ANSWERS],
                    event: *id,
                    ended: None,
                },
            );
        }
    }

    /// A week of each disease.
    pub fn outbreaks_week(&mut self, hands: &mut Hands<'_, '_>) {
        let rules = progress_rules();
        let today = hands.scene.day;
        for at in 0..self.outbreaks.len() {
            if !self.outbreaks[at].is_open() {
                continue;
            }
            let country = self.outbreaks[at].country;
            let mine = hands.governments.is_mine(country);
            let climate = &hands.scene.society.climates[country.index()];
            let going = climate.epidemic > 0;
            let vaccine = rules.technology("vaccine").is_some_and(|one| self.knowhow[country.index()].has(one));
            let medicine = rules.illnesses[usize::from(self.outbreaks[at].illness)].id == "dengue"
                && rules.technology("dengue").is_some_and(|one| self.knowhow[country.index()].has(one));
            let one = &mut self.outbreaks[at];
            let rule = &rules.illnesses[usize::from(one.illness)];
            let mut random = hands.scene.random(stream::OUTBREAKS, country.0 | 1 << 28);
            // A government without a player answers in its own time, the ones that work better sooner.
            if !mine && random.chance(1, 5) {
                let next = random.below(ANSWERS as u32) as usize;
                one.answers[next] = one.answers[next].or(Some(today));
            }
            let cut: i64 = one
                .answers
                .iter()
                .zip(&rules.answers)
                .filter(|(day, _)| day.is_some_and(|day| today.days() - day.days() > 10))
                .map(|(_, answer)| answer.cut)
                .sum();
            let health = i64::from(climate.average.offer[Service::Health.index()]);
            let immune = climate.vaccinated / 20_000 + if vaccine { 16 } else { 0 };
            let pace = rule.pace * (100 - cut.min(75)) / 100 * (130 - immune).max(50) / 100;
            one.pace = toward(one.pace, pace, 3);
            let regions = hands.scene.geography.regions_of(country);
            let before = one.regions.clone();
            let most = before.iter().copied().max().unwrap_or(0);
            let mut new = 0;
            for (place, ill) in one.regions.iter_mut().enumerate() {
                let towns = hands.scene.geography.municipalities_of_region(RegionId::from_index(regions.start + place));
                let people = hands.scene.population.of_towns(towns) as i64;
                // It travels with people: from the next regions, and from where there are more ill.
                let near = before
                    .get(place.wrapping_sub(1))
                    .copied()
                    .unwrap_or(0)
                    .max(before.get(place + 1).copied().unwrap_or(0));
                let comes = near / 24 + most / 90;
                let grows = *ill * (one.pace - 1000) / 1_000;
                let room = (400_000 - scale(one.had, CROWD, people.max(1)) / 40).max(0);
                *ill = (*ill + grows + comes).clamp(0, room);
                if !going {
                    *ill = *ill * 6 / 10;
                }
                new += scale(people, *ill, CROWD) / 2;
            }
            one.weeks.push(new);
            one.had += new;
            let dead = scale(new, rule.dead * (1_300 - health) / 1000 * if medicine { 3 } else { 10 } / 10, 100_000);
            one.dead += dead;
            let (alert, event, ended) = (one.alert(), one.event, !going && new < 200);
            if ended {
                one.ended = Some(today);
            }
            // Many more regions than a month ago is news.
            if one.weeks.len() % 4 == 0
                && going
                && alert * 3 > one.regions.len().max(3)
                && !self.told_spread.contains(&country)
            {
                self.told_spread.push(country);
                let news = News::of(EventKind::OutbreakSpread, country)
                    .because(Because::Event(event))
                    .about(Topic::Health)
                    .with(EffectKind::Illness, self.outbreaks[at].illness.into())
                    .with(EffectKind::Offices, alert as i64)
                    .with(EffectKind::People, self.outbreaks[at].had);
                self.outbreaks[at].event = hands.scene.write(news);
            }
            if ended {
                self.told_spread.retain(|other| *other != country);
            }
            // What is done also makes the disease lighter everywhere else it counts.
            let climate = &mut hands.scene.society.climates[country.index()];
            if going && cut > 20 {
                climate.severity = (i64::from(climate.severity) * (1000 - cut / 2) / 1000) as u16;
            }
        }
        self.outbreaks.retain(|one| one.ended.is_none_or(|day| today.days() - day.days() < 900));
        self.outbreaks.truncate(240);
    }

    /// A month of health plans, medicines and research.
    pub fn care_month(&mut self, hands: &Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let first = Care::new(hands, country);
            let laws = &hands.governments.nations[country.index()];
            // Laws about plans and medicines count from their first day.
            let moved = |id: &str| {
                hands.scene.rules.laws.iter().find(|law| law.id == id).map_or(0, |law| {
                    let parameter = &law.parameters[0];
                    (laws.values(law)[0] - parameter.start) * 1000 / (parameter.most - parameter.least).max(1)
                })
            };
            let care = &mut self.care[country.index()];
            care.plans = toward(care.plans, (first.plans + moved("health-plans") / 4).clamp(10, 900), 30);
            care.medicines = toward(care.medicines, (first.medicines + moved("medicines") / 3).clamp(50, 990), 20);
            care.research = toward(care.research, first.research, 20);
        }
    }
}
