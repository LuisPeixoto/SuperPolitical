//! Climate, forests, what a country sends to the air, and disasters where they are likely (MUN-05, INF-07, INF-08, INF-09).

use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventId, EventKind, MunicipalityId, News, ONE, RegionId, Topic, codec, part,
    scale, toward,
};
use sp_geo::{Field, Geography};
use sp_institutions::Hands;

use crate::Progress;
use crate::rules::{DANGERS, RULES, danger, progress_rules, rule};

/// Degrees above the time before factories, in thousandths, on the first day, and what is added in a year with the emissions of that day.
pub const WARMING: i64 = 1_380;
const PER_YEAR: i64 = 26;
/// Disasters that are kept.
const KEPT: usize = 160;

/// Land, air and rules of a country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nature {
    /// Forest today and on the first day, in square kilometres.
    pub forest: i64,
    pub first_forest: i64,
    /// Cleared and planted in the last year, and cleared in the one before.
    pub cleared: i64,
    pub planted: i64,
    pub cleared_before: i64,
    /// Thousands of tonnes of carbon in a year, today, on the first day and a year ago.
    pub emissions: i64,
    pub first_emissions: i64,
    pub emissions_before: i64,
    /// Inspectors, fine, licence, planting and collection, from 0 to 100, and what who governs wants of each.
    pub rules: [i64; RULES],
    /// Rubbish that goes to the right place, what is used again, and clean rivers, from 0 to 100.
    pub waste: i64,
    pub recycled: i64,
    pub rivers: i64,
    /// Sells the carbon it does not send to the air.
    pub sells: bool,
    /// What it sold in the last year, in cents of dollar.
    pub sold: i64,
}

codec!(Nature {
    forest,
    first_forest,
    cleared,
    planted,
    cleared_before,
    emissions,
    first_emissions,
    emissions_before,
    rules,
    waste,
    recycled,
    rivers,
    sells,
    sold
});

/// Something that happened somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Disaster {
    pub number: u32,
    pub kind: u8,
    pub region: u32,
    pub day: Date,
    /// From 0 to 1000.
    pub strength: i64,
    pub dead: i64,
    pub homeless: i64,
    /// In cents of the money of the country.
    pub cost: i64,
    pub event: EventId,
}

codec!(Disaster { number, kind, region, day, strength, dead, homeless, cost, event });

/// Where a region is, by its largest place, in degrees.
pub fn point(geography: &Geography, region: usize) -> Option<(i64, i64)> {
    let places = &geography.localities;
    geography
        .municipalities_of_region(RegionId::from_index(region))
        .flat_map(|town| geography.localities_of(MunicipalityId::from_index(town)))
        .max_by_key(|&place| (places.populations[place], std::cmp::Reverse(place)))
        .map(|place| (i64::from(places.latitudes[place]) / 100_000, i64::from(places.longitudes[place]) / 100_000))
}

/// What never changes about each region: how dangerous it is with the climate of the first day, and how much of it is forest.
#[derive(Clone, Debug, Default)]
pub struct Lands {
    /// By region, from 0 to 100.
    pub dangers: Vec<[u8; DANGERS]>,
    pub forest: Vec<u8>,
}

impl Lands {
    pub fn new(geography: &Geography) -> Self {
        let rules = progress_rules();
        let mut lands = Self::default();
        for region in 0..geography.regions.len() {
            let Some((lat, lon)) = point(geography, region) else {
                lands.dangers.push([0; DANGERS]);
                lands.forest.push(0);
                continue;
            };
            let inside = |south, west, north, east| (south..=north).contains(&lat) && (west..=east).contains(&lon);
            // A number of its own for each region, so that neighbours are not all the same.
            let own = (region as i64 * 7_919 + lat * 31 + lon * 17).rem_euclid(21) - 10;
            let dangers = std::array::from_fn(|at| {
                let rule = &rules.dangers[at];
                let zone = rules
                    .zones
                    .iter()
                    .filter(|zone| zone.0 == rule.id && inside(zone.1, zone.2, zone.3, zone.4))
                    .map(|zone| zone.5)
                    .max()
                    .unwrap_or(rule.base);
                let shift = if at == usize::from(danger::QUAKE) && zone == rule.base { 0 } else { own };
                (zone + shift).clamp(0, 100) as u8
            });
            lands.dangers.push(dangers);
            let forest = rules
                .forests
                .iter()
                .filter(|one| inside(one.0, one.1, one.2, one.3))
                .map(|one| one.4)
                .max()
                .unwrap_or(14);
            // Where many people live there are few trees.
            let towns = geography.municipalities_of_region(RegionId::from_index(region));
            let area = geography.total(towns.clone(), Field::Area).max(1);
            let crowd = geography.total(towns, Field::Population) * 100 / area;
            lands.forest.push((forest + own - (crowd / 14).min(24)).clamp(1, 96) as u8);
        }
        lands
    }
}

/// How likely a danger is in a region with the warming of a day, from 0 to 100.
pub fn risk(lands: &Lands, region: usize, kind: u8, warming: i64) -> i64 {
    let rule = &progress_rules().dangers[usize::from(kind)];
    let base = i64::from(lands.dangers[region][usize::from(kind)]);
    (base * (100_000 + rule.heats * (warming - WARMING)) / 100_000).clamp(0, 100)
}

/// What a government would like of each rule, from what it believes and what the country can pay.
fn wanted(beliefs: [u8; 4], rich: i64) -> [i64; RULES] {
    let green = i64::from(beliefs[2]);
    let base = green * 6 / 10 + rich / 2;
    [base - 4, base - 10, base, base - 22, base + rich / 4 - 8].map(|one| one.clamp(3, 95))
}

impl Nature {
    pub fn new(hands: &Hands<'_, '_>, lands: &Lands, country: CountryId) -> Self {
        let geography = hands.scene.geography;
        // Hectares to square kilometres.
        let forest: i64 = geography
            .regions_of(country)
            .map(|region| {
                let towns = geography.municipalities_of_region(RegionId::from_index(region));
                geography.total(towns, Field::Area) / 100 * i64::from(lands.forest[region]) / 100
            })
            .sum();
        let rich = crate::science::richness(hands, country);
        let beliefs = hands.scene.head(country).map_or([50; 4], |head| hands.scene.traits(head).beliefs);
        let rules = wanted(beliefs, rich);
        let mut nature = Self {
            forest,
            first_forest: forest,
            cleared: 0,
            planted: 0,
            cleared_before: 0,
            emissions: 0,
            first_emissions: 0,
            emissions_before: 0,
            rules,
            waste: (18 + rich * 9 / 10).clamp(8, 96),
            recycled: (2 + rich / 3).clamp(1, 60),
            rivers: (24 + rich * 6 / 10).clamp(10, 92),
            sells: false,
            sold: 0,
        };
        nature.cleared = nature.clears(rich, 0);
        nature.cleared_before = nature.cleared;
        nature
    }

    /// Forest that is cut in a year with the rules of today.
    fn clears(&self, rich: i64, law: i64) -> i64 {
        let guard = (self.rules[rule::INSPECTORS] * 4 + self.rules[rule::FINE] * 3 + self.rules[rule::LICENCE] * 3)
            / 10
            + law / 40;
        // Poor countries with large forests lose the most. In rich ones it stopped long ago.
        scale(self.forest, (72 - rich).max(3) * (118 - guard).max(12), 2_600_000)
    }

    pub fn fits(&self) -> bool {
        self.rules.iter().all(|one| (0..=100).contains(one))
            && [self.waste, self.recycled, self.rivers].iter().all(|one| (0..=100).contains(one))
            && self.forest >= 0
            && self.emissions >= 0
    }
}

impl Progress {
    /// Carbon that a country sends to the air in a year, in thousands of tonnes: power, factories, cars and forests that are cut.
    fn emits(&self, hands: &Hands<'_, '_>, country: CountryId) -> i64 {
        let at = country.index();
        let nation = &hands.scene.economy.nations[at];
        let energy = &hands.affairs.postures[at].energy;
        let nature = &self.nature[at];
        let product = scale(nation.year(), ONE, nation.worth.max(1)) / 100;
        // Megawatts needed, all the hours of a year, by the grams of each kilowatt hour.
        let power = energy.need * 8_760 / 1_000_000 * energy.carbon;
        // From 90 to 250 grams for each dollar, more where a dollar is hard to make.
        let rich = crate::science::richness(hands, country);
        let grams = 250 - (rich * 2).min(160);
        let factories = product / 1_000_000 * grams / 1000;
        let price = energy.choices[2] / 25;
        let clean: i64 = progress_rules()
            .technologies
            .iter()
            .zip(&self.knowhow[at].levels)
            .map(|(rule, &level)| rule.carbon * (level - 600).max(0) / 400)
            .sum();
        let made = part(power + factories, (1000 - clean - price).max(150) * 1000);
        // Each square kilometre that is cut is about fifty thousand tonnes, and one that is planted takes one thousand in a year.
        (made + nature.cleared * 48 - nature.planted / 2).max(0)
    }

    /// The first emissions, and the ones of the world, from which warming is counted.
    pub fn count_air(&mut self, hands: &Hands<'_, '_>) {
        let mut world = 0;
        for country in hands.scene.geography.country_ids() {
            if !hands.scene.is_lived(country) {
                continue;
            }
            let emissions = self.emits(hands, country);
            let nature = &mut self.nature[country.index()];
            nature.emissions = emissions;
            if nature.first_emissions == 0 {
                (nature.first_emissions, nature.emissions_before) = (emissions, emissions);
            }
            world += emissions;
        }
        if self.first_emissions == 0 {
            self.first_emissions = world.max(1);
        }
        self.emissions = world;
    }

    /// A month of forests, rubbish, rivers and air.
    pub fn nature_month(&mut self, hands: &mut Hands<'_, '_>) {
        let (_, month, _) = hands.scene.day.parts();
        for country in hands.scene.lived() {
            let at = country.index();
            let rich = crate::science::richness(hands, country);
            if month == 1 {
                (self.nature[at].cleared_before, self.nature[at].emissions_before) =
                    (self.nature[at].cleared, self.nature[at].emissions);
            }
            // The law about forests, against the first day, in thousandths of its range.
            let law = hands.scene.rules.laws.iter().find(|law| law.id == "deforestation").map_or(0, |law| {
                let parameter = &law.parameters[0];
                let now = hands.governments.nations[at].values(law)[0];
                (now - parameter.start) * 1000 / (parameter.most - parameter.least).max(1)
            });
            if !hands.governments.is_held(country)
                && let Some(head) = hands.scene.head(country)
            {
                let goals = wanted(hands.scene.traits(head).beliefs, rich);
                for (now, goal) in self.nature[at].rules.iter_mut().zip(goals) {
                    *now = toward(*now, goal, 20);
                }
            }
            let trust = hands.scene.society.climates[at].trust;
            let nature = &mut self.nature[at];
            nature.cleared = toward(nature.cleared, nature.clears(rich, law), 10);
            // Up to three for each thousand of what was lost comes back in a year.
            let room = (nature.first_forest - nature.forest).max(0) + nature.first_forest / 60;
            nature.planted = toward(nature.planted, room * nature.rules[rule::REPLANT] / 1_600, 10);
            nature.forest = (nature.forest - nature.cleared / 12 + nature.planted / 12).max(0);
            nature.waste =
                toward(nature.waste, (nature.rules[rule::WASTE] * 7 / 10 + rich * 5 / 10 + 6).clamp(4, 98), 30);
            nature.recycled = toward(nature.recycled, (nature.rules[rule::WASTE] / 3 + rich / 4).clamp(1, 80), 36);
            nature.rivers = toward(
                nature.rivers,
                (nature.waste * 5 / 10 + nature.rules[rule::LICENCE] * 2 / 10 + trust / 50).clamp(4, 97),
                40,
            );
            self.sell_carbon(hands, country);
        }
        self.count_air(hands);
        let step = PER_YEAR * self.emissions / self.first_emissions.max(1);
        // Kept in millionths so that a month is not lost.
        self.heat += step * 1000 / 12;
        let whole = self.heat / 1000;
        self.heat -= whole * 1000;
        self.warming += whole;
        if month == 1 {
            self.past.push((hands.scene.day.year(), self.warming));
        }
        if self.warming >= self.told + 250 {
            self.told = self.warming;
            hands.scene.write(
                News::world(EventKind::WorldWarmed)
                    .because(Because::World(Topic::Energy))
                    .about(Topic::Nature)
                    .with(EffectKind::Score, self.warming),
            );
        }
        // Money for carbon follows how worried the world is.
        self.price = toward(self.price, 1_400 + (self.warming - WARMING).max(0) * 9, 24);
    }

    /// Emissions under the ones of the first day are sold to who has too many, for the treasury.
    fn sell_carbon(&mut self, hands: &mut Hands<'_, '_>, country: CountryId) {
        let nature = &mut self.nature[country.index()];
        let spare = (nature.first_emissions * 97 / 100 - nature.emissions).max(0);
        let dollars = if nature.sells { spare * 1000 / 12 * self.price / 4 } else { 0 };
        nature.sold = toward(nature.sold, dollars * 12, 6);
        if dollars > 0 {
            // Who sends the most above what it did on the first day pays for it.
            let buyer = hands
                .scene
                .geography
                .country_ids()
                .filter(|&other| other != country && hands.scene.is_lived(other) && !self.nature[other.index()].sells)
                .max_by_key(|&other| {
                    let one = &self.nature[other.index()];
                    (one.emissions - one.first_emissions * 9 / 10, std::cmp::Reverse(other))
                });
            if let Some(buyer) = buyer {
                sp_geopolitics::move_money(hands.scene.economy, buyer, country, dollars);
            }
        }
    }

    /// The disasters of a month. Each danger looks at one region of each country, and warming makes some more frequent.
    pub fn disasters_month(&mut self, hands: &mut Hands<'_, '_>) {
        for country in hands.scene.lived() {
            let regions = hands.scene.geography.regions_of(country);
            for kind in 0..DANGERS as u8 {
                let mut random = hands.scene.random(stream::DISASTERS, country.0 << 3 | u32::from(kind));
                let region = regions.start + random.below(regions.len() as u32) as usize;
                let risk = risk(&self.lands, region, kind, self.warming);
                // Large countries have more places where something can happen.
                let size = (regions.len() as i64).isqrt().clamp(1, 9);
                let chance = risk * risk * size / if kind == danger::QUAKE { 12 } else { 4 };
                if !random.chance(chance as u32, 100_000) {
                    continue;
                }
                let strength = 180 + i64::from(random.below(500)) + i64::from(random.below(320)) * risk / 100;
                self.strike(hands, country, region, kind, strength.min(1000));
            }
        }
        self.disasters.truncate(KEPT);
    }

    /// Something happens in a region: people die, others lose their homes, and what was built has to be built again.
    pub fn strike(
        &mut self,
        hands: &mut Hands<'_, '_>,
        country: CountryId,
        region: usize,
        kind: u8,
        strength: i64,
    ) -> EventId {
        let rule = &progress_rules().dangers[usize::from(kind)];
        let towns = hands.scene.geography.municipalities_of_region(RegionId::from_index(region));
        let people = hands.scene.population.of_towns(towns.clone()) as i64;
        let climate = &hands.scene.society.climates[country.index()];
        // Good hospitals, roads and houses save lives.
        let ready = 40 + i64::from(climate.average.offer[0]) / 25 + i64::from(climate.average.offer[7]) / 40;
        let dead = scale(people, rule.dead * strength / 1000 * (150 - ready).max(20), 100_000_000);
        let homeless = scale(people, rule.damage * strength / 1000, 7_000);
        let nation = &hands.scene.economy.nations[country.index()];
        let year = scale(nation.year(), people, nation.people.max(1));
        let cost = scale(year, rule.damage * strength / 1000, 2_600);
        self.next += 1;
        let (number, day) = (self.next, hands.scene.day);
        let kind_of = [
            EventKind::FloodHit,
            EventKind::DroughtBegan,
            EventKind::FireSpread,
            EventKind::LandslideHit,
            EventKind::HeatWave,
            EventKind::StormHit,
            EventKind::EarthquakeHit,
        ][usize::from(kind)];
        let because = if kind == danger::QUAKE { Because::Event(EventId(0)) } else { Because::World(Topic::Nature) };
        let news = News::of(kind_of, country)
            .because(because)
            .about(Topic::Nature)
            .with(EffectKind::Danger, kind.into())
            .with(EffectKind::Region, region as i64)
            .with(EffectKind::Dead, dead)
            .with(EffectKind::Refugees, homeless)
            .with(EffectKind::Cents, hands.dollars(country, cost));
        let event = hands.scene.write(news);
        if dead > 0 {
            hands.scene.population.lose(country, towns, dead as u64);
        }
        let nation = &mut hands.scene.economy.nations[country.index()];
        if kind == danger::DROUGHT {
            nation.drought = nation.drought.max((strength / 90) as u8);
            hands.affairs.postures[country.index()].energy.water =
                (hands.affairs.postures[country.index()].energy.water - strength / 4).max(80);
        } else {
            // A month of what was destroyed. It is built again in some years.
            let lost = (cost / 12).min(nation.capacity / 12);
            nation.capacity = (nation.capacity - lost).max(1);
            hands.affairs.postures[country.index()].ruined += lost;
        }
        if kind == danger::FIRE {
            let nature = &mut self.nature[country.index()];
            nature.forest -= (nature.forest * strength / 90_000).min(nature.forest);
        }
        self.disasters
            .insert(0, Disaster { number, kind, region: region as u32, day, strength, dead, homeless, cost, event });
        event
    }
}

/// The chance of a danger in a region in the next year, from 0 to 100.
pub fn chance_in_year(lands: &Lands, regions: usize, region: usize, kind: u8, warming: i64) -> i64 {
    let risk = risk(lands, region, kind, warming);
    let size = (regions as i64).isqrt().clamp(1, 9);
    let monthly = risk * risk * size / if kind == danger::QUAKE { 12 } else { 4 };
    // In a hundred thousand, for the country. A region is as likely as its danger against the others, which is close enough to a third of it.
    let mut free = 1_000_000_i64;
    for _ in 0..12 {
        free = free * (100_000 - (monthly * 3).min(90_000)) / 100_000;
    }
    (1_000_000 - free) / 10_000
}
