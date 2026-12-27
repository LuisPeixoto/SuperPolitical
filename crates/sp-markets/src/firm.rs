//! The company of the player (ECO-12, MOD-04): what it charges, what it pays, how much it makes, who has a part of it and where it is.

use sp_core::random::stream;
use sp_core::{
    Because, Date, EffectKind, EventId, EventKind, MunicipalityId, News, PersonId, RegionId, Topic, codec, part, ratio,
    scale, toward,
};
use sp_institutions::Hands;

use crate::Markets;
use crate::rules::market_rules;

/// Price, pay, how much of the capacity is used and advertising. Each one in thousandths of what is usual, but the last, which is of what is sold.
pub mod dial {
    pub const PRICE: usize = 0;
    pub const PAY: usize = 1;
    pub const LOAD: usize = 2;
    pub const ADS: usize = 3;
    pub const COUNT: usize = 4;
    pub const LEAST: [i64; COUNT] = [600, 700, 200, 0];
    pub const MOST: [i64; COUNT] = [1_600, 1_800, 1_000, 200];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partner {
    pub person: PersonId,
    /// In thousandths of the company.
    pub share: i64,
    /// From 0 to 100.
    pub mood: i64,
    pub since: Date,
}

codec!(Partner { person, share, mood, since });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Branch {
    pub town: MunicipalityId,
    /// What it can sell in a year when everything is used, in cents.
    pub capacity: i64,
    pub staff: i64,
    pub since: Date,
}

codec!(Branch { town, capacity, staff, since });

/// Something that may be good for the company, for some weeks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chance {
    pub number: u32,
    pub kind: u8,
    /// What it brings in a year, or what it costs, in cents.
    pub value: i64,
    pub until: Date,
}

codec!(Chance { number, kind, value, until });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firm {
    pub name: String,
    pub sector: u8,
    pub founded: Date,
    pub dials: [i64; dial::COUNT],
    pub partners: Vec<Partner>,
    pub branches: Vec<Branch>,
    pub cash: i64,
    pub debt: i64,
    /// How known it is, from 0 to 100, and how good what it makes is.
    pub brand: i64,
    pub quality: i64,
    /// What came in and what went out each month, the newest first.
    pub months: Vec<(i64, i64)>,
    pub chances: Vec<Chance>,
    /// Money of contracts, in a year, and until when.
    pub contracts: Vec<(i64, Date)>,
    pub event: EventId,
}

codec!(Firm {
    name,
    sector,
    founded,
    dials,
    partners,
    branches,
    cash,
    debt,
    brand,
    quality,
    months,
    chances,
    contracts,
    event
});

impl Firm {
    pub fn capacity(&self) -> i64 {
        self.branches.iter().map(|one| one.capacity).sum()
    }

    pub fn staff(&self) -> i64 {
        self.branches.iter().map(|one| one.staff).sum()
    }

    /// The part of the player, in thousandths.
    pub fn own(&self) -> i64 {
        1000 - self.partners.iter().map(|one| one.share).sum::<i64>()
    }

    /// Of the last twelve months.
    pub fn year(&self) -> (i64, i64) {
        let months = self.months.len().clamp(1, 12) as i64;
        let (sold, spent) =
            self.months.iter().take(12).fold((0, 0), |(sold, spent), month| (sold + month.0, spent + month.1));
        (sold * 12 / months, spent * 12 / months)
    }

    /// What somebody would pay for all of it.
    pub fn value(&self) -> i64 {
        let (sold, spent) = self.year();
        ((sold - spent) * 6 + sold * (20 + self.brand) / 200 + self.capacity() / 5 + self.cash - self.debt).max(0)
    }

    /// The chance of closing in a year, from 0 to 100.
    pub fn risk(&self) -> i64 {
        let (sold, spent) = self.year();
        let loses = ratio((spent - sold).max(0), sold.max(1)) / 10_000;
        let owes = ratio(self.debt, sold.max(1)) / 25_000;
        let safe = ratio(self.cash.max(0), sold.max(1)) / 12_000;
        (4 + loses * 2 + owes - safe).clamp(1, 95)
    }

    pub fn fits(&self, people: usize, towns: usize, next: EventId) -> bool {
        self.name.chars().count() <= 40
            && self.sector < 8
            && self.dials.iter().enumerate().all(|(at, value)| (dial::LEAST[at]..=dial::MOST[at]).contains(value))
            && self.partners.iter().all(|one| one.person.index() < people && (1..1000).contains(&one.share))
            && self.own() > 0
            && !self.branches.is_empty()
            && self.branches.len() <= 12
            && self.branches.iter().all(|one| one.town.index() < towns && one.capacity >= 0 && one.staff >= 0)
            && self.months.len() <= 61
            && self.chances.iter().all(|one| usize::from(one.kind) < market_rules().chances.len())
            && [self.cash, self.debt, self.brand, self.quality].iter().all(|value| value.abs() < 1 << 55)
            && self.event < next
    }
}

/// What a place with some people can sell in a year for a company that begins: some dozens of wages.
pub fn first_capacity(hands: &Hands<'_, '_>, home: MunicipalityId, size: i64) -> i64 {
    let country = hands.scene.geography.country_of(home);
    hands.scene.economy.nations[country.index()].average_wage() * 26 * size
}

impl Markets {
    pub(crate) fn found(
        &mut self,
        hands: &mut Hands<'_, '_>,
        (name, sector, home): (String, u8, MunicipalityId),
        size: i64,
        cause: EventId,
    ) -> EventId {
        let country = hands.scene.geography.country_of(home);
        let capacity = first_capacity(hands, home, size);
        let wage = hands.scene.economy.nations[country.index()].average_wage().max(1);
        let mut news = News::of(EventKind::FirmChanged, country)
            .because(Because::Event(cause))
            .because(Because::Of(Topic::Companies))
            .with(EffectKind::Choice, 0)
            .with(EffectKind::Sector, sector.into());
        if let Some(person) = hands.home_person() {
            news = news.person(person);
        }
        let event = hands.scene.write(news);
        self.firm = Some(Firm {
            name,
            sector,
            founded: hands.scene.day,
            dials: [1000, 1000, 760, 20],
            partners: Vec::new(),
            branches: vec![Branch {
                town: home,
                capacity,
                staff: (capacity / wage / 3).max(1),
                since: hands.scene.day,
            }],
            cash: capacity / 12,
            debt: 0,
            brand: 12 + size.min(20),
            quality: 50,
            months: Vec::new(),
            chances: Vec::new(),
            contracts: Vec::new(),
            event,
        });
        event
    }

    /// People who would buy from the company in a year, with what it charges and how known it is.
    pub fn demand(&self, hands: &Hands<'_, '_>, firm: &Firm) -> i64 {
        firm.branches
            .iter()
            .map(|branch| {
                let country = hands.scene.geography.country_of(branch.town);
                let nation = &hands.scene.economy.nations[country.index()];
                let region = hands.scene.geography.municipalities.regions[branch.town.index()];
                let towns = hands.scene.geography.municipalities_of_region(RegionId::from_index(region.index()));
                let people = hands.scene.population.of_towns(towns) as i64;
                let all = nation.output.iter().sum::<i64>().max(1);
                // What the region buys from the sector in a year.
                let market = scale(
                    scale(nation.year(), nation.output[usize::from(firm.sector)], all),
                    people,
                    nation.people.max(1),
                );
                // A company cannot be more than a part of its region, however good it is.
                let most = market / 6;
                let pull = 380 + firm.brand * 7 + firm.quality * 4 + firm.dials[dial::ADS] * 2;
                let price = firm.dials[dial::PRICE];
                let dear = 1000 * 1000 / price * 1000 / price * 1000 / price;
                let mood = nation.confidence / 1000;
                (branch.capacity * pull / 1000 * dear / 1000 * mood / 1000).min(most)
            })
            .sum()
    }

    /// A month of the company.
    pub(crate) fn firm_month(&mut self, hands: &mut Hands<'_, '_>) {
        let Some(mut firm) = self.firm.take() else { return };
        let home = firm.branches[0].town;
        let country = hands.scene.geography.country_of(home);
        let mut random = hands.scene.random(stream::FIRMS, 1);
        let nation = &hands.scene.economy.nations[country.index()];
        let policy = hands.scene.economy.currency_of(hands.scene.geography, country).policy;
        let wanted = self.demand(hands, &firm) / 12;
        let made = part(firm.capacity() / 12, firm.dials[dial::LOAD] * 1000);
        let luck = 930 + i64::from(random.below(141));
        let contracts: i64 = firm.contracts.iter().map(|(value, _)| value / 12).sum();
        // Things are sold by their price: the same number of them brings more when it is higher.
        let sold = scale(wanted.min(made) * luck / 1000, firm.dials[dial::PRICE], 1000) + contracts;
        let wages = firm.staff() * nation.average_wage() / 12 * firm.dials[dial::PAY] / 1000;
        let bought = made * 46 / 100 + contracts * 60 / 100;
        let ads = part(sold, firm.dials[dial::ADS] * 1000);
        let interest = part(firm.debt, policy + 60_000) / 12;
        let taxes = part((sold - wages - bought - ads - interest).max(0), nation.taxes[1].clamp(0, 600_000));
        let spent = wages + bought + ads + interest + taxes + firm.capacity() / 260;
        firm.months.insert(0, (sold, spent));
        firm.months.truncate(61);
        let profit = sold - spent;
        firm.cash += profit;
        // Pay brings better people, and better people make better things.
        firm.quality = toward(firm.quality, (firm.dials[dial::PAY] - 1000) / 9 + 54, 14).clamp(5, 98);
        let known = 18 + firm.quality / 3 + firm.dials[dial::ADS] / 4 + i64::from(sold > wanted / 2) * 8;
        firm.brand = toward(firm.brand, known.clamp(3, 97), 16).clamp(1, 98);
        for partner in &mut firm.partners {
            partner.mood = toward(partner.mood, if profit > 0 { 72 } else { 24 }, 8);
        }
        // A part of a good month goes to who owns it, and the rest stays to grow.
        if profit > 0 && firm.cash > spent {
            let shared = profit * 4 / 10;
            firm.cash -= shared;
            let mine = shared * firm.own() / 1000;
            if let Some(career) = &mut hands.elections.career {
                career.savings = career.savings.saturating_add(mine);
            }
        }
        firm.contracts.retain(|(_, until)| *until > hands.scene.day);
        firm.chances.retain(|one| one.until > hands.scene.day);
        if firm.chances.len() < 3 && random.chance(1, 3) {
            self.next += 1;
            let kind = random.below(market_rules().chances.len() as u32) as u8;
            let rule = &market_rules().chances[usize::from(kind)];
            let value = scale(sold.max(1) * 12, rule.size * i64::from(60 + random.below(90)), 100_000).max(1);
            firm.chances.push(Chance {
                number: self.next,
                kind,
                value,
                until: hands.scene.day.plus_days(40 + random.below(60) as i32),
            });
        }
        let broke = firm.cash < 0 && firm.debt + (-firm.cash) > firm.capacity() / 2;
        if firm.cash < 0 && !broke {
            // The bank covers it, for a price.
            firm.debt -= firm.cash;
            firm.cash = 0;
        } else if firm.debt > 0 && firm.cash > spent * 3 {
            let pays = (firm.cash - spent * 3).min(firm.debt / 12 + 1);
            (firm.cash, firm.debt) = (firm.cash - pays, firm.debt - pays);
        }
        if broke {
            let mut news = News::of(EventKind::FirmChanged, country)
                .because(Because::Event(firm.event))
                .because(Because::Of(Topic::Production))
                .with(EffectKind::Choice, 4)
                .with(EffectKind::People, firm.staff());
            if let Some(person) = hands.home_person() {
                news = news.person(person);
            }
            hands.scene.write(news);
            return;
        }
        self.firm = Some(firm);
    }
}
