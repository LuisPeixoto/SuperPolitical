//! Two worlds that are the same except for one decision. What is different afterwards was caused by it.

use std::sync::LazyLock;

use sp_core::{Date, ONE, Seed, ratio};
use sp_economy::{Area, Around, Basket, Economy, Flow, Links, Nation, Outside, Tax};
use sp_geo::{Field, Geography, package};

static GEOGRAPHY: LazyLock<Geography> = LazyLock::new(|| {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/world.pack")).unwrap();
    package::read(&bytes).unwrap().0.keep(&["BR", "US", "DE", "CN", "AR", "UY", "NG", "JP", "FR"])
});

struct Twin {
    economy: Economy,
    links: Links,
    around: Vec<Around>,
    quality: Vec<u16>,
    months: i32,
}

impl Twin {
    fn new() -> Self {
        let geography = &*GEOGRAPHY;
        let links = Links::new(geography);
        let total = |id, field| geography.total(geography.municipalities_of(id), field);
        let around: Vec<Around> = geography
            .country_ids()
            .map(|id| Around {
                force: total(id, Field::LabourForce),
                people: total(id, Field::Population),
                old: total(id, Field::Population) / 9,
                networks: ONE,
                schooling: ONE,
                approval: 450_000,
                market: 50,
            })
            .collect();
        let employed: Vec<i64> =
            geography.country_ids().map(|id| total(id, Field::LabourForce) - total(id, Field::Unemployed)).collect();
        let economy = Economy::new(geography, &links, "2026-01-01".parse().unwrap(), &around, &employed);
        Self { economy, links, around, quality: vec![500; geography.municipalities.names.len()], months: 0 }
    }

    fn live(&mut self, months: i32, mut decide: impl FnMut(&mut Economy)) {
        for _ in 0..months {
            self.months += 1;
            let day = Date::new(2026 + self.months / 12, (self.months % 12 + 1) as u8, 1).unwrap();
            decide(&mut self.economy);
            let outside = Outside { around: &self.around, quality: &self.quality };
            self.economy.month(&GEOGRAPHY, &self.links, Seed::new(5), day, &outside);
            assert_eq!(self.economy.verify(&GEOGRAPHY), Vec::<String>::new());
        }
    }

    fn brazil(&self) -> &Nation {
        &self.economy.nations[GEOGRAPHY.country_by_code("BR").unwrap().index()]
    }
}

fn currency() -> usize {
    usize::from(GEOGRAPHY.country(GEOGRAPHY.country_by_code("BR").unwrap()).currency)
}

/// Two points more of interest: first who invests waits, then less is made, people lose work, and prices slow down at the end (SIM-09).
#[test]
fn dear_money_cools_the_country_one_step_at_a_time() {
    let (mut calm, mut shocked) = (Twin::new(), Twin::new());
    let mut history = Vec::new();
    for month in 0..36 {
        calm.live(1, |_| {});
        let usual = calm.economy.currencies[currency()].policy;
        shocked.live(1, |economy| {
            if month < 24 {
                economy.currencies[currency()].policy = usual + 20_000
            }
        });
        let (a, b) = (calm.brazil(), shocked.brazil());
        history.push([
            ratio(b.demand.investment, a.demand.investment) - ONE,
            ratio(b.months[0], a.months[0]) - ONE,
            b.idle() - a.idle(),
            b.inflation() - a.inflation(),
        ]);
    }
    let first =
        |at: usize, strong: i64| history.iter().position(|h| if strong < 0 { h[at] < strong } else { h[at] > strong });
    let (invested, made, idle, prices) = (first(0, -8_000), first(1, -3_000), first(2, 1_000), first(3, -1_500));
    assert!(invested.is_some() && made.is_some() && idle.is_some() && prices.is_some(), "{history:?}");
    assert!(invested <= made && made <= idle && idle <= prices, "{invested:?} {made:?} {idle:?} {prices:?}");
    assert!(history.iter().all(|h| h[1].abs() < 60_000), "two points do not break a country: {history:?}");
}

/// A tenth more of the tax on what is bought: the nation receives more and owes less, and companies keep less.
#[test]
fn a_tax_moves_money_from_companies_to_the_nation() {
    let (mut calm, mut taxed) = (Twin::new(), Twin::new());
    calm.live(6, |_| {});
    taxed.live(6, |_| {});
    assert_eq!(calm.economy, taxed.economy, "without a decision both are the same");
    let brazil = GEOGRAPHY.country_by_code("BR").unwrap().index();
    let rate = &mut taxed.economy.nations[brazil].taxes[Tax::Consumption.index()];
    *rate += *rate / 10;
    calm.live(1, |_| {});
    taxed.live(1, |_| {});
    let of = |twin: &Twin, flow| twin.brazil().book.flow(flow);
    let more = of(&taxed, Flow::ConsumptionTax) - of(&calm, Flow::ConsumptionTax);
    assert!(
        (more - of(&calm, Flow::ConsumptionTax) / 10).abs() <= of(&calm, Flow::ConsumptionTax) / 1000,
        "a tenth more: {more}"
    );
    assert!(taxed.brazil().profits < calm.brazil().profits);
    calm.live(24, |_| {});
    taxed.live(24, |_| {});
    assert!(taxed.brazil().debt() < calm.brazil().debt(), "the nation borrows less");
    assert!(taxed.brazil().income < calm.brazil().income, "and who owns companies receives less");
}

/// The parts of the inflation are the inflation, and what the areas spend is what everybody spends.
#[test]
fn a_number_is_the_sum_of_its_parts() {
    let mut twin = Twin::new();
    twin.live(40, |_| {});
    for nation in twin.economy.nations.iter().filter(|nation| nation.active) {
        assert_eq!(nation.inflation_by_part().iter().sum::<i64>(), nation.inflation());
        assert_eq!(nation.basket.iter().sum::<i64>(), ONE);
        assert_eq!(nation.basket.len(), Basket::COUNT);
        let by_payer: i64 = nation.public_spending().iter().sum::<i64>() * 12;
        let by_area: i64 = nation.spent_by_area().iter().sum::<i64>() - nation.areas[Area::Assistance.index()];
        assert!((by_payer - by_area).abs() < 200, "{by_payer} {by_area}");
        assert_eq!(nation.jobs().iter().sum::<i64>(), nation.employed);
    }
}

/// The first day is a photograph, and the second one is not a crash: people receive and spend as on the day before.
#[test]
fn the_world_does_not_begin_with_a_jump() {
    let mut twin = Twin::new();
    let begins: Vec<_> = twin.economy.nations.iter().map(|n| (n.income, n.demand)).collect();
    twin.live(3, |_| {});
    for (id, (nation, (income, demand))) in GEOGRAPHY.country_ids().zip(twin.economy.nations.iter().zip(begins)) {
        let near = |now: i64, then: i64, room: i64| (ratio(now, then) - ONE).abs() < room;
        let name = &GEOGRAPHY.country(id).name;
        assert!(near(nation.income, income, 40_000), "{name} received {income} and now {}", nation.income);
        assert!(near(nation.demand.consumption, demand.consumption, 30_000), "{name}: {demand:?} {:?}", nation.demand);
        // Where prices run, money loses value between the day it arrives and the day it is spent.
        assert!(near(nation.demand.public, demand.public, 60_000), "{name}: {demand:?} {:?}", nation.demand);
    }
}
