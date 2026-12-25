//! Lives only the economy, with people who grow in number at a steady pace, to see and calibrate it.
//!
//!     cargo run --release -p sp-economy --example lab -- [seed] [years] [codes]

use sp_core::{Date, ONE, Seed, ratio};
use sp_economy::{Area, Around, Economy, Links, Outside};
use sp_geo::{Field, package};

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let seed: Seed = words.first().map_or("lab", String::as_str).parse().unwrap();
    let years: i32 = words.get(1).map_or(30, |y| y.parse().unwrap());
    let codes = words.get(2).cloned().unwrap_or("BR,US,CN,IN,AR,DE,NG,JP".into());
    let bytes = std::fs::read("data/world.pack").unwrap();
    let (geography, ..) = package::read(&bytes).unwrap();
    let links = Links::new(&geography);
    let mut day: Date = "2026-01-01".parse().unwrap();
    let mut around: Vec<Around> = geography
        .country_ids()
        .map(|id| {
            let towns = geography.municipalities_of(id);
            let vital = &geography.country(id).vital;
            let people = geography.total(towns.clone(), Field::Population);
            Around {
                force: geography.total(towns, Field::LabourForce),
                people,
                old: people * i64::from(vital.ages[4]) / 100_000,
                networks: ONE,
                schooling: ONE,
                approval: 450_000,
                market: 50,
            }
        })
        .collect();
    let employed: Vec<i64> = geography
        .country_ids()
        .map(|id| {
            let towns = geography.municipalities_of(id);
            geography.total(towns.clone(), Field::LabourForce) - geography.total(towns, Field::Unemployed)
        })
        .collect();
    let mut economy = Economy::new(&geography, &links, day, &around, &employed);
    let quality = vec![500; geography.municipalities.names.len()];
    println!("faults on day one: {:?}", economy.verify(&geography).iter().take(5).collect::<Vec<_>>());
    let ids: Vec<_> = codes.split(',').map(|code| geography.country_by_code(code).unwrap()).collect();
    let mut kinds = std::collections::BTreeMap::new();
    let show = |economy: &Economy, day: Date| {
        println!("{day}");
        for &id in &ids {
            let n = &economy.nations[id.index()];
            let c = economy.currency_of(&geography, id);
            let y = n.year().max(1);
            let of = |a: i64| a as f64 / 10_000.0;
            println!(
                "  {} Y {:>8.0} g {:>5.1} heat {:>5.1} idle {:>4.1} inf {:>5.1} rate {:>5.1} debt {:>5.1} def {:>5.1} nt {:>2} wor {:>5.1} C {:>4.1} I {:>4.1} G {:>4.1} X {:>4.1} M {:>4.1} cf {:>5.1} cap {:>4.1} abr {:>6.1} wea {:>5.1}",
                geography.country(id).code,
                y as f64 / 1e11,
                of(n.growth()),
                of(n.heat()),
                of(n.idle()),
                of(n.inflation()),
                of(c.policy),
                of(n.debt_share()),
                of(ratio(n.deficit(), y)),
                n.notch,
                of(n.worth),
                of(ratio(n.demand.consumption, n.months[0])),
                of(ratio(n.demand.investment, n.months[0])),
                of(ratio(n.demand.public, n.months[0])),
                of(ratio(n.demand.exports, n.months[0])),
                of(ratio(n.demand.imports, n.months[0])),
                of(n.confidence),
                of(n.bank_capital()),
                of(ratio(n.book.foreign(), y)),
                of(ratio(n.wealth(), y)),
            );
        }
    };
    show(&economy, day);
    let mut sums = vec![[0.0_f64; 5]; geography.countries.len()];
    let begin = std::time::Instant::now();
    for month in 0..years * 12 {
        day = Date::new(2026 + (month + 1) / 12, ((month + 1) % 12 + 1) as u8, 1).unwrap();
        for (id, around) in geography.country_ids().zip(&mut around) {
            let vital = &geography.country(id).vital;
            // Births less deaths of a month.
            let fertile = f64::from(vital.ages[1] + vital.ages[2]) / 1e5;
            let dead: f64 = vital
                .deaths
                .iter()
                .zip(&vital.ages)
                .map(|(r, a)| r.0 as f64 / 4_294_967_296.0 * f64::from(*a) / 1e5)
                .sum();
            let g = (vital.births.0 as f64 / 4_294_967_296.0 * fertile - dead) * 30.4;
            around.people += (around.people as f64 * g) as i64;
            around.force += (around.force as f64 * g) as i64;
            around.old += (around.old as f64 * (g + 0.0010)) as i64;
        }
        let news = economy.month(&geography, &links, seed, day, &Outside { around: &around, quality: &quality });
        for id in geography.country_ids() {
            if economy.nations[id.index()].active {
                sums[id.index()][0] += economy.nations[id.index()].inflation() as f64;
                sums[id.index()][1] += economy.nations[id.index()].heat() as f64;
                sums[id.index()][2] += economy.nations[id.index()].worth as f64;
                let g = economy.nations[id.index()].growth() as f64;
                sums[id.index()][3] += g;
                sums[id.index()][4] += g * g;
            }
        }
        for item in &news {
            *kinds.entry(format!("{:?}", item.kind)).or_insert(0) += 1;
        }
        if month % 12 == 3 {
            for id in geography.country_ids() {
                economy.budget(&geography, id, &around[id.index()], &[0; Area::COUNT], true, seed, day);
            }
        }
        if month % 12 == 11 && (years <= 10 || month / 12 % 10 == 9 || month < 12) {
            show(&economy, day);
        }
    }
    println!("{:.1} ms a month", begin.elapsed().as_secs_f64() * 1000.0 / f64::from(years * 12));
    let faults = economy.verify(&geography);
    println!("{} faults {:?}", faults.len(), faults.iter().take(8).collect::<Vec<_>>());
    println!("{kinds:?}");
    let quant = |at: usize| {
        let mut all: Vec<f64> =
            sums.iter().map(|s| s[at] / f64::from(years * 12) / 1e4).filter(|v| *v != 0.0).collect();
        all.sort_by(f64::total_cmp);
        [5, 25, 50, 75, 95].map(|p| format!("{:.1}", all[(all.len() - 1) * p / 100]))
    };
    println!("means over time (5 25 50 75 95%): inflation {:?} heat {:?} worth {:?}", quant(0), quant(1), quant(2));
    let mut wobble: Vec<f64> = sums
        .iter()
        .map(|s| {
            let n = f64::from(years * 12);
            (s[4] / n - (s[3] / n).powi(2)).max(0.0).sqrt() / 1e4
        })
        .filter(|v| *v > 0.0)
        .collect();
    wobble.sort_by(f64::total_cmp);
    println!(
        "wobble of growth {:?}",
        [5, 25, 50, 75, 95].map(|p| format!("{:.1}", wobble[(wobble.len() - 1) * p / 100]))
    );
    let mut rows: Vec<(String, [f64; 7])> = geography
        .country_ids()
        .filter(|id| economy.nations[id.index()].active)
        .map(|id| {
            let n = &economy.nations[id.index()];
            let of = |a: i64| a as f64 / 10_000.0;
            let first = geography.total(geography.municipalities_of(id), Field::Gdp) as f64;
            let growth = ((n.year() as f64 / first).powf(1.0 / f64::from(years)) - 1.0) * 100.0;
            (
                geography.country(id).code.clone(),
                [
                    growth,
                    of(n.idle()),
                    of(n.inflation()),
                    of(n.debt_share()),
                    of(n.worth),
                    of(n.heat()),
                    of(ratio(n.book.foreign(), n.year())),
                ],
            )
        })
        .collect();

    for (at, name) in ["growth a year", "idle", "inflation", "debt", "worth", "heat", "abroad"].iter().enumerate() {
        rows.sort_by(|a, b| a.1[at].total_cmp(&b.1[at]));
        let q = |p: usize| rows[(rows.len() - 1) * p / 100].1[at];
        println!(
            "{name:<14} min {:>8.1} ({}) 5% {:>7.1} median {:>7.1} 95% {:>7.1} max {:>8.1} ({})",
            q(0),
            rows[0].0,
            q(5),
            q(50),
            q(95),
            q(100),
            rows[rows.len() - 1].0
        );
    }
}
