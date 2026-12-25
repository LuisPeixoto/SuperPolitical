//! The numbers of some countries as years pass, to see how the world behaves.

use std::collections::BTreeMap;

use sp_core::{CountryId, EventKind, ONE, Place, ratio};
use sp_engine::{Series, World};

pub fn show(world: &mut World, codes: &str, years: i32) -> Result<(), String> {
    let ids: Vec<CountryId> = codes
        .split(',')
        .map(|code| {
            world.geography().country_by_code(code.trim()).ok_or(format!("There is no country with the code {code}."))
        })
        .collect::<Result<_, _>>()?;
    let until = world.today().plus_years(years.clamp(1, 200));
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    let mut told: Vec<String> = Vec::new();
    lines(world, &ids);
    while world.today() < until {
        world.advance();
        for (id, event) in world.log().iter() {
            if event.kind as u16 > EventKind::LegislatureBegan as u16 {
                *kinds.entry(format!("{:?}", event.kind)).or_default() += 1;
                let here = matches!(event.place, Place::Country(country) if country == ids[0]);
                if here && event.kind != EventKind::RateDecided {
                    let effects: Vec<String> =
                        event.effects.iter().map(|e| format!("{:?} {}", e.what, e.amount)).collect();
                    let causes: Vec<u64> = event.causes.iter().map(|cause| cause.0).collect();
                    told.push(format!(
                        "  {} #{} {:?} <- {causes:?} {}",
                        event.day,
                        id.0,
                        event.kind,
                        effects.join(", ")
                    ));
                }
            }
        }
        world.forget_events();
        let since = until.year() - years - world.today().year();
        if world.today().parts().2 == 1 && since > -4 && world.today().parts().1 % 3 == 1 {
            middle(world);
        }
        if world.today().parts().1 == 1 && world.today().parts().2 == 1 {
            let year = until.year() - world.today().year();
            if years <= 12 || year % 5 == 0 {
                lines(world, &ids);
            }
        }
    }
    println!("\nWhat happened in the first country");
    let skip = told.len().saturating_sub(60);
    told.iter().skip(skip).for_each(|line| println!("{line}"));
    println!("\nIn the world: {kinds:?}");
    let faults = world.verify();
    if faults.is_empty() { Ok(()) } else { Err(faults.join("\n")) }
}

/// The country in the middle of the world, for each number. A world that starts well has no jump here.
fn middle(world: &World) {
    let nations: Vec<_> = world.state().economy.nations.iter().filter(|nation| nation.active).collect();
    let of = |value: &dyn Fn(&sp_economy::Nation) -> i64| {
        let mut all: Vec<i64> = nations.iter().map(|nation| value(nation)).collect();
        all.sort_unstable();
        hundredths(all[all.len() / 2])
    };
    let share = |part: i64, nation: &sp_economy::Nation| ratio(part, nation.capacity);
    println!(
        "  middle of the world {}: growth {} heat {} prices {} idle {} income {} families {} companies {} state {} confidence {} in recession {}",
        world.today(),
        of(&|n| n.growth()),
        of(&|n| n.heat()),
        of(&|n| n.inflation()),
        of(&|n| n.idle()),
        of(&|n| share(n.income, n)),
        of(&|n| share(n.demand.consumption, n)),
        of(&|n| share(n.demand.investment, n)),
        of(&|n| share(n.demand.public, n)),
        of(&|n| n.confidence),
        hundredths(ratio(nations.iter().filter(|nation| nation.going[0]).count() as i64, nations.len() as i64)),
    );
}

fn lines(world: &World, ids: &[CountryId]) {
    println!("{}", world.today());
    for &id in ids {
        let of = |series: Series| world.state().statistics.ago(series, id, 0);
        let (people, product) = (of(Series::People).max(1), of(Series::Product).max(1));
        let year: i64 = (0..12).map(|ago| world.state().statistics.ago(Series::Product, id, ago)).sum();
        let percent = |part: i64, whole: i64| hundredths(ratio(part, whole));
        println!(
            "  {} people {:.1}M product {:.0} bi each {} idle {} prices {} rate {} debt {} approve {} poor {} gini {} life {:.1} babies {:.1} school {} dev {} homicides {:.1} moved {:+} dollar {} confidence {}",
            world.geography().country(id).code,
            people as f64 / 1e6,
            year as f64 / 1e11,
            year / 100 / people,
            percent(of(Series::Force) - of(Series::Employed), of(Series::Force)),
            hundredths(of(Series::Inflation)),
            hundredths(of(Series::Policy)),
            percent(of(Series::Debt), product * 12),
            hundredths(of(Series::Approval)),
            hundredths(of(Series::Poverty)),
            hundredths(of(Series::Inequality)),
            of(Series::LifeExpectancy) as f64 / 1000.0,
            of(Series::InfantMortality) as f64 / 1000.0,
            hundredths(of(Series::Schooling)),
            of(Series::Development),
            of(Series::Violence) as f64 / 100.0,
            of(Series::Arrived) - of(Series::Left),
            hundredths(of(Series::Dollar)),
            hundredths(of(Series::Confidence)),
        );
    }
}

/// 123,456 millionths as 12.3.
fn hundredths(value: i64) -> String {
    format!("{:.1}", value as f64 * 100.0 / ONE as f64)
}
