//! The month of the people of the world, town by town.

use rayon::prelude::*;
use sp_core::number::log2;
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventKind, News, ONE, Random, Seed, Topic, codec, part, ratio, scale, toward,
};
use sp_geo::{Geography, Measure};
use sp_people::{AGES, GROUPS, Group, Moves, Population};

use crate::ground::Ground;
use crate::migration::{self, Passage, Reason, Scene};
use crate::mood::{self, Crowd, FORCES};
use crate::services::{self, Money, Offer, Service, USUAL_CHOICE};

/// What moves violence, by how much each cause weighs when nothing is wrong (SOC-09), in thousandths: gangs, young people without work, few police,
/// school left behind, weapons, inequality.
pub const CAUSES: [i64; 6] = [270, 200, 180, 150, 120, 80];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Town {
    /// From 0 to 1000, by `Service`.
    pub offer: Offer,
    /// How the town divides its money, out of 250.
    pub choice: [u8; Service::COUNT],
    /// Homicides a year for ten million people.
    pub violence: u16,
    /// How happy people are with their life there, in thousandths.
    pub content: u16,
    /// People of 15 to 64 without work against the average of the country, in thousandths.
    pub without_work: u16,
    pub development: u16,
    /// Against what is usual in the country, in thousandths.
    pub births: u16,
    pub deaths: u16,
    pub school: u16,
    /// What local laws and works that opened add to each service, in points. 100 is nothing.
    pub extra: [u8; Service::COUNT],
}

codec!(Town { offer, choice, violence, content, without_work, development, births, deaths, school, extra });

/// `Town::extra` where nothing was done.
/// How open a country is to who comes, and how many more than usual have to leave it, in thousandths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Door {
    pub open: u16,
    pub flight: u16,
}

codec!(Door { open, flight });

impl Default for Door {
    fn default() -> Self {
        Self { open: 1000, flight: 1000 }
    }
}

pub const NO_EXTRA: [u8; Service::COUNT] = [100; Service::COUNT];

/// What the laws and the government of a country change in how its people live.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    /// Points of each service, out of a thousand.
    pub quality: [i64; Service::COUNT],
    /// More or less violence, in millionths.
    pub violence: i64,
    /// Points of trust, in thousandths.
    pub trust: i64,
    /// More or less inequality, in millionths.
    pub inequality: i64,
    /// What each group thinks of the last decisions, in thousandths.
    pub moods: [i64; Crowd::COUNT],
}

codec!(Rule { quality, violence, trust, inequality, moods });

impl Town {
    pub fn idle_share(&self, country: i64) -> i64 {
        (country * i64::from(self.without_work) / 1000).min(700_000)
    }
}

/// What a country lives as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Climate {
    /// Satisfaction of each `Crowd`, in thousandths.
    pub mood: [i64; Crowd::COUNT],
    /// The same at the beginning of the last quarter.
    pub mood_before: [i64; Crowd::COUNT],
    /// How many people of each one.
    pub sizes: [i64; Crowd::COUNT],
    /// How many approve who governs, in millionths.
    pub approval: i64,
    /// How many trust the institutions, in thousandths.
    pub trust: i64,
    /// The average of the towns, by people.
    pub average: Town,
    /// Share of the people who work that finished school, on the first day, in millionths.
    first_school: i64,
    pub schooled: i64,
    first_networks: i64,
    pub first_score: i64,
    /// Money for each person and service in a year on the first day, in cents.
    usual_money: Money,
    pub protest: u16,
    /// Months since the last protest, strike, epidemic and change of violence.
    pub calm: [u16; 4],
    pub epidemic: u8,
    /// How bad the disease is, in thousandths.
    pub severity: u16,
    pub vaccinated: i64,
    /// Average violence of the last 25 months, the newest first.
    pub past_violence: Vec<u16>,
    /// Weight of each of `CAUSES` today, in millionths.
    pub causes: [i64; CAUSES.len()],
    pub reasons: [i64; Reason::COUNT],
    /// Came from other countries and went to them, this year and the last one.
    pub crossed: [u64; 4],
    /// Which of the forces hurts the most.
    pub worst: u8,
    pub rule: Rule,
}

codec!(Climate {
    mood,
    mood_before,
    sizes,
    approval,
    trust,
    average,
    first_school,
    schooled,
    first_networks,
    first_score,
    usual_money,
    protest,
    calm,
    epidemic,
    severity,
    vaccinated,
    past_violence,
    causes,
    reasons,
    crossed,
    worst,
    rule
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Society {
    pub towns: Vec<Town>,
    pub climates: Vec<Climate>,
    /// Strength of organized crime in each region, in thousandths of the first day.
    pub gangs: Vec<u16>,
    /// People who left each region and who arrived in it, this year and the last one.
    pub passages: Vec<Passage>,
    /// People who went from each country to each other, this year and the last one.
    pub corridors: Vec<u32>,
    pub last_corridors: Vec<u32>,
    pub doors: Vec<Door>,
}

codec!(Society { towns, climates, gangs, passages, corridors, last_corridors, doors });

/// What the economy and the government of a country do to its people this month. Rates in millionths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Conditions {
    pub people: i64,
    /// What a person produces against the first day.
    pub richer: i64,
    /// Production of a person in a year, in cents.
    pub each: i64,
    pub growth: i64,
    pub inflation: i64,
    pub target: i64,
    pub idle: i64,
    pub idle_before: i64,
    pub usual_idle: i64,
    /// People of 15 to 64 without work, whether they look for it or not.
    pub without_work: i64,
    /// Change of the taxes in a year, over the production.
    pub taxes: i64,
    /// Change of the pensions in a year.
    pub pensions: i64,
    /// What the nation spends in a year on health, education, infrastructure and safety.
    pub areas: [i64; 4],
    pub confidence: i64,
    /// Share of the ones who work.
    pub farmers: i64,
    pub servants: i64,
    pub months_in_office: i64,
    pub charm: i64,
    pub recession: bool,
}

impl Conditions {
    /// How much people of other countries would like to live here.
    pub fn score(&self, average: &Town) -> i64 {
        let pay = (log2((self.each / 100).max(100) as u64) as i64 - (6 << 16)).max(1) / 60;
        let work = (900 - self.idle / 1000).max(200);
        let calm = if self.recession { 850 } else { 1000 };
        let life = 400 + i64::from(services::quality(&average.offer));
        (pay * work / 1000 * life / 1000 * calm / 1000).max(1)
    }
}

/// Money of the regions and of the towns for a month, by place.
pub struct Purses<'a> {
    pub regions: &'a [i64],
    pub towns: &'a [i64],
}

/// Where regions spend, in thousandths: health, education, infrastructure and safety.
const REGION_AREAS: [i64; 4] = [280, 350, 110, 170];

fn adults_without_work(groups: &[u32]) -> (u64, u64, u64, u64) {
    let (mut adults, mut idle, mut workers, mut schooled) = (0, 0, 0, 0);
    for (at, &count) in groups.iter().enumerate() {
        let group = Group::at(at);
        if (1..AGES - 1).contains(&group.age) {
            adults += u64::from(count);
            if group.working {
                workers += u64::from(count);
                schooled += if group.schooled { u64::from(count) } else { 0 };
            } else {
                idle += u64::from(count);
            }
        }
    }
    (adults, idle, workers, schooled)
}

impl Society {
    pub fn new(
        geography: &Geography,
        ground: &Ground,
        population: &Population,
        conditions: &[Conditions],
        purses: &Purses<'_>,
        seed: Seed,
        day: Date,
    ) -> Self {
        let towns: Vec<Town> = (0..geography.municipalities.names.len())
            .map(|town| Town {
                offer: ground.offers[town],
                choice: USUAL_CHOICE,
                violence: ground.violence[town],
                content: 500,
                without_work: 1000,
                development: ground.development[town],
                births: 1000,
                deaths: 1000,
                school: 1000,
                extra: NO_EXTRA,
            })
            .collect();
        let countries = geography.countries.len();
        let mut society = Self {
            towns,
            climates: Vec::with_capacity(countries),
            gangs: vec![1000; geography.regions.len()],
            passages: vec![[0; 4]; geography.regions.len()],
            corridors: vec![0; countries * countries],
            last_corridors: vec![0; countries * countries],
            doors: vec![Door::default(); countries],
        };
        for id in geography.country_ids() {
            let here = &conditions[id.index()];
            let range = geography.municipalities_of(id);
            let average = society.average(geography, population, id);
            let (_, _, workers, schooled) = population
                .groups_in(range.clone())
                .as_chunks::<GROUPS>()
                .0
                .iter()
                .map(|town| adults_without_work(town))
                .fold((0, 0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3));
            let first_school = ratio(schooled as i64, workers.max(1) as i64).max(1);
            let mut random = Random::new(seed, stream::SOCIETY, id.0, day);
            let start = 440 + i64::from(random.below(110));
            let mood: [i64; Crowd::COUNT] = std::array::from_fn(|_| start - 30 + i64::from(random.below(61)));
            let sizes = mood::sizes(population.groups_in(range.clone()), here.farmers, here.servants);
            let regions: i64 = purses.regions[geography.regions_of(id)].iter().sum::<i64>() * 12;
            let local: i64 = purses.towns[range].iter().sum::<i64>() * 12;
            let nation = here.areas;
            let from_regions = REGION_AREAS.map(|share| scale(regions, share, 1000));
            let all = services::from_areas(
                nation[0] + from_regions[0],
                nation[1] + from_regions[1],
                nation[2] + from_regions[2],
                nation[3] + from_regions[3],
            );
            let usual_money = std::array::from_fn(|at| {
                ((all[at] + scale(local, i64::from(USUAL_CHOICE[at]), 250)) / here.people.max(1)).max(1)
            });
            let satisfaction = mood::average(&mood, &sizes);
            society.climates.push(Climate {
                mood,
                mood_before: mood,
                sizes,
                approval: mood::approval(satisfaction, here.months_in_office, here.charm),
                trust: satisfaction,
                first_school,
                schooled: ONE,
                first_networks: services::networks(&average.offer).max(1),
                first_score: here.score(&average),
                usual_money,
                protest: 0,
                calm: [600; 4],
                epidemic: 0,
                severity: 0,
                vaccinated: geography.country(id).measure(Measure::Vaccination).clamp(0, ONE),
                past_violence: vec![average.violence; 25],
                causes: CAUSES.map(|cause| cause * 1000),
                reasons: [0; Reason::COUNT],
                crossed: [0; 4],
                worst: 0,
                rule: Rule::default(),
                average,
            });
        }
        society
    }

    /// The average town of a country, by people.
    fn average(&self, geography: &Geography, population: &Population, id: CountryId) -> Town {
        let range = geography.municipalities_of(id);
        let groups = population.groups_in(range.clone()).as_chunks::<GROUPS>().0;
        let mut sums = [0_u64; Service::COUNT + 3];
        let mut all = 0;
        for (town, groups) in self.towns[range].iter().zip(groups) {
            let people: u64 = groups.iter().map(|&count| u64::from(count)).sum();
            all += people;
            for (sum, &offer) in sums.iter_mut().zip(&town.offer) {
                *sum += people * u64::from(offer);
            }
            for (sum, value) in sums[Service::COUNT..].iter_mut().zip([town.violence, town.content, town.development]) {
                *sum += people * u64::from(value);
            }
        }
        let of = |at: usize| (sums[at] / all.max(1)) as u16;
        Town {
            offer: std::array::from_fn(of),
            choice: USUAL_CHOICE,
            violence: of(Service::COUNT),
            content: of(Service::COUNT + 1),
            without_work: 1000,
            development: of(Service::COUNT + 2),
            births: 1000,
            deaths: 1000,
            school: 1000,
            extra: NO_EXTRA,
        }
    }

    /// Transport, water, energy and internet of a country against the first day, and the school of who works, in millionths.
    pub fn networks(&self, country: CountryId) -> i64 {
        let climate = &self.climates[country.index()];
        ratio(services::networks(&climate.average.offer), climate.first_networks)
    }

    /// A month. Returns what is worth writing down and who moves.
    #[expect(clippy::too_many_arguments, reason = "each one belongs to another system, and none of them changes here")]
    pub fn month(
        &mut self,
        geography: &Geography,
        ground: &Ground,
        near: &[u32],
        population: &Population,
        conditions: &[Conditions],
        purses: &Purses<'_>,
        vigor: &[u16],
        seed: Seed,
        day: Date,
    ) -> (Vec<News>, Moves) {
        if matches!(day.parts(), (_, 1, _)) {
            migration::turn_year(&mut self.passages, &mut self.corridors, &mut self.last_corridors, &mut self.climates);
        }
        self.move_gangs(geography, seed, day);
        let (climates, gangs) = (&self.climates, &self.gangs);
        let mut rest = &mut self.towns[..];
        let parts: Vec<(CountryId, &mut [Town])> = geography
            .country_ids()
            .map(|id| {
                let (own, others) = std::mem::take(&mut rest).split_at_mut(geography.municipalities_of(id).len());
                rest = others;
                (id, own)
            })
            .collect();
        let causes: Vec<[i64; CAUSES.len()]> = parts
            .into_par_iter()
            .map(|(id, towns)| {
                let here = &conditions[id.index()];
                if here.people == 0 {
                    return [0; CAUSES.len()];
                }
                live(
                    geography,
                    ground,
                    population,
                    id,
                    towns,
                    here,
                    &climates[id.index()],
                    purses,
                    vigor,
                    gangs,
                    seed,
                    day,
                )
            })
            .collect();
        let mut news = Vec::new();
        let averages: Vec<(Town, i64, [i64; Crowd::COUNT])> = geography
            .country_ids()
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|id| {
                let range = geography.municipalities_of(id);
                let here = &conditions[id.index()];
                let (_, _, workers, schooled) = population
                    .groups_in(range.clone())
                    .as_chunks::<GROUPS>()
                    .0
                    .iter()
                    .map(|town| adults_without_work(town))
                    .fold((0, 0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3));
                (
                    self.average(geography, population, id),
                    ratio(schooled as i64, workers.max(1) as i64),
                    mood::sizes(population.groups_in(range), here.farmers, here.servants),
                )
            })
            .collect();
        let sick = self.climates.iter().filter(|climate| climate.epidemic > 0).count() as u32;
        for (id, ((average, schooled, sizes), causes)) in geography.country_ids().zip(averages.into_iter().zip(causes))
        {
            if conditions[id.index()].people == 0 {
                continue;
            }
            let climate = &mut self.climates[id.index()];
            climate.schooled = ratio(schooled, climate.first_school);
            (climate.average, climate.sizes, climate.causes) = (average, sizes, causes);
            climate.month(id, &conditions[id.index()], seed, day, sick, &mut news);
        }
        // A disease that came from somewhere says from where.
        let source = self
            .climates
            .iter()
            .enumerate()
            .filter(|(_, climate)| climate.epidemic > 0)
            .max_by_key(|(at, climate)| (climate.severity, std::cmp::Reverse(*at)))
            .map(|(at, _)| CountryId(at as u32));
        for item in news.iter_mut().filter(|item| item.kind == EventKind::EpidemicBegan) {
            let origin = source.filter(|&source| sick > 0 && Some(source) != item.country);
            item.because =
                vec![origin.map_or(Because::World(Topic::Nature), |source| Because::Abroad(source, Topic::Health))];
        }
        let doors = std::mem::take(&mut self.doors);
        let scene = Scene { geography, ground, population, conditions, near, vigor, doors: &doors, seed, day };
        let moves = migration::plan(&scene, &self.towns, &mut self.climates, &mut self.passages, &mut self.corridors);
        self.doors = doors;
        (news, moves)
    }

    /// Organized crime grows where there are few police and many young people without anything to do, and loses its leaders from time to time.
    fn move_gangs(&mut self, geography: &Geography, seed: Seed, day: Date) {
        for (at, gangs) in self.gangs.iter_mut().enumerate() {
            let climate = &self.climates[geography.regions[at].country.index()];
            let mut random = Random::new(seed, stream::SOCIETY, at as u32 | 1 << 31, day);
            let safety = i64::from(climate.average.offer[Service::Safety.index()]);
            let goal = 1000 + (600 - safety) / 3;
            let luck = i64::from(random.below(81)) - 40;
            let broken = if *gangs > 1300 && random.chance(1, 30) { i64::from(*gangs) / 4 } else { 0 };
            *gangs = (toward(i64::from(*gangs), goal, 40) + luck - broken).clamp(200, 4000) as u16;
        }
    }

    /// Each year who governs a town looks at what is worst in it. `cares` gives what this person cares about, from 0 to 100.
    pub fn decide_locally(
        &mut self,
        geography: &Geography,
        country: CountryId,
        cares: impl Fn(usize) -> [u8; Service::COUNT] + Sync,
    ) {
        let average = self.climates[country.index()].average.offer.map(i64::from);
        let range = geography.municipalities_of(country);
        let first = range.start;
        self.towns[range].par_iter_mut().enumerate().for_each(|(at, town)| {
            town.choice = services::choose(&town.offer, &average, &cares(first + at));
        });
    }

    /// How satisfied a place is with who governs it, in millionths.
    pub fn approval_of(
        &self,
        population: &Population,
        towns: std::ops::Range<usize>,
        country: CountryId,
        months: i64,
        charm: i64,
    ) -> i64 {
        let mut sum = (0_u64, 0_u64);
        for town in towns {
            let people = population.of(sp_core::MunicipalityId::from_index(town));
            sum = (sum.0 + people * u64::from(self.towns[town].content), sum.1 + people);
        }
        let local = (sum.0 / sum.1.max(1)) as i64;
        let whole = mood::average(&self.climates[country.index()].mood, &self.climates[country.index()].sizes);
        // A place blames its own government more than the one of the country.
        mood::approval((local * 2 + whole) / 3, months, charm)
    }

    pub fn fits(&self, geography: &Geography) -> bool {
        let countries = geography.countries.len();
        self.towns.len() == geography.municipalities.names.len()
            && self.climates.len() == countries
            && self.gangs.len() == geography.regions.len()
            && self.passages.len() == geography.regions.len()
            && self.corridors.len() == countries * countries
            && self.last_corridors.len() == countries * countries
            && self.doors.len() == countries
            && self.climates.iter().all(|climate| climate.past_violence.len() == 25 && climate.first_networks > 0)
    }
}

/// The towns of a country for a month. Returns how much each cause weighs in the violence of the country.
#[expect(clippy::too_many_arguments, reason = "the whole life of a town meets here")]
fn live(
    geography: &Geography,
    ground: &Ground,
    population: &Population,
    id: CountryId,
    towns: &mut [Town],
    here: &Conditions,
    climate: &Climate,
    purses: &Purses<'_>,
    vigor: &[u16],
    gangs: &[u16],
    seed: Seed,
    day: Date,
) -> [i64; CAUSES.len()] {
    let first = geography.municipalities_of(id).start;
    // Teachers and doctors cost more in a country that got richer.
    let cost = (ONE + here.richer) / 2;
    let nation = services::from_areas(here.areas[0], here.areas[1], here.areas[2], here.areas[3])
        .map(|amount| amount / here.people.max(1));
    let national_goal = mood::average(&climate.mood, &climate.sizes);
    let inequality = ONE + (here.idle - here.usual_idle).clamp(-100_000, 200_000);
    let mut weight = [0_i128; CAUSES.len()];
    let mut region_money = (usize::MAX, [0; Service::COUNT]);
    for (at, town) in towns.iter_mut().enumerate() {
        let index = first + at;
        let groups = population.groups_of(sp_core::MunicipalityId::from_index(index));
        let people: u64 = groups.iter().map(|&count| u64::from(count)).sum();
        if people == 0 {
            continue;
        }
        let region = geography.municipalities.regions[index];
        if region_money.0 != region.index() {
            let own = population.of_towns(geography.municipalities_of_region(region)).max(1) as i64;
            let spent = purses.regions[region.index()] * 12;
            let [health, education, infrastructure, safety] = REGION_AREAS.map(|share| scale(spent, share, 1000));
            region_money =
                (region.index(), services::from_areas(health, education, infrastructure, safety).map(|a| a / own));
        }
        let local = purses.towns[index] * 12;
        let mut random = Random::new(seed, stream::SOCIETY, index as u32 | 1 << 30, day);
        let base = &ground.offers[index];
        let richer = scale(here.richer, i64::from(vigor[index]), 1000);
        for service in 0..Service::COUNT {
            let own = scale(local, i64::from(town.choice[service]), 250) / people as i64;
            let spent = nation[service] + region_money.1[service] + own;
            let against = scale(spent, ONE, part(climate.usual_money[service], cost).max(1));
            let added = climate.rule.quality[service] + i64::from(town.extra[service]) - 100;
            let goal = (services::goal(base[service], against, richer) + added).clamp(15, 995);
            town.offer[service] = services::step(town.offer[service], goal, service, i64::from(random.below(1 << 20)));
        }

        let (adults, idle, ..) = adults_without_work(groups);
        let share = ratio(idle as i64, adults.max(1) as i64);
        let whole = here.without_work;
        town.without_work = scale(share, 1000, whole.max(1)).clamp(200, 4000) as u16;

        // Violence, by its causes. Each one is measured against the first day of the town.
        let less = |service: Service| {
            let start = 1050 - i64::from(base[service.index()]);
            let now = 1050 - i64::from(town.offer[service.index()]);
            scale(ONE, now, start).clamp(ONE / 4, 4 * ONE)
        };
        let causes = [
            i64::from(gangs[region.index()]) * 1000,
            scale(ONE, here.idle.max(5_000), here.usual_idle.max(5_000)).clamp(ONE / 2, 3 * ONE),
            less(Service::Safety),
            less(Service::Education),
            ONE,
            inequality,
        ];
        let sum: i64 = causes.iter().zip(CAUSES).map(|(&now, share)| now / 1000 * share).sum();
        for ((weight, &now), share) in weight.iter_mut().zip(&causes).zip(CAUSES) {
            *weight += i128::from(now / 1000 * share) * i128::from(people);
        }
        let goal = scale(i64::from(ground.violence[index]), sum, ONE);
        let goal = scale(goal, (ONE + climate.rule.violence).clamp(ONE / 3, 3 * ONE), ONE).clamp(1, 60_000);
        town.violence = toward(i64::from(town.violence), goal, 14).clamp(1, 60_000) as u16;

        // Life there against the country: work, safety and services.
        let better =
            (i64::from(services::quality(&town.offer)) - i64::from(services::quality(&climate.average.offer))) / 3;
        let calmer = ((i64::from(climate.average.violence) - i64::from(town.violence)) / 40).clamp(-80, 60);
        let busier = ((1000 - i64::from(town.without_work)) / 12).clamp(-70, 50);
        let spent_more = (i64::from(services::quality(&town.offer)) - i64::from(services::quality(base))) / 3;
        let goal = national_goal + better + calmer + busier + spent_more.clamp(-60, 60);
        town.content = toward(i64::from(town.content), goal.clamp(40, 960), 6) as u16;

        // Income and life make the index of development, as on the first day.
        let grown = log2(richer.max(1) as u64) as i64 - log2(ONE as u64) as i64;
        let healthier = i64::from(town.offer[0]) - i64::from(base[0]);
        let start = i64::from(ground.development[index]);
        town.development = (start + ((grown * 48) >> 16) + healthier / 6).clamp(60, 985) as u16;

        // Doctors, water and less poverty take deaths away, and a disease brings them.
        let cleaner = i64::from(town.offer[Service::Water.index()]) - i64::from(base[Service::Water.index()]);
        let disease = if climate.epidemic > 0 {
            i64::from(climate.severity) * (1300 - i64::from(town.offer[0])) / 4000
        } else {
            0
        };
        let killed = (i64::from(town.violence) - i64::from(ground.violence[index])) / 100;
        town.deaths = (1000 - healthier * 7 / 10 - cleaner * 3 / 10 - ((grown * 60) >> 16) + disease + killed)
            .clamp(350, 3000) as u16;
        // Where life gets better families choose to have fewer children, until about two.
        let progress = i64::from(town.development) - start;
        town.births = (1000 - progress * 26 / 10).clamp(450, 1200) as u16;
        let learned = i64::from(town.offer[1]) - i64::from(base[1]);
        town.school = (1000 + learned * 12 / 10).clamp(300, 2500) as u16;
    }
    let all: i128 = weight.iter().sum::<i128>().max(1);
    weight.map(|weight| (weight * i128::from(ONE) / all) as i64)
}

/// Many people are out of work who were not before.
fn forces_out(here: &Conditions) -> bool {
    here.idle > here.usual_idle + 8_000 || here.idle > here.idle_before + 8_000
}

impl Climate {
    fn month(&mut self, id: CountryId, here: &Conditions, seed: Seed, day: Date, sick: u32, news: &mut Vec<News>) {
        let mut random = Random::new(seed, stream::SOCIETY, id.0 | 1 << 29, day);
        self.calm.iter_mut().for_each(|months| *months = months.saturating_add(1));
        let average = &self.average;
        let year_ago = self.past_violence[12];
        let forces: [i64; FORCES] = [
            here.growth - 14_000,
            (here.inflation - 40_000).max(0) + (here.inflation - here.target).max(0) / 2,
            (here.idle - here.idle_before) * 2 + (here.idle - here.usual_idle).max(-20_000),
            here.taxes,
            (i64::from(services::quality(&average.offer)) - 550).clamp(-300, 300) * 60,
            scale(ONE, i64::from(average.violence), i64::from(year_ago.max(1))) - ONE,
            here.pensions - 5_000,
            here.growth / 2,
        ];
        if matches!(day.parts(), (_, 1 | 4 | 7 | 10, _)) {
            self.mood_before = self.mood;
        }
        let mut goals = mood::goals(&forces);
        for (goal, said) in goals.iter_mut().zip(self.rule.moods) {
            *goal = (*goal + said).clamp(40, 960);
        }
        mood::feel(&mut self.mood, &goals);
        let noise = i64::from(random.below(25)) - 12;
        self.mood.iter_mut().for_each(|mood| *mood = (*mood + noise / 2).clamp(30, 970));
        // What takes the most away from the least satisfied.
        let harm = [
            (-forces[0]).max(0),
            forces[1],
            forces[2].max(0) * 3 / 2,
            forces[3].max(0) * 3,
            (-forces[4]).max(0) / 4,
            forces[5].max(0) / 4,
        ];
        self.worst = harm
            .iter()
            .enumerate()
            .max_by_key(|(at, harm)| (**harm, std::cmp::Reverse(*at)))
            .map_or(0, |(at, _)| at as u8);
        let satisfaction = mood::average(&self.mood, &self.sizes);
        self.approval = mood::approval(satisfaction, here.months_in_office, here.charm);
        self.trust = toward(self.trust, ((satisfaction * 2 + 500) / 3 + self.rule.trust).clamp(50, 950), 18);
        self.sickness(id, here, sick, &mut random, news);
        self.streets(id, here, &mut random, news);

        self.past_violence.pop();
        self.past_violence.insert(0, self.average.violence);
        let (now, before) = (i64::from(self.past_violence[0]), i64::from(self.past_violence[24].max(1)));
        let change = scale(ONE, now, before) - ONE;
        if self.calm[3] > 24 && now > 200 && change.abs() > 280_000 {
            self.calm[3] = 0;
            let largest =
                self.causes.iter().enumerate().max_by_key(|&(at, &c)| c - CAUSES[at] * 1000).map_or(0, |(at, _)| at);
            let why = [Topic::Crime, Topic::Jobs, Topic::Budget, Topic::Budget, Topic::Crime, Topic::Jobs][largest];
            let kind = if change > 0 { EventKind::CrimeSurged } else { EventKind::CrimeFell };
            news.push(
                News::of(kind, id)
                    .because(Because::Of(why))
                    .about(Topic::Crime)
                    .with(EffectKind::Change, change)
                    .with(EffectKind::Topic, largest as i64),
            );
        }
    }

    fn sickness(&mut self, id: CountryId, here: &Conditions, sick: u32, random: &mut Random, news: &mut Vec<News>) {
        let health = i64::from(self.average.offer[Service::Health.index()]);
        self.vaccinated = toward(self.vaccinated, (health * 700 + 320_000).min(985_000), 60);
        if self.epidemic > 0 {
            self.epidemic -= 1;
            // Vaccines and doctors make each month lighter than the one before.
            self.severity = (i64::from(self.severity) * (1000 - health / 12) / 1000) as u16;
            if self.epidemic == 0 {
                self.severity = 0;
                self.calm[2] = 0;
                news.push(
                    News::of(EventKind::EpidemicEnded, id).because(Because::Of(Topic::Health)).about(Topic::Health),
                );
            }
            return;
        }
        // The first case is rare. The next ones come with travellers.
        let chance = if sick > 0 { sick.min(30) * 9 } else { 0 } + 1;
        if self.calm[2] > 60 && random.chance(chance, if sick > 0 { 2_400 } else { 9_000 }) {
            self.epidemic = 7 + random.below(12) as u8;
            self.severity = (250 + random.below(750)) as u16;
            news.push(
                News::of(EventKind::EpidemicBegan, id)
                    .because(Because::World(Topic::Nature))
                    .about(Topic::Health)
                    .with(EffectKind::Share, i64::from(self.severity) * 1000)
                    .with(EffectKind::People, here.people),
            );
        }
    }

    /// Protests, strikes, and governments that do not resist them.
    fn streets(&mut self, id: CountryId, here: &Conditions, random: &mut Random, news: &mut Vec<News>) {
        let why = [Topic::Production, Topic::Prices, Topic::Jobs, Topic::Budget, Topic::Budget, Topic::Crime]
            [usize::from(self.worst.min(5))];
        let angriest = self
            .mood
            .iter()
            .enumerate()
            .filter(|&(at, _)| self.sizes[at] > here.people / 40)
            .min_by_key(|&(at, &mood)| (mood, at))
            .map_or(0, |(at, _)| at);
        if self.protest == 0 {
            let anger = (330_000 - self.approval).max(0) / 5_000 + (300 - self.mood[angriest]).max(0) / 4;
            if self.calm[0] > 12 && anger > 0 && random.chance(anger.min(60) as u32, 260) {
                self.protest = 1;
                news.push(
                    News::of(EventKind::ProtestsBegan, id)
                        .because(Because::Of(why))
                        // Whatever people shout, who lost a job is there too.
                        .because(Because::Of(if forces_out(here) { Topic::Jobs } else { Topic::Mood }))
                        .about(Topic::Mood)
                        .about(Topic::Streets)
                        .with(EffectKind::Topic, angriest as i64)
                        .with(EffectKind::Share, self.approval),
                );
            }
        } else {
            self.protest += 1;
            let tired = self.approval > 380_000 || random.chance(u32::from(self.protest).min(12), 30);
            if tired {
                (self.protest, self.calm[0]) = (0, 0);
                news.push(
                    News::of(EventKind::ProtestsEnded, id)
                        .because(Because::Of(Topic::Streets))
                        .about(Topic::Mood)
                        .about(Topic::Streets),
                );
            } else if self.protest > 3 && self.approval < 220_000 && random.chance(1, 7) {
                (self.protest, self.calm[0]) = (0, 0);
                news.push(
                    News::of(EventKind::GovernmentFell, id)
                        .because(Because::Of(Topic::Streets))
                        .because(Because::Of(why))
                        .about(Topic::Government)
                        .with(EffectKind::Share, self.approval),
                );
            }
        }
        let workers = self.mood[Crowd::Formal.index()].min(self.mood[Crowd::Servant.index()]);
        if self.calm[1] > 18 && workers < 360 && (here.inflation > 60_000 || here.growth < 0) && random.chance(1, 14) {
            self.calm[1] = 0;
            news.push(
                News::of(EventKind::StrikeBegan, id)
                    .because(Because::Of(if here.inflation > 60_000 { Topic::Prices } else { Topic::Jobs }))
                    .because(Because::Of(Topic::Mood))
                    .about(Topic::Mood)
                    .about(Topic::Streets)
                    .with(EffectKind::People, self.sizes[Crowd::Formal.index()] / 12),
            );
        }
    }
}
