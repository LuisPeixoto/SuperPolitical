//! Relations, treaties, organizations, forces, conflicts, energy and resources: what countries do to each other, with or without a player.
//!
//! It runs after governments and elections. Each month has its order: first what everybody looks like, then trust and tension, disputes, conflicts,
//! organizations, forces and energy. What one step did is what the next one sees, and everything that happened says why.

pub mod blocs;
pub mod brief;
pub mod conflicts;
pub mod diplomacy;
pub mod energy;
pub mod forces;
pub mod rules;
pub mod state;
pub mod step;
pub mod ties;

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, Event, EventId, EventKind, News, ONE, Place, Topic, part, scale};
use sp_economy::{Economy, Links, Product};
use sp_geo::Standing;
use sp_government::{Governments, Scene};

use brief::{Brief, briefs};
pub use conflicts::Duty;
use energy::{HYDRO, dig, fuel_that_comes};
use rules::{RESOURCES, SOURCES, world_rules};
pub use state::Affairs;
use state::{Energy, Forces, Posture, regime};
pub use step::Move;
use ties::{Ties, flag, pair, side};

impl Affairs {
    /// The world of the first day: who sits with whom, who trades with whom, and nobody in a fight that the game did not see begin.
    pub fn new(scene: &Scene<'_>, links: &Links) -> Self {
        let rules = world_rules();
        let geography = scene.geography;
        let view = scene.view();
        let mut ties = Ties::new(geography);
        ties.count_trade(scene.economy, links);
        let postures = geography
            .country_ids()
            .map(|id| {
                let country = geography.country(id);
                let votes = country.offices.head.vote.is_some() || country.offices.legislature.vote.is_some();
                let nation = &scene.economy.nations[id.index()];
                let reserves = rules.reserves_of(&country.code);
                let energy = if nation.active {
                    Energy::first_day(&view, rules, id)
                } else {
                    Energy::new([0; SOURCES], false, 1, 1)
                };
                Posture {
                    regime: if votes { regime::VOTES } else { regime::NO_VOTE },
                    since: scene.day,
                    until: None,
                    goals: [0, 1],
                    strain: 200 + diplomacy::history(scene.seed, id.index(), 9) / 8,
                    forces: Forces::new(&view, rules, id),
                    energy,
                    left: reserves.map(|line| line[0]),
                    taken: reserves.map(|line| line[1]),
                    doors: [50; 4],
                    refugees: 0,
                    war: 0,
                    ruined: 0,
                }
            })
            .collect();
        let mut affairs = Self {
            ties,
            postures,
            treaties: Vec::new(),
            loans: Vec::new(),
            blocs: Self::found_blocs(&view, rules),
            motions: Vec::new(),
            disputes: Vec::new(),
            conflicts: Vec::new(),
            missions: Vec::new(),
            controls: Vec::new(),
            changes: Vec::new(),
            desk: None,
            next: 0,
        };
        let now = briefs(&view, &affairs, |_| false);
        affairs.renew_quotas(&now);
        // Trust starts where it would settle: what they share, what they trade and what they believe.
        affairs.open_embassies(scene, &now);
        for _ in 0..40 {
            affairs.settle_ties(scene, &now);
        }
        affairs.set_goals(scene, &now);
        affairs
    }

    /// Who has an embassy where: almost everybody with the largest, and fewer between the smallest and the farthest.
    fn open_embassies(&mut self, scene: &Scene<'_>, briefs: &[Brief]) {
        for high in 1..briefs.len() {
            for low in 0..high {
                let (one, other) = (&briefs[low], &briefs[high]);
                let whole = |at: usize| scene.geography.country(CountryId(at as u32)).standing != Standing::Dependent;
                if !one.lived || !other.lived || !whole(low) || !whole(high) {
                    continue;
                }
                let at = high * (high - 1) / 2 + low;
                let weight =
                    one.power + other.power + i64::from(self.ties.near[at]) * 160 + i64::from(self.ties.trade[at]) * 2;
                if weight > 30 + diplomacy::history(scene.seed, at, 5) / 3 {
                    self.ties.flags[at] |= flag::EMBASSY;
                }
            }
        }
    }

    fn set_goals(&mut self, scene: &Scene<'_>, briefs: &[Brief]) {
        for id in scene.geography.country_ids() {
            let brief = &briefs[id.index()];
            if brief.lived {
                let poor = brief.product / brief.people.max(1) < 1_000_000;
                let safe = self.tension_of(id) < 400;
                self.postures[id.index()].goals = diplomacy::goals_of(brief, world_rules(), poor, safe);
            }
        }
    }

    /// The country of the player, when they govern one.
    pub fn mine(governments: &Governments) -> Option<CountryId> {
        let me = governments.me.as_ref()?;
        match me.place {
            Place::Country(id) if governments.is_mine(id) => Some(id),
            _ => None,
        }
    }

    /// What every country looks like today.
    pub fn briefs(&self, view: &sp_government::View<'_>, governments: &Governments) -> Vec<Brief> {
        briefs(view, self, |country| governments.is_held(country))
    }

    /// The day of a player who was not in their place while the world lived it: ambassadors, visits and answers.
    pub fn seat_day(&mut self, scene: &mut Scene<'_>, governments: &mut Governments) {
        if self.desk.is_some() || Self::mine(governments).is_some() {
            let now = self.briefs(&scene.view(), governments);
            self.keep_desk(scene, governments, &now);
        }
    }

    /// Any day: votes that end, visits, answers that did not come, and the month when it is its day.
    pub fn day(
        &mut self,
        scene: &mut Scene<'_>,
        governments: &mut Governments,
        links: &Links,
        news: &[(EventId, Event)],
    ) -> Vec<Duty> {
        self.hear(scene, news);
        let mut duties = Vec::new();
        let (_, month, day) = scene.day.parts();
        let voting = self.motions.iter().any(|motion| motion.passed.is_none() && motion.due <= scene.day);
        let desk = self.desk.is_some() || Self::mine(governments).is_some();
        if !(5..=8).contains(&day) && !voting && !desk {
            return duties;
        }
        let now = self.briefs(&scene.view(), governments);
        self.keep_desk(scene, governments, &now);
        self.vote_motions(scene, &now);
        match day {
            5 => {
                self.ties.count_trade(scene.economy, links);
                let hot = self.settle_ties(scene, &now);
                self.open_disputes(scene, &hot);
                self.strain(scene, governments, &now);
                self.move_treaties(scene, &now);
                self.calm_down(scene, &now);
                self.move_loans(scene, &now);
            }
            6 => {
                duties.extend(self.move_disputes(scene, governments, &now));
                duties.extend(self.move_conflicts(scene, governments, &now));
                self.move_missions(scene);
                self.move_refugees(scene);
                self.move_regimes(scene, governments);
                self.move_recognition(scene, &now);
            }
            7 => {
                if month == 1 {
                    self.renew_quotas(&now);
                }
                self.plan_motions(scene, &now);
                self.move_members(scene, &now);
                self.open_markets(scene, &now);
                if month % 6 == 1 {
                    self.set_goals(scene, &now);
                }
            }
            8 => self.supply(scene, governments, &now, month == 1),
            _ => {}
        }
        duties
    }

    /// What nature and the economy wrote today that changes something here.
    fn hear(&mut self, scene: &Scene<'_>, news: &[(EventId, Event)]) {
        for (id, event) in news {
            let (EventKind::MineralsFound, Place::Country(country)) = (event.kind, event.place) else { continue };
            let product =
                event.effects.iter().find(|effect| effect.what == EffectKind::Sector).map_or(0, |effect| effect.amount);
            let mut random = scene.random(stream::ENERGY, id.0 as u32 | 1 << 28);
            let which =
                if product == Product::Fuel as i64 { random.below(3) as usize } else { 3 + random.below(6) as usize };
            let posture = &mut self.postures[country.index()];
            // A discovery is a part of the largest reserves of the world, or more of what was already there.
            let usual = [9_000, 900, 2_500, 90_000, 1_500, 900, 9_000, 700, 900][which];
            posture.left[which] += (posture.left[which] / 4).max(usual / 2 + i64::from(random.below(usual as u32)));
            posture.taken[which] = posture.taken[which].max(posture.left[which] / 90);
        }
    }

    /// Forces and energy of every country, once a month.
    fn supply(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, briefs: &[Brief], year: bool) {
        let rules = world_rules();
        for at in 0..briefs.len() {
            if !briefs[at].lived {
                continue;
            }
            let id = CountryId(at as u32);
            let brief = &briefs[at];
            let fights =
                self.conflicts_of(id).any(|one| one.sides.contains(&Some(id)) && conflicts::has_fronts(one.kind));
            let mut random = scene.random(stream::FORCES, id.0 | 1 << 24);
            let view = scene.view();
            let forces = &mut self.postures[at].forces;
            forces.month(&view, rules, id, fights);
            if !brief.mine
                && brief.power > 160
                && random.chance(1, 40)
                && let Some(kind) = forces.next_program(rules, random.next_u32() >> 8)
            {
                forces.programs.push(state::Program { kind: kind.number, since: view.day, done: 0, late: 0 });
            }
            // Who loses calls the reserve.
            let losing = self.conflicts.iter().any(|one| {
                one.is_open()
                    && matches!(one.kind, conflicts::kind::WAR | conflicts::kind::CIVIL_WAR)
                    && one.side_of(id).is_some_and(|side| one.strength[side] < 780)
            });
            if !brief.mine && losing && self.postures[at].forces.called == 0 {
                self.mobilize(scene, id, self.postures[at].forces.reserve / 3);
            }
            self.power(scene, governments, briefs, id);
            if year {
                let grows =
                    scale(scene.economy.nations[at].months[0], ONE, scene.economy.nations[at].months[12].max(1));
                let posture = &mut self.postures[at];
                let mut left = posture.left;
                let mut taken = posture.taken;
                let ended = dig(&mut left, &mut taken, grows);
                (posture.left, posture.taken) = (left, taken);
                self.run_out(scene, id, &ended);
            }
        }
    }

    /// Something that was sold is not there any more.
    fn run_out(&self, scene: &mut Scene<'_>, id: CountryId, ended: &[usize]) {
        for &which in ended {
            let product = if which < 3 { Product::Fuel } else { Product::Ore };
            let strength = &mut scene.economy.trade.strength[id.index()][product.index()];
            *strength -= *strength * [55, 35, 35, 10, 40, 25, 40, 20, 15][which] / 100;
            *strength = (*strength).max(1);
        }
    }

    /// A month of the power of a country: what comes, what is missing and what is built.
    fn power(&mut self, scene: &mut Scene<'_>, governments: &mut Governments, briefs: &[Brief], id: CountryId) {
        let rules = world_rules();
        let at = id.index();
        // Who sold fuel to it and stopped, or cannot any more.
        let mut cut = 0;
        for (other, brief) in briefs.iter().enumerate() {
            let other = CountryId(other as u32);
            if other != id
                && brief.fuel > 40
                && self.ties.is(id, other, flag::WAR | flag::EMBARGO[0] | flag::EMBARGO[1])
            {
                cut += i64::from(self.ties.trade[pair(id, other)]).min(120) * 3 + 25;
            }
        }
        let promised = self.treaties_of(id).any(|treaty| treaty.clause("fuel") || treaty.clause("grid"));
        let destroyed = self
            .conflicts
            .iter()
            .filter(|one| one.phase == state::phase::ACTIVE && one.place == id && one.kind == conflicts::kind::WAR)
            .count() as i64
            * (1000 - self.postures[at].forces.guard)
            * 6;
        let fuel = fuel_that_comes(scene.economy, id, cut.min(500), promised);
        let view = scene.view();
        let energy = &mut self.postures[at].energy;
        let (short, opened) = energy.month(&view, rules, id, fuel, destroyed);
        let (missing, months, dry) = (-energy.margin, energy.short, energy.water < 420 && energy.mix()[HYDRO] > 250);
        for plant in opened {
            let mut news = News::of(EventKind::PlantOpened, id)
                .because(Because::Of(Topic::Energy))
                .about(Topic::Energy)
                .with(EffectKind::Source, i64::from(plant.source))
                .with(EffectKind::Share, plant.power);
            news.place = Place::Region(sp_core::RegionId(plant.region));
            scene.write(news);
        }
        if months > 0 {
            // Factories stop for some hours a day, and people notice.
            let nation = &mut scene.economy.nations[at];
            nation.confidence = (nation.confidence - (missing * 160).clamp(4_000, 36_000)).max(620_000);
            nation.pace = (nation.pace + (missing * 60).min(12_000)).min(400_000);
            let said = &mut governments.nations[at].said;
            *said = said.map(|said| (said - 3).max(-150));
        }
        if short {
            let mut news = News::of(EventKind::EnergyShort, id)
                .because(Because::Of(if dry { Topic::Nature } else { Topic::Energy }))
                .because(if cut > 0 { Because::Of(Topic::Diplomacy) } else { Because::World(Topic::Trade) })
                .about(Topic::Energy)
                .about(Topic::Production)
                .with(EffectKind::Share, missing * 1000);
            news = news.with(EffectKind::Source, if dry { HYDRO as i64 } else { energy::GAS as i64 });
            scene.write(news);
        }
        if briefs[at].mine {
            return;
        }
        // Governments build before it is missing, when they look ahead.
        let energy = &self.postures[at].energy;
        let coming: i64 = energy.plants.iter().map(|plant| plant.power).sum();
        let later = energy.margin + coming * 1000 / energy.need.max(1);
        let nation = &scene.economy.nations[at];
        let grows = scale(nation.months[0], 1000, nation.months[12].max(1)) - 1000;
        let ahead = 95 + briefs[at].nature[3] + (grows * 5 / 2).clamp(0, 220);
        let mut random = scene.random(stream::ENERGY, id.0 | 1 << 24);
        if later < ahead && energy.plants.len() < 6 && random.chance(1, 3) {
            let water = energy.power[HYDRO] > 0;
            let source = energy.wish(rules, briefs[at].beliefs[2], water, random.next_u32());
            let power = (energy.need * (ahead - later).clamp(50, 200) / 1000).max(1);
            self.build_plant(scene, id, source, power, random.next_u32() >> 4);
        }
    }

    /// Begins a plant. Companies pay for most of it, and the nation for a fifth.
    pub fn build_plant(&mut self, scene: &mut Scene<'_>, id: CountryId, source: usize, power: i64, turn: u32) -> u32 {
        let region = energy::place_for(scene.geography, id, source, turn);
        let price = Energy::price_of(world_rules(), source, power);
        let nation = &mut scene.economy.nations[id.index()];
        let here = part(price, nation.worth);
        nation.book.pay(
            sp_economy::Flow::Purchases,
            sp_economy::Holder::Nation,
            sp_economy::Holder::Companies,
            here / 5,
        );
        let number = self.number();
        self.postures[id.index()].energy.plants.push(state::Plant {
            number,
            source: source as u8,
            region: region.0,
            power,
            left: world_rules().sources[source].months as u16,
            since: scene.day,
        });
        number
    }

    pub fn mobilize(&mut self, scene: &mut Scene<'_>, id: CountryId, people: i64) -> EventId {
        let called = self.postures[id.index()].forces.call_reserve(people, scene.day);
        for conflict in self.conflicts.iter_mut().filter(|one| one.is_open()) {
            if let Some(at) = (0..2).find(|&at| conflict.sides[at] == Some(id)) {
                conflict.people[at] += called / 2;
            }
        }
        scene.write(
            News::of(EventKind::ForcesMobilized, id)
                .because(Because::Of(Topic::War))
                .about(Topic::War)
                .with(EffectKind::People, called),
        )
    }

    /// Loans between countries: what is paid each month and who stops paying.
    fn move_loans(&mut self, scene: &mut Scene<'_>, briefs: &[Brief]) {
        for at in 0..self.loans.len() {
            let loan = self.loans[at];
            if loan.left <= 0 {
                continue;
            }
            // Ten years, with a little interest.
            let due = (loan.amount / 110).max(1).min(loan.left);
            let to = &scene.economy.nations[loan.to.index()];
            if to.notch > 15 || (briefs[loan.to.index()].recession && to.notch > 12) {
                self.loans[at].late = loan.late.saturating_add(1);
                self.ties.change(loan.from, loan.to, -4);
                continue;
            }
            move_money(scene.economy, loan.to, loan.from, due);
            self.loans[at].left -= due;
            self.loans[at].late = loan.late.saturating_sub(1);
        }
        self.loans.retain(|loan| loan.left > 0);
        // Who has more than it needs helps who is close and in trouble.
        let rules = world_rules();
        for id in scene.geography.country_ids() {
            let brief = &briefs[id.index()];
            if !brief.lived || brief.mine || brief.product < 30_000_000_000_000 || brief.recession {
                continue;
            }
            let mut random = scene.random(stream::DIPLOMACY, id.0 | 1 << 25);
            if !random.chance(1 + (brief.nature[2] as u32) / 25, 160) {
                continue;
            }
            let poorest = scene
                .geography
                .country_ids()
                .filter(|&to| {
                    to != id
                        && briefs[to.index()].lived
                        && briefs[to.index()].product / briefs[to.index()].people.max(1) < 600_000
                })
                .filter(|&to| !self.ties.is(id, to, flag::HARSH))
                .max_by_key(|&to| {
                    let hurt =
                        self.conflicts.iter().any(|one| one.is_open() && one.place == to) || briefs[to.index()].drought;
                    (
                        self.ties.trust(id, to) + i64::from(hurt) * 260 + i64::from(random.below(120)),
                        std::cmp::Reverse(to.0),
                    )
                });
            let influence = rules.goals[usize::from(self.postures[id.index()].goals[0])].id == "influence";
            if let Some(to) = poorest {
                self.help(scene, id, to, part(brief.product, if influence { 260 } else { 140 }), None);
            }
        }
    }

    /// Money that one country gives to the people of another one.
    pub fn help(
        &mut self,
        scene: &mut Scene<'_>,
        by: CountryId,
        to: CountryId,
        dollars: i64,
        cause: Option<EventId>,
    ) -> EventId {
        let most = part(
            scale(scene.economy.nations[to.index()].year(), ONE, scene.economy.nations[to.index()].worth.max(1)),
            15_000,
        );
        let dollars = dollars.min(most).max(1);
        move_money(scene.economy, by, to, dollars);
        let event = scene.write(
            News::of(EventKind::AidSent, by)
                .because(cause.map_or(Because::Abroad(to, Topic::War), Because::Event))
                .because(Because::Abroad(to, Topic::Nature))
                .about(Topic::Diplomacy)
                .with(EffectKind::Country, i64::from(to.0))
                .with(EffectKind::Cents, dollars),
        );
        self.ties.change(by, to, 45);
        self.ties.note(by, to, event);
        event
    }

    /// Whether who asks did something hard to the other: sanctions or an embargo.
    pub fn is_hard_on(&self, by: CountryId, on: CountryId) -> (bool, bool) {
        let at = side(by, on);
        (self.ties.is(by, on, flag::SANCTION[at]), self.ties.is(by, on, flag::EMBARGO[at]))
    }

    /// How much of each resource of the world a country has, in millionths.
    pub fn share_of_world(&self, id: CountryId) -> [i64; RESOURCES] {
        std::array::from_fn(|which| {
            let all: i64 = self.postures.iter().map(|posture| posture.left[which]).sum();
            conflicts::share_of(self.postures[id.index()].left[which], all)
        })
    }
}

/// Money of one government goes to another one, in cents of dollar.
pub fn move_money(economy: &mut Economy, from: CountryId, to: CountryId, dollars: i64) {
    use sp_economy::{Flow, Holder};
    let nation = &mut economy.nations[from.index()];
    nation.book.from_abroad(Flow::Support, Holder::Nation, -dollars, -part(dollars, nation.worth));
    let nation = &mut economy.nations[to.index()];
    nation.book.from_abroad(Flow::Support, Holder::Nation, dollars, part(dollars, nation.worth));
}
