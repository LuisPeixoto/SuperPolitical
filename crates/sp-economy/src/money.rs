//! Currencies and who takes care of them (ECO-04, ECO-05). Countries that share their money share its central bank.

use sp_core::random::stream;
use sp_core::{Because, Place};
use sp_core::{
    CountryId, Date, EffectKind, EventKind, News, ONE, PersonId, Random, Seed, Topic, codec, part, ratio, scale, toward,
};
use sp_geo::{Geography, Measure};

use crate::nation::{Nation, WILDEST};

/// Months with a meeting about interest: eight in a year.
const MEETINGS: [u8; 8] = [1, 3, 5, 6, 8, 9, 11, 12];
/// Interest goes in steps of a quarter of a point.
const STEP: i64 = 2_500;
/// Above this many times the prices of the first day, a currency loses three zeros.
const TOO_MANY_ZEROS: i64 = 300 * ONE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Currency {
    /// The country with the largest economy that uses it. `None` when nobody here does.
    pub home: Option<u32>,
    /// Price of a dollar against the first day.
    pub dollar: i64,
    /// How many times it lost three zeros.
    pub reforms: u8,
    /// Interest the central bank decided.
    pub policy: i64,
    pub target: i64,
    final_target: i64,
    /// How much people believe that the target will be reached.
    pub credibility: i64,
    /// How little the government can ask of the central bank.
    pub independence: i64,
    /// Interest that neither helps nor harms, above prices.
    pub neutral: i64,
    /// In cents of dollar of the world.
    pub reserves: i64,
    /// Part of the deposits that banks must keep in the central bank.
    pub requirement: i64,
    /// How much the last month changed the price of a dollar, beyond the difference of prices.
    pub slide: i64,
    /// Price of a dollar in the last 13 months, the newest first, without the lost zeros.
    pub past: Vec<i64>,
    /// Who leads the central bank, and until when.
    pub banker: Option<PersonId>,
    pub until: Date,
    /// From gentle (0) to hard (100) with prices.
    pub hardness: i64,
    /// Months since the currency last fell a lot.
    calm: u16,
}

codec!(Currency {
    home,
    dollar,
    reforms,
    policy,
    target,
    final_target,
    credibility,
    independence,
    neutral,
    reserves,
    requirement,
    slide,
    past,
    banker,
    until,
    hardness,
    calm,
});

/// What the members of a currency are living, weighed by what they produce.
#[derive(Clone, Copy, Debug, Default)]
pub struct Zone {
    pub inflation: i64,
    pub expected: i64,
    pub heat: i64,
    pub premium: i64,
    pub growth: i64,
    /// What is sold abroad and received from there, less what is bought, over the production.
    pub balance: i64,
    /// What a dollar of the world buys in the zone.
    pub worth: i64,
    /// Imports of a month, in dollars.
    pub imports: i64,
    pub credit: i64,
}

impl Currency {
    pub fn new(geography: &Geography, members: &[CountryId], day: Date) -> Self {
        let weigh = |measure: Measure| {
            let sum: i128 = members.iter().map(|&id| product(geography, id)).sum();
            let all: i128 = members
                .iter()
                .map(|&id| product(geography, id) * i128::from(geography.country(id).measure(measure)))
                .sum();
            if sum == 0 { 0 } else { (all / sum) as i64 }
        };
        let home = members.iter().copied().max_by_key(|&id| (product(geography, id), std::cmp::Reverse(id)));
        let inflation = weigh(Measure::Inflation).clamp(-10_000, 1_500_000);
        let wealth = members.iter().map(|&id| product(geography, id)).sum::<i128>()
            / members
                .iter()
                .map(|&id| i128::from(geography.total(geography.municipalities_of(id), sp_geo::Field::Population)))
                .sum::<i128>()
                .max(1)
            / 100;
        // Rich countries aim at 2%, and the ones that are still growing accept a little more.
        let final_target = if wealth > 25_000 {
            20_000
        } else if wealth > 6_000 {
            30_000
        } else {
            45_000
        };
        let independence = 300_000 + (wealth.min(50_000) as i64) * 11;
        let policy = weigh(Measure::DepositRate).max(inflation + 8_000).clamp(1_000, 1_200_000);
        Self {
            home: home.map(|id| id.0),
            dollar: ONE,
            reforms: 0,
            policy: policy / STEP * STEP,
            target: inflation.max(final_target).min(final_target.max(inflation * 7 / 10)),
            final_target,
            credibility: (independence - (inflation - final_target).abs()).clamp(100_000, 900_000),
            independence,
            neutral: (policy - inflation).clamp(5_000, 45_000),
            reserves: members.iter().map(|&id| geography.country(id).measure(Measure::Reserves).max(0)).sum(),
            requirement: 60_000 + (900_000 - independence).max(0) / 6,
            slide: 0,
            past: vec![ONE; 13],
            banker: None,
            until: day,
            hardness: 50,
            calm: 600,
        }
    }

    /// The price of a dollar follows the difference of prices and of interest, what the country sells and buys, and luck.
    pub fn float(
        &mut self,
        seed: Seed,
        at: usize,
        day: Date,
        zone: &Zone,
        world: &Zone,
        world_policy: i64,
    ) -> Option<News> {
        self.calm = self.calm.saturating_add(1);
        let mut random = Random::new(seed, stream::MONEY, at as u32, day);
        let wild = 9_000 + (zone.inflation.max(0) / 12).min(60_000) as u32;
        let luck = i64::from(random.below(2 * wild + 1)) - i64::from(wild);
        let prices = (zone.expected - world.expected) / 12;
        let interest = ((world_policy - world.expected) - (self.policy - zone.expected) + zone.premium)
            .clamp(-150_000, 400_000)
            / 20;
        let trade = (world.balance - zone.balance).clamp(-150_000, 150_000) / 40;
        // Money that got too cheap or too dear for what it buys comes back little by little.
        let back = (ONE - zone.worth).clamp(-500_000, 500_000) / 60;
        let mut slide = prices + interest + trade + back + luck;
        // The central bank sells dollars when they get dear too fast, while it has them.
        if slide > prices + 25_000 && self.reserves > zone.imports * 3 {
            let sold = self.reserves / 30;
            self.reserves -= sold;
            slide -= (slide - prices) / 3;
        } else if slide < prices && zone.balance > 0 {
            self.reserves += zone.imports / 25;
        }
        let slide = slide.clamp(-60_000, 450_000);
        self.slide = slide - prices;
        self.dollar = (self.dollar + part(self.dollar, slide)).max(ONE / 1000);
        self.past.pop();
        self.past.insert(0, self.dollar);
        let year = ratio(self.past[0], self.past[12]) - ONE;
        let quarter = ratio(self.past[0], self.past[3]) - ONE;
        if self.calm > 18 && quarter > 160_000 + prices.max(0) * 4 {
            self.calm = 0;
            let why = [
                (interest, Topic::Interest),
                (trade, Topic::Trade),
                (prices, Topic::Prices),
                (zone.premium / 20, Topic::Debt),
            ];
            let why = why.into_iter().max_by_key(|&(size, _)| size).map_or(Topic::Prices, |(_, topic)| topic);
            return Some(
                News::of(EventKind::CurrencyFell, CountryId(self.home?))
                    .because(Because::Of(why))
                    .because(Because::Of(Topic::Budget))
                    .about(Topic::Currency)
                    .with(EffectKind::Change, quarter)
                    .with(EffectKind::Share, year),
            );
        }
        None
    }

    /// Eight times a year somebody decides how much money costs.
    pub fn decide(&mut self, day: Date, zone: &Zone, approval: i64) -> Option<News> {
        let (_, month, _) = day.parts();
        self.target = toward(self.target, self.final_target, 30);
        let missed = (zone.inflation - self.target).abs();
        let earned = (ONE - missed * 8).clamp(80_000, 950_000);
        self.credibility = toward(self.credibility, part(earned, 500_000 + self.independence / 2), 24);
        // Banks lend too much: they have to keep more.
        self.requirement = toward(self.requirement, (60_000 + (zone.credit - ONE).max(0) / 8).min(400_000), 24);
        if !MEETINGS.contains(&month) {
            return None;
        }
        let neutral = self.neutral;
        self.neutral = toward(self.neutral, 14_000 + zone.premium / 2, 60);
        let hard = 700_000 + self.hardness * 12_000;
        let wanted =
            neutral + zone.expected + part((zone.inflation - self.target).min(150_000), hard) + (zone.heat - ONE) / 2;
        // A government that is losing votes wants cheap money, and some central banks listen.
        let asked = part((450_000 - approval).clamp(0, 400_000) / 8, ONE - self.independence);
        let wanted = (wanted - asked).clamp(0, WILDEST);
        let most = if missed > 100_000 { 100_000.max(self.policy / 3) } else { 12_500 };
        // Small doubts wait for the next meeting.
        if (wanted - self.policy).abs() < 8_000 + self.policy / 20 {
            return None;
        }
        let change = ((wanted - self.policy) / 2).clamp(-most, most) / STEP * STEP;
        if change == 0 {
            return None;
        }
        self.policy = (self.policy + change).max(0);
        let why = if (zone.inflation - self.target).abs() > (zone.heat - ONE).abs() / 2 {
            Topic::Prices
        } else {
            Topic::Production
        };
        let mut news = News::of(EventKind::RateDecided, CountryId(self.home?))
            .because(Because::Of(why))
            .because(Because::Of(Topic::Interest))
            .about(Topic::Interest)
            .with(EffectKind::Rate, self.policy)
            .with(EffectKind::Change, change);
        news.people.extend(self.banker);
        Some(news)
    }

    /// Prices with too many digits, or years of prices that run, end in new money. Sooner or later somebody finds a plan that works.
    pub fn needs_reform(&self, level: i64, inflation: i64, luck: bool) -> bool {
        level > TOO_MANY_ZEROS || (inflation > 500_000 && luck)
    }

    /// Whether the new money is worth a thousand of the old one. Nothing gets dearer or cheaper.
    pub fn loses_zeros(&self, level: i64) -> bool {
        level > TOO_MANY_ZEROS / 20
    }

    pub fn reform(&mut self, zeros: bool) {
        if zeros {
            self.dollar /= 1000;
            self.past.iter_mut().for_each(|past| *past /= 1000);
            self.reforms = self.reforms.saturating_add(1);
        }
        self.credibility = (self.credibility + 250_000).min(700_000);
        self.policy = self.policy.min(300_000);
    }
}

fn product(geography: &Geography, country: CountryId) -> i128 {
    i128::from(geography.total(geography.municipalities_of(country), sp_geo::Field::Gdp))
}

impl Zone {
    /// The average of the members.
    pub fn of(nations: &[Nation], members: &[CountryId]) -> Self {
        let mut sum = [0_i128; 8];
        let (mut weight, mut imports) = (0_i128, 0);
        for nation in members.iter().map(|id| &nations[id.index()]).filter(|nation| nation.active) {
            let own = i128::from(nation.year().max(1));
            weight += own;
            let traded = nation.demand.exports - nation.demand.imports;
            let values = [
                nation.inflation(),
                nation.expected,
                nation.heat(),
                nation.premium,
                nation.growth(),
                ratio(traded, nation.months[0]) + nation.support,
                nation.worth,
                ratio(nation.book.lent(), nation.year()),
            ];
            sum.iter_mut().zip(values).for_each(|(sum, value)| *sum += own * i128::from(value));
            imports += scale(nation.demand.imports, ONE, nation.worth);
        }
        let of = |at: usize| if weight == 0 { 0 } else { (sum[at] / weight) as i64 };
        Self {
            inflation: of(0),
            expected: of(1),
            heat: if weight == 0 { ONE } else { of(2) },
            premium: of(3),
            growth: of(4),
            balance: of(5),
            worth: if weight == 0 { ONE } else { of(6) },
            imports,
            credit: of(7),
        }
    }
}

pub fn reformed(home: CountryId) -> News {
    News { place: Place::Country(home), ..News::of(EventKind::CurrencyReformed, home) }
        .because(Because::Of(Topic::Prices))
        .about(Topic::Currency)
}
