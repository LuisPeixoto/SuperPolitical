//! Armies, navies and air forces: who serves, how ready they are, what is being built and what it costs (DEF-01, DEF-10).

use sp_core::random::stream;
use sp_core::{CountryId, Date, MunicipalityId, ONE, RegionId, ratio, scale, toward};
use sp_economy::Area;
use sp_geo::Geography;
use sp_government::View;

use crate::rules::{Program as Kind, WorldRules};
use crate::state::{BRANCHES, Forces, PROGRAMS_AT_ONCE, Program};

/// Money for defence in a year, in cents of dollar.
pub fn budget(scene: &View<'_>, country: CountryId) -> i64 {
    let nation = &scene.economy.nations[country.index()];
    if nation.active { scale(nation.areas[Area::Defence.index()], ONE, nation.worth.max(1)) } else { 0 }
}

/// What a year of somebody who serves costs: wages, food and what they use. In cents of dollar.
fn cost_of_one(scene: &View<'_>, country: CountryId) -> i64 {
    let nation = &scene.economy.nations[country.index()];
    let each = scale(nation.year(), ONE, nation.worth.max(1)) / nation.people.max(1);
    2_000_000 + each * 6
}

/// The largest cities, and the ones with a naval base that the files name.
fn bases(geography: &Geography, rules: &WorldRules, country: CountryId, navy: bool) -> Vec<(u32, u8)> {
    let code = &geography.country(country).code;
    let mut bases: Vec<(u32, u8)> = Vec::new();
    // One of the army or of the air force in each of the largest regions.
    let mut regions: Vec<(i64, usize)> = geography
        .regions_of(country)
        .filter_map(|region| {
            let towns = geography.municipalities_of_region(RegionId::from_index(region));
            let people = geography.total(towns.clone(), sp_geo::Field::Population);
            let town = towns.max_by_key(|&town| {
                (geography.total(town..town + 1, sp_geo::Field::Population), std::cmp::Reverse(town))
            })?;
            (people > 0).then_some((people, town))
        })
        .collect();
    regions.sort_by_key(|&(people, town)| (std::cmp::Reverse(people), town));
    for (at, (_, town)) in regions.iter().take(7).enumerate() {
        bases.push((*town as u32, if at % 3 == 2 { 2 } else { 0 }));
    }
    if navy {
        let named = rules.forces_of(code).map(|forces| forces.ports.as_slice()).unwrap_or_default();
        for name in named {
            let towns = geography.municipalities_of(country);
            let best = towns
                .filter(|&town| geography.municipalities.names[town] == *name)
                .max_by_key(|&town| geography.total(town..town + 1, sp_geo::Field::Population));
            if let Some(town) = best {
                bases.push((town as u32, 1));
            }
        }
    }
    bases
}

impl Forces {
    /// The forces of the first day: the ones that are known, or what the budget of the country can pay.
    pub fn new(scene: &View<'_>, rules: &WorldRules, country: CountryId) -> Self {
        let code = &scene.geography.country(country).code;
        let nation = &scene.economy.nations[country.index()];
        let mut random = scene.random(stream::FORCES, country.0);
        let sea = rules.has_sea(code);
        let paid = budget(scene, country) / cost_of_one(scene, country).max(1);
        let known = rules.forces_of(code);
        let active = known.map_or_else(
            || {
                let all = paid.min(nation.people / 80).max(0);
                let navy = if sea { all / 7 } else { 0 };
                [all - navy - all / 6, navy, all / 6]
            },
            |known| known.active.map(|thousands| thousands * 1000),
        );
        // A country with more money for each person has newer equipment and trains more.
        let all: i64 = active.iter().sum();
        let rich = if all == 0 { 0 } else { (paid * 1000 / all.max(1)).clamp(150, 1600) };
        let around =
            |base: i64, random: &mut sp_core::Random| (base + i64::from(random.below(161)) - 80).clamp(120, 930);
        let modern = std::array::from_fn(|_| around(220 + rich * 40 / 100, &mut random));
        let ready = std::array::from_fn(|_| around(380 + rich * 25 / 100, &mut random));
        let mut forces = Self {
            active,
            reserve: known.map_or(all / 2, |known| known.reserve * 1000),
            ready,
            modern,
            service: known.map_or(0, |known| known.service),
            equipment: (90 + rich / 8 + i64::from(random.below(40))).clamp(60, 320),
            programs: Vec::new(),
            bases: if all > 0 { bases(scene.geography, rules, country, sea) } else { Vec::new() },
            called: 0,
            since_called: None,
            guard: around(300 + rich / 4, &mut random),
            usual: ratio(nation.areas[Area::Defence.index()], nation.year().max(1)),
        };
        // Some programmes were already going on.
        if budget(scene, country) > 200_000_000_000 {
            for at in 0..3 {
                let kind = &rules.programs[(country.index() + at * 2) % rules.programs.len()];
                if kind.force == 1 && !sea {
                    continue;
                }
                let done = 100_000 + i64::from(random.below(700_000));
                let months = done * kind.months / ONE;
                forces.programs.push(Program {
                    kind: kind.number,
                    since: scene.day.plus_days(-(months as i32) * 30),
                    done,
                    late: random.below(5) as u8,
                });
            }
        }
        forces
    }

    pub fn all(&self) -> i64 {
        self.active.iter().sum()
    }

    /// Money for equipment that programmes do not use yet, in thousandths of it.
    pub fn free(&self, rules: &WorldRules) -> i64 {
        let used: i64 =
            self.programs.iter().filter_map(|one| kind_of(rules, one.kind)).map(|kind| kind.cost * 10).sum();
        1000 - used
    }

    /// Months of the usual pace that a programme still needs.
    pub fn months_left(&self, rules: &WorldRules, program: &Program) -> i64 {
        kind_of(rules, program.kind).map_or(0, |kind| (ONE - program.done) * kind.months / ONE)
    }

    /// Days to put a hundred thousand of the reserve at work.
    pub fn days_to_call(&self) -> i64 {
        let ready = self.ready[0].max(100);
        let deep = (self.reserve / 100_000).clamp(1, 20);
        (30_000 / ready + 40 / deep + 12 - i64::from(self.service) * 5).max(6)
    }

    /// People who begin to serve each year.
    pub fn recruits(&self) -> i64 {
        self.active[0] * [120, 330, 620][usize::from(self.service.min(2))] / 1000
    }

    /// A month of the forces. `fights` is whether they are at war. Returns the programmes that ended.
    pub fn month(&mut self, scene: &View<'_>, rules: &WorldRules, country: CountryId, fights: bool) -> Vec<u8> {
        let money = budget(scene, country);
        let affordable = money / cost_of_one(scene, country).max(1);
        let all = self.all().max(1);
        // How much there is for each one who serves, against what they cost.
        let each = (affordable * 1000 / all).clamp(100, 2_500);
        let mut random = scene.random(stream::FORCES, country.0 | 1 << 20);
        for branch in 0..BRANCHES {
            if self.active[branch] == 0 {
                continue;
            }
            let luck = i64::from(random.below(9)) - 4;
            let spent_on_life = 1000 - self.equipment;
            let ready = 330
                + each * spent_on_life / 3_400
                + if fights { 140 } else { 0 }
                + if self.called > 0 { 60 } else { 0 };
            self.ready[branch] = (toward(self.ready[branch], ready.clamp(150, 950), 20) + luck).clamp(80, 980);
            // What is bought today, against what gets old.
            let modern = 130 + each * self.equipment / 460;
            self.modern[branch] = (toward(self.modern[branch], modern.clamp(120, 950), 90) + luck / 3).clamp(80, 980);
        }
        self.guard = toward(self.guard, 250 + each * 3 / 10 + self.ready[0] / 5, 40).clamp(80, 950);
        let mut done = Vec::new();
        for program in &mut self.programs {
            let Some(kind) = kind_of(rules, program.kind) else { continue };
            // A programme costs more than what is there: it gets late.
            let pace = (each * self.equipment / 160).clamp(250, 1_150);
            let step = ONE / kind.months.max(1) * pace / 1000;
            program.done = (program.done + step).min(ONE);
            if pace < 800 && random.chance((900 - pace) as u32, 2_000) {
                program.late = program.late.saturating_add(1);
            }
            if program.done >= ONE {
                done.push(program.kind);
                self.modern[kind.force] = (self.modern[kind.force] + 70).min(960);
                self.ready[kind.force] = (self.ready[kind.force] + 25).min(960);
            }
        }
        self.programs.retain(|program| program.done < ONE);
        // Obligations make a reserve. Volunteers make a smaller one.
        let wanted = self.all() * [40, 100, 330][usize::from(self.service.min(2))] / 100;
        self.reserve = toward(self.reserve, wanted.max(self.reserve / 2), 180);
        if self.called > 0 && !fights && self.since_called.is_some_and(|since| scene.day.days() - since.days() > 240) {
            self.reserve += self.called;
            self.called = 0;
            self.since_called = None;
        }
        done
    }

    pub fn call_reserve(&mut self, people: i64, today: Date) -> i64 {
        let called = people.min(self.reserve).max(0);
        self.reserve -= called;
        self.called += called;
        self.since_called = Some(today);
        called
    }

    /// A programme that this country could begin.
    pub fn next_program<'r>(&self, rules: &'r WorldRules, turn: u32) -> Option<&'r Kind> {
        if self.programs.len() >= PROGRAMS_AT_ONCE {
            return None;
        }
        let free = self.free(rules) / 10;
        (0..rules.programs.len()).map(|at| &rules.programs[(at + turn as usize) % rules.programs.len()]).find(|kind| {
            kind.cost * 2 <= free
                && self.active[kind.force] > 0
                && !self.programs.iter().any(|one| one.kind == kind.number)
        })
    }

    /// People, equipment and readiness brought together, to compare who meets in a region.
    pub fn weight(&self) -> i64 {
        (0..BRANCHES)
            .map(|branch| {
                self.active[branch] * [100, 130, 200][branch] / 100 * (self.ready[branch] + 300) / 1000
                    * (self.modern[branch] + 300)
                    / 1000
            })
            .sum::<i64>()
            + self.called * (self.ready[0] + 300) / 2_600
    }
}

pub fn kind_of(rules: &WorldRules, number: u8) -> Option<&Kind> {
    rules.programs.iter().find(|kind| kind.number == number)
}

/// The region a base is in.
pub fn region_of(geography: &Geography, town: u32) -> RegionId {
    geography.municipalities.regions[MunicipalityId(town).index()]
}
