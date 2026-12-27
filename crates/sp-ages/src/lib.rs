//! What a country remembers for generations and what stops being impossible. A massacre or a victory becomes a date, a song and a vote; and what nobody
//! would say aloud in one decade is obvious two decades later. Nothing of it is decided by who governs.

use sp_core::random::stream;
use sp_core::{CountryId, Date, Event, EventId, EventKind, Place, codec, toward};
use sp_government::{Governments, Scene};

/// What people accept or not, from what nobody says aloud (-100) to what nobody discusses (100).
pub const CUSTOMS: [&str; 6] = ["families", "drugs", "week", "machines", "meat", "borders"];
/// Dates that a country keeps. The weakest is forgotten first.
pub const MOST: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    pub kind: EventKind,
    pub day: Date,
    pub event: EventId,
    /// How much it still hurts, below zero, or makes proud, out of a hundred.
    pub weight: i16,
}

codec!(Memory { kind, day, event, weight });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Age {
    pub customs: Vec<i16>,
    pub dates: Vec<Memory>,
}

codec!(Age { customs, dates });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ages {
    pub nations: Vec<Age>,
}

codec!(Ages { nations });

/// What stays of an event for who was alive, and for their children.
fn weight(kind: EventKind) -> Option<i16> {
    Some(match kind {
        EventKind::ConflictBegan => -70,
        EventKind::ConflictEnded => 62,
        EventKind::FireFell => -100,
        EventKind::CupWon => 48,
        EventKind::EpidemicBegan => -44,
        EventKind::GovernmentFell => -30,
        EventKind::DebtDefaulted => -52,
        EventKind::CurrencyReformed => 26,
        EventKind::ProtestsBegan => -14,
        EventKind::FoodCrisis | EventKind::ShortageBegan => -34,
        _ => return None,
    })
}

impl Ages {
    fn begin(&mut self, scene: &Scene<'_>) {
        self.nations = scene
            .geography
            .country_ids()
            .map(|country| {
                let mut random = scene.random(stream::AGES, country.0);
                let schooled = learned(scene, country);
                let customs = [-22, -58, -40, -34, -76, -30]
                    .into_iter()
                    .map(|at: i64| {
                        (at + (schooled - 620) / 11 + i64::from(random.below(25)) - 12).clamp(-100, 100) as i16
                    })
                    .collect();
                Age { customs, dates: Vec::new() }
            })
            .collect();
    }

    /// What happened today that somebody will tell their grandchildren.
    pub fn day(&mut self, scene: &Scene<'_>, news: &[(EventId, Event)]) {
        if self.nations.len() != scene.geography.countries.len() {
            self.begin(scene);
        }
        for (id, event) in news {
            let (Some(weight), Place::Country(country)) = (weight(event.kind), event.place) else { continue };
            let dates = &mut self.nations[country.index()].dates;
            // The same wound twice in a few years is one wound, and it is deeper.
            if let Some(same) =
                dates.iter_mut().find(|one| one.kind == event.kind && scene.day.days() - one.day.days() < 1_500)
            {
                same.weight = (same.weight + weight / 4).clamp(-100, 100);
                continue;
            }
            if dates.len() >= MOST
                && let Some(least) = (0..dates.len()).min_by_key(|&at| (dates[at].weight.abs(), dates[at].day))
            {
                dates.remove(least);
            }
            dates.push(Memory { kind: event.kind, day: scene.day, event: *id, weight });
        }
    }

    /// A year passes: who remembers gets old, and who is young finds other things normal.
    pub fn year(&mut self, scene: &Scene<'_>) {
        for country in scene.geography.country_ids() {
            let Some(age) = self.nations.get_mut(country.index()) else { return };
            let mut random = scene.random(stream::AGES, country.0 | 1 << 24);
            for one in &mut age.dates {
                one.weight = toward(i64::from(one.weight), 0, 44) as i16;
            }
            age.dates.retain(|one| one.weight.abs() > 3);
            // Fear closes a country, and school opens it. Neither does it in a year.
            let fear: i64 = age.dates.iter().map(|one| i64::from(one.weight.min(0))).sum::<i64>() / 60;
            let schooled = learned(scene, country);
            for (at, custom) in age.customs.iter_mut().enumerate() {
                let pull = (schooled - 380) / 160 + if at == 5 { fear } else { fear / 2 };
                *custom = (i64::from(*custom) + pull + i64::from(random.below(5)) - 2).clamp(-100, 100) as i16;
            }
        }
    }

    /// On its date, an old wound or an old joy is felt again.
    pub fn anniversary(&self, governments: &mut Governments, scene: &Scene<'_>) {
        let (_, month, _) = scene.day.parts();
        for (country, age) in self.nations.iter().enumerate() {
            let felt: i64 = age
                .dates
                .iter()
                .filter(|one| one.day.parts().1 == month && one.day != scene.day)
                .map(|one| i64::from(one.weight))
                .sum();
            if felt.abs() < 12 {
                continue;
            }
            for said in &mut governments.nations[country].said {
                *said = (*said + felt / 12).clamp(-1_000, 1_000);
            }
        }
    }

    pub fn fits(&self, countries: usize, today: Date, next: EventId) -> bool {
        (self.nations.is_empty() || self.nations.len() == countries)
            && self.nations.iter().all(|age| {
                age.customs.len() == CUSTOMS.len()
                    && age.customs.iter().all(|by| (-100..=100).contains(by))
                    && age.dates.len() <= MOST
                    && age.dates.iter().all(|one| one.day <= today && one.event < next && one.weight.abs() <= 100)
            })
    }
}

/// How much school the towns of a country have, in thousandths.
fn learned(scene: &Scene<'_>, country: CountryId) -> i64 {
    let towns = scene.geography.municipalities_of(country);
    let many = towns.len().max(1) as i64;
    towns.map(|town| i64::from(scene.society.towns[town].development)).sum::<i64>() / many
}
