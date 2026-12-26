//! What changes each month outside politics, and what that does to the rest of the country.

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventKind, News, ONE, Topic, part, ratio, scale, toward};
use sp_economy::{Basket, Sector};
use sp_institutions::Hands;
use sp_society::{Crowd, Service};

use crate::rules::{NONE, culture_rules};
use crate::{Culture, Life, PAST};

/// What a visitor leaves in the country, in cents of a dollar: more where everything costs more.
pub fn spends(rich: i64) -> i64 {
    45_000 + rich.min(90) * 1_100
}

/// Production of a person in a year, in thousands of dollars.
pub(crate) fn richness(hands: &Hands<'_, '_>, country: CountryId) -> i64 {
    let nation = &hands.scene.economy.nations[country.index()];
    scale(nation.year(), ONE, nation.worth.max(1)) / nation.people.max(1) / 100_000
}

/// What the leaders of a faith would think of who governs if nobody talked to them.
fn closeness(hands: &Hands<'_, '_>, country: CountryId, custom: i64) -> i64 {
    let geography = hands.scene.geography;
    let head = hands.scene.offices.holder(geography, sp_core::Place::Country(country)).map(|(person, ..)| person);
    let believes = head.map_or(0, |person| i64::from(hands.scene.traits(person).beliefs[1]) * 2 - 100);
    (720 - (believes - custom).abs() * 3).clamp(150, 850)
}

impl Life {
    pub fn new(hands: &mut Hands<'_, '_>, country: CountryId) -> Self {
        let rules = culture_rules();
        let of = hands.scene.geography.country(country);
        let rich = richness(hands, country);
        let nation = &hands.scene.economy.nations[country.index()];
        let people = nation.people;
        // Where the file says nothing: a part of the people, more in small and rich countries.
        let guess = people / 100 * (2 + rich.min(60) / 3) / (1 + people / 30_000_000);
        let visitors = rules.visitors_of(&of.code).unwrap_or(guess);
        let team = rules.team_of(&of.code).unwrap_or_else(|| (38 + (people / 1_000_000).min(60).isqrt() * 2).min(58));
        let faiths = rules.faiths_of(of);
        let trust = std::array::from_fn(|at| closeness(hands, country, rules.faiths[at].custom));
        let offer = hands.scene.society.climates[country.index()].average.offer;
        let net = i64::from(offer[Service::Internet.index()]);
        let signal = net * (rich * 12 + 60).min(620) / 1000;
        let culture = [rich / 2 + 14; 4].map(|level| level.min(70));
        let mut life = Self {
            visitors,
            visitors_before: visitors,
            first_visitors: visitors.max(1),
            given: 0,
            campaign: (rich / 3 + 8).min(45),
            open: rich > 25,
            pride: 0,
            pride_before: 0,
            first_pride: 0,
            glory: 0,
            team,
            titles: 0,
            culture,
            faiths,
            trust,
            met: [None; 8],
            rents: vec![(1000, 1000)],
            squeezed: None,
            first_wage: nation.average_wage().max(1),
            signal,
            online: net * (300 + signal) / 6_000,
            traffic: 0,
            first_traffic: 0,
            hired: 0,
            usual: 0,
            first_worth: nation.worth.max(1),
        };
        life.pride = life.proud(hands, country);
        (life.pride_before, life.first_pride) = (life.pride, life.pride);
        life.traffic = traffic(hands, country);
        life.first_traffic = life.traffic;
        life.usual = life.draws(hands, country);
        life
    }

    /// How proud people would be if nothing had just happened.
    fn proud(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let climate = &hands.scene.society.climates[country.index()];
        let culture: i64 =
            culture_rules().sectors.iter().zip(self.culture).map(|(sector, level)| sector.pride * level).sum::<i64>()
                / 6;
        (280 + culture + climate.trust / 5 + climate.approval / 8_000).clamp(100, 950)
    }

    /// The part of the people that lives from culture and from who visits.
    pub fn jobs(&self, people: i64) -> [i64; 4] {
        let sectors = &culture_rules().sectors;
        std::array::from_fn(|at| people / 1000 * sectors[at].jobs * (50 + self.culture[at]) / 1_000)
    }

    pub(crate) fn fits(&self) -> bool {
        self.visitors >= 0
            && self.visitors_before >= 0
            && self.first_visitors > 0
            && self.first_wage > 0
            && self.first_worth > 0
            && self.given.abs() <= ONE
            && self.glory.abs() < 10_000
            && [self.campaign, self.team].iter().chain(&self.culture).all(|level| (0..=100).contains(level))
            && [self.pride, self.signal, self.online]
                .iter()
                .chain(&self.trust)
                .chain(&self.faiths)
                .all(|value| (0..=1000).contains(value))
            && (0..=400).contains(&self.traffic)
            && (1..=PAST).contains(&self.rents.len())
            && self.rents.iter().all(|&(rent, wage)| rent > 0 && wage > 0)
    }
}

impl Life {
    /// What makes people come, less what keeps them away, in thousandths of the visitors of the first day.
    fn draws(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let nation = &hands.scene.economy.nations[country.index()];
        let climate = &hands.scene.society.climates[country.index()];
        let war = hands
            .affairs
            .conflicts
            .iter()
            .any(|one| one.is_open() && one.side_of(country).is_some() && one.dead.iter().sum::<i64>() > 0);
        // With a cheap currency and quiet prices, the same trip costs less.
        let cheap = (ratio(ratio(nation.worth, self.first_worth), nation.level.max(1)) - ONE).clamp(-400_000, 600_000);
        let fear = i64::from(climate.average.violence) / 6
            + if climate.epidemic > 0 { 250 } else { 0 }
            + if war { 550 } else { 0 };
        let sectors = &culture_rules().sectors;
        let see: i64 = sectors.iter().zip(self.culture).map(|(sector, level)| sector.visits * level).sum::<i64>() / 9;
        let calls = self.campaign * 2 + if self.open { 90 } else { 0 };
        cheap / 3_000 + see + calls + self.pride / 6 - fear
    }
}

/// Minutes lost each day by who lives in a city: many people, few buses and trains.
fn traffic(hands: &Hands<'_, '_>, country: CountryId) -> i64 {
    let climate = &hands.scene.society.climates[country.index()];
    let people = hands.scene.economy.nations[country.index()].people;
    let transport = i64::from(climate.average.offer[Service::Transport.index()]);
    (14 + (people / 100_000).min(4_000).isqrt() * 3 / 5 + (1000 - transport) * 58 / 1000).clamp(8, 180)
}

impl Culture {
    pub(crate) fn month(&mut self, hands: &mut Hands<'_, '_>, patents: &[i64]) {
        let lived = hands.scene.lived();
        let january = hands.scene.day.parts().1 == 1;
        let dollars = |hands: &Hands<'_, '_>, at: usize| {
            let nation = &hands.scene.economy.nations[at];
            scale(nation.year(), ONE, nation.worth.max(1))
        };
        let world: i64 = lived.iter().map(|country| dollars(hands, country.index())).sum::<i64>().max(1);
        if self.first_world == 0 {
            self.first_world = world;
        }
        let richer = ratio(world, self.first_world).clamp(500_000, 8 * ONE);
        let ideas: i64 = lived.iter().map(|country| patents[country.index()]).sum::<i64>().max(1);
        for country in lived {
            let at = country.index();
            let rich = richness(hands, country);
            self.visit(hands, country, richer);
            // Who invents receives from who uses: a quarter of a hundredth of what the world makes.
            let year = dollars(hands, at).max(1);
            let licences = scale(world / 400, patents[at], ideas) - year / 400;
            let life = &mut self.lives[at];
            let money = (life.visitors - life.first_visitors) * spends(rich) + licences;
            // What came with the first day is already in the accounts of the country.
            let gives = (ratio(money, year)).clamp(-60_000, 60_000);
            let before = life.given;
            life.given = toward(before, gives, 12);
            hands.scene.economy.nations[at].support += life.given - before;
            self.live_together(hands, country, january);
            self.home(hands, country);
            self.connect(hands, country, rich);
            self.work(hands, country, rich);
        }
    }

    /// Who comes: safety, prices, what there is to see and what is said abroad, against the first day.
    fn visit(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, richer: i64) {
        let now = self.lives[country.index()].draws(hands, country);
        let life = &self.lives[country.index()];
        let mut random = hands.scene.random(stream::CULTURE, country.0 | 1 << 28);
        let luck = i64::from(random.below(81)) - 40;
        // When the world has more money, it travels more.
        let goal = scale(life.first_visitors, (1000 + now - life.usual + luck).clamp(80, 2_600), 1000);
        self.lives[country.index()].visitors = toward(life.visitors, part(goal, richer), 14).max(0);
    }

    /// Pride, faith and what both do to who governs.
    fn live_together(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, january: bool) {
        let at = country.index();
        let goal = self.lives[at].proud(hands, country);
        let today = hands.scene.day;
        let mut random = hands.scene.random(stream::CULTURE, country.0 | 1 << 29);
        let rules = culture_rules();
        let thinks: Vec<i64> = rules.faiths.iter().map(|faith| closeness(hands, country, faith.custom)).collect();
        let schooled = hands.scene.society.climates[at].schooled;
        let life = &mut self.lives[at];
        life.glory = toward(life.glory, 0, 9);
        life.pride = toward(life.pride, (goal + life.glory).clamp(50, 1000), 5).clamp(0, 1000);
        if january {
            (life.pride_before, life.visitors_before) = (life.pride, life.visitors);
            // A generation of players goes and another one comes.
            life.team = (life.team + i64::from(random.below(7)) - 3).clamp(15, 97);
            // With more school and more time, some people leave the faith of their parents.
            let leaves = (schooled / 250_000).min(3);
            let largest = (0..life.faiths.len()).filter(|&one| one != NONE).max_by_key(|&one| (life.faiths[one], one));
            if let Some(largest) = largest.filter(|&one| life.faiths[one] > leaves * 20) {
                life.faiths[largest] -= leaves;
                life.faiths[NONE] += leaves;
            }
        }
        for (one, &thinks) in thinks.iter().enumerate() {
            // A meeting is remembered for a year.
            let met = life.met[one].map_or(0, |day| (360 - (today.days() - day.days())).max(0) / 2);
            life.trust[one] = toward(life.trust[one], (thinks + i64::from(met)).min(1000), 7).clamp(0, 1000);
        }
        let mut push = [0_i64; Crowd::COUNT];
        let glad = (life.pride - life.first_pride) / 60;
        push.iter_mut().for_each(|one| *one += glad.clamp(-6, 6));
        // Leaders of a faith are heard by who goes there the most.
        let heard: i64 = (0..life.faiths.len())
            .filter(|&one| one != NONE)
            .map(|one| (life.trust[one] - 500) * life.faiths[one] / 1000)
            .sum::<i64>();
        for (crowd, weight) in [(Crowd::Retired, 36), (Crowd::Informal, 60), (Crowd::Farmer, 60)] {
            push[crowd.index()] += (heard / weight).clamp(-5, 5);
        }
        let government = &mut hands.governments.nations[at];
        for (said, push) in government.said.iter_mut().zip(push) {
            *said = (*said + push).clamp(-150, 150);
        }
    }

    /// Rents against wages: when they run away, who does not own a home pays with everything else.
    fn home(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let at = country.index();
        let nation = &hands.scene.economy.nations[at];
        // Wages are counted without inflation, so rents are too.
        let rent = (ratio(nation.parts[Basket::Housing.index()], nation.level.max(1)) / 1000).max(1);
        let life = &mut self.lives[at];
        let wage = ratio(nation.average_wage().max(1), life.first_wage).max(1000) / 1000;
        life.rents.insert(0, (rent, wage));
        life.rents.truncate(PAST);
        let old = life.rents.get(12).or(life.rents.last()).copied().unwrap_or((rent, wage));
        // How much more the rent grew than the pay in a year, in thousandths.
        let gap = rent * 1000 / old.0.max(1) - wage * 1000 / old.1.max(1);
        let push = (gap / 12).clamp(-1, 8);
        let told = life.squeezed.is_some_and(|day| hands.scene.day.days() - day.days() < 700);
        if gap > 90 && !told {
            life.squeezed = Some(hands.scene.day);
        }
        let government = &mut hands.governments.nations[at];
        for crowd in [Crowd::Informal, Crowd::Student] {
            let said = &mut government.said[crowd.index()];
            *said = (*said - push).clamp(-150, 150);
        }
        if gap > 90 && !told {
            hands.scene.write(
                News::of(EventKind::RentsSoared, country)
                    .because(Because::Of(Topic::Prices))
                    .about(Topic::Mood)
                    .with(EffectKind::Change, gap * 1000),
            );
        }
    }

    /// Telephones, sales without a shop and hours lost in the traffic change what a country can make.
    fn connect(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, rich: i64) {
        let at = country.index();
        let offer = hands.scene.society.climates[at].average.offer;
        let net = i64::from(offer[Service::Internet.index()]);
        let minutes = traffic(hands, country);
        let life = &mut self.lives[at];
        let signal = (life.signal + if life.signal < net { 1 + rich / 14 } else { -1 }).clamp(0, 1000);
        let online = net * (300 + signal) / 6_000;
        let (more_signal, more_online) = (signal - life.signal, online - life.online);
        let late = minutes - life.traffic;
        (life.signal, life.online) = (signal, online);
        life.traffic = minutes;
        let bored = minutes - life.first_traffic;
        let nation = &mut hands.scene.economy.nations[at];
        // The whole country on a fast signal makes one and a half in a hundred more; ten minutes a day are a little less than one in a hundred.
        let gain = more_signal * 15 + more_online * 20 - late * 800;
        nation.capacity += part(nation.capacity, gain);
        nation.productivity += part(nation.productivity, gain);
        // A shop that closes leaves people without work for some time.
        let shops = nation.jobs()[Sector::Commerce.index()];
        nation.employed = (nation.employed - (shops * more_online / 4_000).max(0)).max(1);
        let said = &mut hands.governments.nations[at].said[Crowd::Formal.index()];
        *said = (*said - (bored / 6).clamp(-3, 3)).clamp(-150, 150);
    }

    /// Hotels, stages and museums hire.
    fn work(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, rich: i64) {
        let at = country.index();
        let people = hands.scene.economy.nations[at].people;
        let life = &mut self.lives[at];
        let first = [rich / 2 + 14; 4].map(|level: i64| level.min(70));
        let was = Life { culture: first, ..life.clone() }.jobs(people).iter().sum::<i64>();
        let visits = (life.visitors - life.first_visitors) / 28;
        let goal = life.jobs(people).iter().sum::<i64>() - was + visits;
        let now = toward(life.hired, goal, 10);
        let nation = &mut hands.scene.economy.nations[at];
        let room = (nation.force - nation.employed).max(0) / 6;
        let hires = (now - life.hired).min(room);
        nation.employed = (nation.employed + hires).max(1);
        life.hired += hires;
    }
}
