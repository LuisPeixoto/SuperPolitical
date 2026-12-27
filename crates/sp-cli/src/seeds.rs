//! Many worlds, one after the other, to know that none of them breaks (NF-10) and that all of them look like the real one (NF-09).

use std::collections::BTreeMap;

use sp_core::{CountryId, EventId, EventKind, ONE, Place, ratio};
use sp_engine::{Series, World};

/// What the median country of a world, or the world as a whole, does over the years. The ranges are around what was seen between 1995 and 2025,
/// in the tables of the World Bank, wide enough for a lucky or an unlucky generation. In millionths.
const RANGES: [(&str, i64, i64); 7] = [
    ("growth of the world a year", 12_000, 48_000),
    ("prices a year", 12_000, 75_000),
    ("unemployment", 20_000, 120_000),
    ("public debt over the production", 250_000, 950_000),
    ("investment over the production", 140_000, 330_000),
    ("up and down of the growth", 8_000, 60_000),
    ("months in recession", 20_000, 260_000),
];

/// Months in recession, before any crisis of the world, of one that begins with a jump. A hundred worlds that begin well had between 9% and 24%.
const WRONG_START: i64 = 260_000;

pub fn live(mut world: World, years: i32) -> Result<String, String> {
    let until = world.today().plus_years(years);
    let ids: Vec<CountryId> =
        world.geography().country_ids().filter(|id| world.state().economy.nations[id.index()].active).collect();
    let mut faults: Vec<String> = Vec::new();
    let mut chain = Chain::default();
    let (mut sick, mut months) = (0, 0);
    // The same until the world first lacks food or fuel, and for two years at most. A lack like that takes half of the countries down whenever it
    // comes, and before it only a world that starts wrong falls.
    let mut early = (0, 0);
    let mut calm = true;
    while world.today() < until {
        world.advance();
        for (id, event) in world.log().iter() {
            chain.see(id, event);
        }
        world.forget_events();
        if world.today().parts().2 == 1 {
            months += ids.len();
            sick += ids.iter().filter(|id| world.state().economy.nations[id.index()].going[0]).count();
            calm &= world.state().economy.trade.scarce == [0, 0];
            if calm && months <= ids.len() * 24 {
                early = (sick, months);
            }
            for &id in &ids {
                impossible(&world, id, &mut faults);
            }
        }
        if faults.len() > 10 {
            break;
        }
    }
    faults.extend(world.verify());
    if world.today() < until {
        // It stopped before the end, so there are no thirty years to measure.
        return Err(faults.join("\n  "));
    }
    let of = |series: Series, id: CountryId| world.state().statistics.of(series, Some(id));
    let average = |values: &[i64]| values.iter().sum::<i64>() / values.len().max(1) as i64;
    let median = |of: &dyn Fn(CountryId) -> i64| {
        let mut all: Vec<i64> = ids.iter().map(|&id| of(id)).collect();
        all.sort_unstable();
        all[all.len() / 2]
    };
    let product = world.state().statistics.of(Series::Product, None);
    let first: i64 = product[1..13].iter().sum();
    let last: i64 = product[product.len() - 12..].iter().sum();
    // The yearly growth that takes the first year to the last one.
    let span = f64::from(years - 1).max(1.0);
    let growth = (((last as f64 / first as f64).powf(1.0 / span) - 1.0) * ONE as f64) as i64;
    let found = [
        growth,
        median(&|id| average(&of(Series::Inflation, id)[12..])),
        median(&|id| {
            let (force, employed) = (of(Series::Force, id), of(Series::Employed, id));
            average(&force.iter().zip(&employed).map(|(&f, &e)| ratio(f - e, f)).collect::<Vec<_>>())
        }),
        median(&|id| {
            ratio(*of(Series::Debt, id).last().unwrap_or(&0), of(Series::Product, id).iter().rev().take(12).sum())
        }),
        median(&|id| {
            let (product, invested) = (of(Series::Product, id), of(Series::Investment, id));
            ratio(invested.iter().sum(), product.iter().sum())
        }),
        median(&|id| {
            let product = of(Series::Product, id);
            let years: Vec<i64> = product[1..].as_chunks::<12>().0.iter().map(|year| year.iter().sum()).collect();
            let changes: Vec<i64> = years.windows(2).map(|pair| ratio(pair[1], pair[0]) - ONE).collect();
            let mean = average(&changes);
            average(&changes.iter().map(|&change| (change - mean).abs()).collect::<Vec<_>>())
        }),
        ratio(sick as i64, months as i64),
    ];
    for ((name, least, most), value) in RANGES.into_iter().zip(found) {
        if !(least..=most).contains(&value) {
            faults.push(format!(
                "{name}: {:.1}% is not between {:.1}% and {:.1}%",
                percent(value),
                percent(least),
                percent(most)
            ));
        }
    }
    // Less than a year is too little to say anything.
    let began = ratio(early.0 as i64, early.1.max(1) as i64);
    if early.1 >= ids.len() * 12 && began > WRONG_START {
        faults.push(format!(
            "it begins with {:.1}% of the months in recession, and no crisis to explain it",
            percent(began)
        ));
    }
    let line = RANGES
        .iter()
        .zip(found)
        .map(|((name, ..), value)| format!("{name} {:.1}%", percent(value)))
        .collect::<Vec<_>>()
        .join(", ");
    let line = format!("{line}, months in recession before the first crisis {:.1}%", percent(began));
    let line = format!("{line}. {} crises went from the economy to the parliament and back.", chain.whole);
    if faults.is_empty() { Ok(line) } else { Err(format!("{line}\n  {}", faults.join("\n  "))) }
}

fn percent(value: i64) -> f64 {
    value as f64 * 100.0 / ONE as f64
}

/// What no country can be, however bad its luck.
fn impossible(world: &World, id: CountryId, faults: &mut Vec<String>) {
    let nation = &world.state().economy.nations[id.index()];
    let ago = |series: Series| world.state().statistics.ago(series, id, 0);
    let checks = [
        ("accounts", nation.is_right()),
        ("production", nation.months[0] > 0 && (150_000..=1_500_000).contains(&nation.heat())),
        ("work", (0..=ago(Series::Force)).contains(&ago(Series::Employed))),
        ("prices", (-400_000..60 * ONE).contains(&nation.inflation())),
        ("debt", (0..=12 * ONE).contains(&nation.debt_share())),
        ("life", (30_000..=100_000).contains(&ago(Series::LifeExpectancy))),
        ("poverty", (0..=ONE).contains(&ago(Series::Poverty))),
        ("approval", (0..=ONE).contains(&ago(Series::Approval))),
    ];
    for (name, right) in checks {
        if !right {
            faults.push(format!(
                "{} on {}: impossible {name} ({:?} debt, {:?} year, {:?} revenue, notch {}, rate {})",
                world.geography().country(id).name,
                world.today(),
                nation.debt(),
                nation.year(),
                nation.revenue(),
                nation.notch,
                nation.debt_rate
            ));
        }
    }
}

/// Looks for the crisis of the original idea: a recession takes work away, people protest or vote against who governs, the parliament refuses the
/// budget, and the next recession comes from there.
#[derive(Default)]
struct Chain {
    /// How far each event is in the chain.
    steps: BTreeMap<u64, u8>,
    whole: usize,
}

impl Chain {
    fn see(&mut self, id: EventId, event: &sp_core::Event) {
        if !matches!(event.place, Place::Country(_)) {
            return;
        }
        let before = event.causes.iter().filter_map(|cause| self.steps.get(&cause.0)).copied().max().unwrap_or(0);
        let step = match event.kind {
            EventKind::RecessionBegan if before >= 4 => {
                self.whole += 1;
                1
            }
            EventKind::RecessionBegan => 1,
            EventKind::UnemploymentSurged if before >= 1 => 2,
            EventKind::ProtestsBegan | EventKind::GovernmentFell | EventKind::ElectionHeld | EventKind::StrikeBegan
                if before >= 2 =>
            {
                3
            }
            EventKind::TookOffice | EventKind::LegislatureBegan | EventKind::ProtestsEnded if before >= 3 => 3,
            EventKind::BudgetBlocked if before >= 3 => 4,
            _ => return,
        };
        self.steps.insert(id.0, step);
    }
}
