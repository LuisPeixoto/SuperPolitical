//! Companies (ECO-06, ECO-07). Most of them are counted. The largest of each country have a name, an owner and a life: they are a part of their
//! sector, never something more, so giving a name to one changes no total (SIM-01).

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventKind, MunicipalityId, News, ONE, PersonId, Random, Seed, Topic,
    apportion, codec, part, ratio, scale, toward,
};
use sp_geo::{Field, Geography};

use crate::book::Debtor;
use crate::links::Links;
use crate::nation::{BANKS, Nation, RECESSION};
use crate::sector::{Product, Sector};

/// What companies sell is about twice what they add to what they bought.
const TURNOVER: i64 = 1_900_000;
/// How much of each sector large companies have against a mine or a power company, in hundredths. There are farms and shops everywhere.
const CONCENTRATED: [i64; Sector::COUNT - 1] = [10, 100, 32, 100, 22, 9, 75, 38];
/// All the companies with a name in a sector never have more than this part of it.
const MOST: i64 = 650_000;
/// More cents than any company can have. Only a damaged file says more.
const RICHEST: i64 = 100_000_000_000_000_000;
/// How a name is written: with the family, with the place, with the country and so on. The interface has the words.
pub const STYLES: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Company {
    pub country: CountryId,
    pub town: MunicipalityId,
    /// Its position in `Sector`.
    pub sector: u8,
    /// The family that gives the name, in the culture of the country, and how it is written.
    pub family: u16,
    pub style: u8,
    /// Who has most of it. The state, when nobody does.
    pub owner: Option<PersonId>,
    /// Part of it that belongs to the owner, in millionths.
    pub control: i64,
    pub founded: Date,
    /// The day it closed or was bought, and by which company.
    pub ended: Option<Date>,
    pub buyer: Option<u32>,
    /// Its part of the sector of its country.
    pub share: i64,
    /// How well it is led, in thousandths.
    pub skill: i64,
    pub staff: i64,
    /// In a year, in cents.
    pub revenue: i64,
    pub profit: i64,
    pub debt: i64,
    /// Chance of closing in the next year.
    pub risk: i64,
    /// Revenue of a year ago, to see how much it grew.
    pub before: i64,
}

codec!(Company {
    country,
    town,
    sector,
    family,
    style,
    owner,
    control,
    founded,
    ended,
    buyer,
    share,
    skill,
    staff,
    revenue,
    profit,
    debt,
    risk,
    before,
});

/// The companies without a name of a country.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Crowd {
    pub count: i64,
    /// In the last month.
    pub opened: i64,
    pub closed: i64,
    pub merged: i64,
}

codec!(Crowd { count, opened, closed, merged });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Companies {
    pub list: Vec<Company>,
    pub crowds: Vec<Crowd>,
}

codec!(Companies { list, crowds });

/// Somebody new for a company: a person of the country and the number of a family name.
pub type Invent<'a> = dyn FnMut(CountryId, &mut Random) -> (PersonId, u16) + 'a;

/// How many companies of a country have a name, by what it produces in a year.
fn places(year: i64) -> usize {
    let billions = (year / 100_000_000_000).max(0) as u64;
    if billions < 8 { 0 } else { (billions.isqrt() * 2 / 7).clamp(2, 48) as usize }
}

impl Companies {
    pub fn new(
        geography: &Geography,
        links: &Links,
        nations: &[Nation],
        seed: Seed,
        day: Date,
        invent: &mut Invent<'_>,
    ) -> Self {
        let crowds = geography
            .country_ids()
            .map(|id| Crowd {
                count: geography.total(geography.municipalities_of(id), Field::Companies),
                ..Crowd::default()
            })
            .collect();
        let mut companies = Self { list: Vec::new(), crowds };
        for id in geography.country_ids() {
            let nation = &nations[id.index()];
            let mut random = Random::new(seed, stream::COMPANIES, id.0, day);
            let weights: Vec<u64> = nation.output[..Sector::Public.index()].iter().map(|&o| o.max(0) as u64).collect();
            for (sector, count) in apportion(places(nation.year()) as u64, &weights).into_iter().enumerate() {
                for rank in 0..count as i64 {
                    // The first of a sector is much larger than the fourth.
                    let share = 1_300 / (rank + 1) * i64::from(60 + random.below(80)) * CONCENTRATED[sector] / 100;
                    let years = 3 + random.below(110) as i32;
                    let founded = day.plus_days(-(years * 365 + random.below(365) as i32));
                    let company = found(geography, links, id, sector, share, founded, &mut random, invent);
                    companies.list.push(company);
                }
            }
        }
        for company in &mut companies.list {
            let nation = &nations[company.country.index()];
            company.count(nation, 60_000);
            company.debt = part(company.revenue, 250_000);
            company.before = company.revenue;
        }
        companies
    }

    /// The ones of a country that are open, with their numbers.
    pub fn of(&self, country: CountryId) -> impl Iterator<Item = (u32, &Company)> {
        self.list
            .iter()
            .enumerate()
            .filter(move |(_, company)| company.country == country && company.ended.is_none())
            .map(|(at, company)| (at as u32, company))
    }

    /// A month of competition: some grow, some buy others, some do not make it.
    #[expect(clippy::too_many_arguments, reason = "each one belongs to another system")]
    pub fn month(
        &mut self,
        geography: &Geography,
        links: &Links,
        nations: &mut [Nation],
        rates: &[i64],
        seed: Seed,
        day: Date,
        invent: &mut Invent<'_>,
    ) -> Vec<News> {
        let mut news = Vec::new();
        let mut open: Vec<Vec<u32>> = vec![Vec::new(); nations.len()];
        for (at, company) in self.list.iter().enumerate().filter(|(_, company)| company.ended.is_none()) {
            open[company.country.index()].push(at as u32);
        }
        for id in geography.country_ids() {
            let nation = &mut nations[id.index()];
            if !nation.active {
                continue;
            }
            let mut random = Random::new(seed, stream::COMPANIES, id.0, day);
            self.count_crowd(nation, id, &mut random);
            let mine = &open[id.index()];
            let rate = rates[id.index()] + nation.spread;
            for &at in mine {
                self.list[at as usize].compete(nation, rate, &mut random);
            }
            self.limit(mine);
            for &at in mine {
                let company = self.list[at as usize];
                if company.ended.is_some() {
                    continue;
                }
                if random.below(ONE as u32) < (company.risk / 12) as u32 && company.risk > 60_000 {
                    news.push(self.fail(at, nation, rate, day));
                } else if company.risk > 45_000
                    && random.chance(1, 40)
                    && let Some(buyer) = self.buyer(mine, at)
                {
                    news.push(self.merge(buyer, at, day));
                    self.crowds[id.index()].merged += 1;
                }
            }
            let left = mine.iter().filter(|&&at| self.list[at as usize].ended.is_none()).count();
            if left < places(nation.year()) && random.chance(1, 14) {
                let weights: Vec<u64> =
                    nation.output[..Sector::Public.index()].iter().map(|&o| o.max(0) as u64).collect();
                let sector = weighted(&mut random, &weights);
                let share = (150 + i64::from(random.below(200))) * CONCENTRATED[sector];
                let years = 4 + random.below(12) as i32;
                let mut new =
                    found(geography, links, id, sector, share, day.plus_days(-years * 365), &mut random, invent);
                new.skill = 1080 + i64::from(random.below(160));
                new.count(nation, 80_000);
                (new.debt, new.before) = (part(new.revenue, 200_000), new.revenue);
                let at = self.list.len() as i64;
                let mut told = News::of(EventKind::CompanyFounded, id)
                    .because(Because::Of(Topic::Production))
                    .because(Because::Of(Topic::Interest))
                    .with(EffectKind::Company, at)
                    .with(EffectKind::Sector, sector as i64)
                    .with(EffectKind::People, new.staff);
                told.people.extend(new.owner);
                news.push(told);
                self.list.push(new);
            }
        }
        news
    }

    /// Small companies open when things go well and close when money is dear or nobody buys.
    fn count_crowd(&mut self, nation: &Nation, id: CountryId, random: &mut Random) {
        let crowd = &mut self.crowds[id.index()];
        let heat = nation.heat() - ONE;
        let opens = (9_500 + heat / 12 + (nation.confidence - ONE) / 25).clamp(3_000, 18_000);
        let closes = (8_200 - heat / 9 + (nation.unpaid[1] - 15_000).max(0) / 8).clamp(4_000, 22_000);
        let mut some = |rate: i64| {
            let exact = i128::from(crowd.count) * i128::from(rate);
            (exact / i128::from(ONE)) as i64 + i64::from(random.below(ONE as u32) < (exact % i128::from(ONE)) as u32)
        };
        let (opened, closed) = (some(opens), some(closes));
        *crowd = Crowd { count: (crowd.count + opened - closed).max(0), opened, closed, merged: 0 };
    }

    /// The ones with a name never have a whole sector.
    fn limit(&mut self, mine: &[u32]) {
        let mut sums = [0; Sector::COUNT];
        for &at in mine {
            let company = &self.list[at as usize];
            sums[usize::from(company.sector)] += company.share;
        }
        for &at in mine {
            let company = &mut self.list[at as usize];
            let sum = sums[usize::from(company.sector)];
            if sum > MOST {
                company.share = scale(company.share, MOST, sum);
            }
        }
    }

    /// The best led of the same sector, if it can pay.
    fn buyer(&self, mine: &[u32], sick: u32) -> Option<u32> {
        let sector = self.list[sick as usize].sector;
        mine.iter()
            .copied()
            .filter(|&at| {
                let other = &self.list[at as usize];
                at != sick && other.ended.is_none() && other.sector == sector && other.risk < 15_000 && other.profit > 0
            })
            .max_by_key(|&at| (self.list[at as usize].skill, std::cmp::Reverse(at)))
    }

    fn merge(&mut self, buyer: u32, sold: u32, day: Date) -> News {
        let old = self.list[sold as usize];
        let new = &mut self.list[buyer as usize];
        // Some customers go to the others.
        new.share += old.share * 8 / 10;
        new.debt += old.debt * 7 / 10;
        new.skill -= 40;
        let (owner, sector, country) = (new.owner, new.sector, new.country);
        let old = &mut self.list[sold as usize];
        (old.ended, old.buyer) = (Some(day), Some(buyer));
        let mut told = News::of(EventKind::CompanyMerged, country)
            .because(Because::Of(Topic::Companies))
            .because(Because::Of(Topic::Interest))
            .about(Topic::Companies)
            .with(EffectKind::Company, i64::from(buyer))
            .with(EffectKind::Company, i64::from(sold))
            .with(EffectKind::Sector, i64::from(sector))
            .with(EffectKind::People, old.staff);
        told.people.extend(owner);
        told
    }

    fn fail(&mut self, at: u32, nation: &mut Nation, rate: i64, day: Date) -> News {
        let company = &mut self.list[at as usize];
        company.ended = Some(day);
        // The banks never see a part of what they lent.
        let lost = (company.debt * 4 / 10).min(nation.book.owed(Debtor::Companies) / 25).max(0);
        nation.book.default(Debtor::Companies, lost);
        let weight = ratio(company.revenue, nation.year().max(1));
        nation.confidence = (nation.confidence - weight.min(60_000)).max(600_000);
        let why = if nation.going[RECESSION] {
            Topic::Production
        } else if rate - nation.expected > 90_000 {
            Topic::Interest
        } else if nation.since[BANKS] < 18 {
            Topic::Banks
        } else if usize::from(company.sector) == Sector::of(Product::Food).index() && nation.drought > 0 {
            Topic::Nature
        } else {
            Topic::Trade
        };
        let mut told = News::of(EventKind::CompanyFailed, company.country)
            .because(Because::Of(why))
            .because(Because::Of(Topic::Interest))
            .about(Topic::Companies)
            .with(EffectKind::Company, i64::from(at))
            .with(EffectKind::Sector, i64::from(company.sector))
            .with(EffectKind::People, company.staff)
            .with(EffectKind::Cents, lost);
        told.people.extend(company.owner);
        told
    }

    /// Together, the companies with a name are a part of their sectors.
    pub fn verify(&self, geography: &Geography, nations: &[Nation]) -> Vec<String> {
        let mut shares = vec![[0_i64; Sector::COUNT]; nations.len()];
        for company in self.list.iter().filter(|company| company.ended.is_none()) {
            shares[company.country.index()][usize::from(company.sector)] += company.share;
        }
        shares
            .iter()
            .enumerate()
            .filter(|(_, sectors)| sectors.iter().any(|&share| !(0..=ONE).contains(&share)))
            .map(|(at, _)| format!("{}: its large companies are more than their sectors", geography.countries[at].name))
            .collect()
    }

    pub fn fits(&self, geography: &Geography, people: usize) -> bool {
        self.crowds.len() == geography.countries.len()
            && self.list.iter().all(|company| {
                company.country.index() < geography.countries.len()
                    && geography.municipalities_of(company.country).contains(&company.town.index())
                    && usize::from(company.sector) < Sector::Public.index()
                    && company.style < STYLES
                    && company.owner.is_none_or(|owner| owner.index() < people)
                    && company.buyer.is_none_or(|buyer| (buyer as usize) < self.list.len())
                    && (0..=ONE).contains(&company.control)
                    && (0..=ONE).contains(&company.share)
                    && (0..=ONE).contains(&company.risk)
                    && (0..=2_000).contains(&company.skill)
                    && [company.revenue, company.debt, company.before, company.staff]
                        .iter()
                        .all(|amount| (0..=RICHEST).contains(amount))
                    && company.profit.abs() <= RICHEST
            })
    }
}

impl Company {
    /// What it sells and who works in it follow its part of the sector.
    fn count(&mut self, nation: &Nation, margin: i64) {
        let sector = usize::from(self.sector);
        self.revenue = part(part(nation.output[sector] * 12, self.share), TURNOVER);
        // Machines do more of the work in a large company.
        self.staff = part(nation.jobs()[sector], self.share) * 55 / 100;
        self.profit = part(self.revenue, margin);
    }

    /// A month against the others of its sector and against the sector itself.
    fn compete(&mut self, nation: &Nation, rate: i64, random: &mut Random) {
        let luck = i64::from(random.below(61)) - 30;
        self.skill = (toward(self.skill, 1000, 90) + luck).clamp(600, 1500);
        self.share +=
            scale(self.share, self.skill - 1000, 28_000) + scale(self.share, i64::from(random.below(9)) - 4, 1000);
        self.share = self.share.clamp(200, 420_000);
        let old = self.revenue;
        // Companies with money to spare earn more where everybody buys and less where everybody waits.
        let heat = (nation.heat() - ONE).clamp(-200_000, 50_000);
        let margin = 70_000 + (self.skill - 1000) * 260 + heat * 6 / 10;
        self.count(nation, margin);
        let interest = part(self.debt, (rate - nation.inflation()).clamp(5_000, 400_000));
        self.profit -= interest;
        // Losses become debt. Profits pay it, and pay the owners.
        self.debt = if self.profit < 0 {
            self.debt - self.profit / 12
        } else {
            (self.debt - self.profit / 36).max(self.revenue / 20)
        };
        // Who grows borrows to do it.
        self.debt += ((self.revenue - old) / 4).max(0);
        let owed = ratio(self.debt, self.revenue.max(1));
        let worry = (owed - 450_000).max(0) / 3 + (-ratio(self.profit, self.revenue.max(1)).max(-ONE)).max(0);
        self.risk = toward(self.risk, (4_000 + worry).min(700_000), 6);
        if random.chance(1, 12) {
            self.before = old;
        }
    }

    /// How much it grew against about a year ago.
    pub fn growth(&self) -> i64 {
        ratio(self.revenue, self.before.max(1)) - ONE
    }
}

#[expect(clippy::too_many_arguments, reason = "a company is born with all of it")]
fn found(
    geography: &Geography,
    links: &Links,
    country: CountryId,
    sector: usize,
    share: i64,
    founded: Date,
    random: &mut Random,
    invent: &mut Invent<'_>,
) -> Company {
    let towns = geography.municipalities_of(country);
    // It is where its sector is strong.
    let weights: Vec<u64> = links.weights_of(towns.clone()).iter().map(|w| w[sector] >> 8).collect();
    let town = MunicipalityId::from_index(towns.start + weighted(random, &weights));
    let (person, family) = invent(country, random);
    // Wells, power and banks sometimes belong to the state.
    let public = match sector {
        1 | 3 => random.chance(2, 5),
        6 => random.chance(1, 6),
        _ => random.chance(1, 40),
    };
    Company {
        country,
        town,
        sector: sector as u8,
        family,
        style: if public { STYLES - 1 } else { random.below(u32::from(STYLES) - 1) as u8 },
        owner: (!public).then_some(person),
        control: 180_000 + i64::from(random.below(620_000)),
        founded,
        ended: None,
        buyer: None,
        share,
        skill: 920 + i64::from(random.below(200)),
        staff: 0,
        revenue: 0,
        profit: 0,
        debt: 0,
        risk: 8_000,
        before: 0,
    }
}

fn weighted(random: &mut Random, weights: &[u64]) -> usize {
    let sum: u128 = weights.iter().map(|&w| u128::from(w)).sum();
    let mut left = (u128::from(random.next_u64()) * sum) >> 64;
    for (at, &weight) in weights.iter().enumerate() {
        if left < u128::from(weight) {
            return at;
        }
        left -= u128::from(weight);
    }
    0
}
