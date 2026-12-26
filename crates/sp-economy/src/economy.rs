//! The month of the whole world, in order: prices of the world and money, what everybody wants, trade, what happens, regions and towns.

use rayon::prelude::*;
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, Date, EffectKind, EventKind, News, ONE, Random, Seed, Topic, apportion, codec, part, ratio,
    scale, toward,
};
use sp_geo::{Field, Geography};

use crate::book::{Debtor, Flow, Holder};
use crate::links::Links;
use crate::locals::{Locals, Together};
use crate::money::{Currency, Zone, reformed};
use crate::nation::{Around, Beginning, FirstTrade, Nation, local_interest, wanted_trade};
use crate::nation::{BANKS, BLOCKED, DEFAULT, IDLE, PRICES, RATING, RECESSION};
use crate::sector::{Area, Product, Sector, Tax};
use crate::trade::Trade;

/// What foreigners earn in a year from what they own.
const YIELD: i64 = 35_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Economy {
    pub nations: Vec<Nation>,
    pub currencies: Vec<Currency>,
    pub trade: Trade,
    pub regions: Locals,
    pub towns: Locals,
    /// How well each town does against the first day, in thousandths.
    pub vigor: Vec<u16>,
    /// Many large countries are in recession.
    pub crisis: bool,
    /// Money that the hand of a player made in a free world, in cents of dollar. Without it, what countries owe each other adds up to nothing.
    pub created: i64,
}

codec!(Economy { nations, currencies, trade, regions, towns, vigor, crisis, created });

/// What changes a town from outside the economy.
pub struct Outside<'a> {
    pub around: &'a [Around],
    /// How good life and business are in each town, in thousandths.
    pub quality: &'a [u16],
}

pub fn members(geography: &Geography) -> Vec<Vec<CountryId>> {
    let mut members = vec![Vec::new(); geography.currencies.len()];
    for id in geography.country_ids() {
        members[usize::from(geography.country(id).currency)].push(id);
    }
    members
}

impl Economy {
    pub fn new(geography: &Geography, links: &Links, day: Date, around: &[Around], employed: &[i64]) -> Self {
        let zones = members(geography);
        let currencies: Vec<Currency> = zones.iter().map(|members| Currency::new(geography, members, day)).collect();
        let product = |id: CountryId| geography.total(geography.municipalities_of(id), Field::Gdp);
        let active: Vec<bool> = geography
            .country_ids()
            .map(|id| links.is_lived(id.index()) && product(id) > 10_000_000 && around[id.index()].force > 0)
            .collect();
        let first: Vec<FirstTrade> = geography
            .country_ids()
            .map(|id| {
                if active[id.index()] {
                    wanted_trade(geography.country(id), product(id))
                } else {
                    FirstTrade { exports: [0; Product::COUNT], imports: [0; Product::COUNT] }
                }
            })
            .collect();
        let (trade, bought, sold) = Trade::new(links, &first);
        let mut nations: Vec<Nation> = geography
            .country_ids()
            .map(|id| {
                if !active[id.index()] {
                    return Nation::empty();
                }
                let country = geography.country(id);
                let towns = geography.municipalities_of(id);
                Nation::new(
                    &Beginning {
                        country,
                        product: product(id),
                        around: around[id.index()],
                        employed: employed[id.index()],
                        town_spending: geography.total(towns.clone(), Field::Spending),
                        town_debt: geography.total(towns, Field::Debt),
                        regions: geography.regions_of(id).len(),
                        policy: currencies[usize::from(country.currency)].policy,
                    },
                    &FirstTrade { exports: sold[id.index()], imports: bought[id.index()] },
                )
            })
            .collect();

        let mut regions = Locals::new(geography.regions.len());
        let mut towns = Locals::new(geography.municipalities.names.len());
        let region_parts = regions.split(geography.country_ids().map(|id| geography.regions_of(id)));
        let town_parts = towns.split(geography.country_ids().map(|id| geography.municipalities_of(id)));
        for (((id, nation), mut region), mut town) in
            geography.country_ids().zip(&nations).zip(region_parts).zip(town_parts)
        {
            let book = &nation.book;
            let weights = region_needs(geography, id);
            region.begin(book.cash(Holder::Regions), book.owed(Debtor::Regions), nation.by_regions, &weights);
            let weights = town_needs(geography, id);
            town.begin(book.cash(Holder::Towns), book.owed(Debtor::Towns), nation.by_towns, &weights);
        }
        for (id, nation) in geography.country_ids().zip(&mut nations) {
            if nation.active {
                nation.notch = safety(nation, &currencies[usize::from(geography.country(id).currency)], 450_000);
                nation.premium = nation.notch * nation.notch * 250;
                nation.usual_rate += nation.premium / 2;
            }
        }
        Self {
            nations,
            currencies,
            trade,
            regions,
            towns,
            vigor: vec![1000; geography.municipalities.names.len()],
            crisis: false,
            created: 0,
        }
    }

    /// Money from nowhere, for the treasury of a country. Whoever counts the money of the world finds it in `created`.
    pub fn create_money(&mut self, country: CountryId, dollars: i64) {
        let nation = &mut self.nations[country.index()];
        nation.book.from_abroad(Flow::Support, Holder::Nation, dollars, part(dollars, nation.worth));
        self.created += dollars;
    }

    pub fn currency_of(&self, geography: &Geography, country: CountryId) -> &Currency {
        &self.currencies[usize::from(geography.country(country).currency)]
    }

    /// The country whose prices are the ones of the world: the largest that uses dollars or, in a small world, the largest of all.
    fn leader(&self, geography: &Geography, zones: &[Vec<CountryId>]) -> Option<CountryId> {
        let dollar = geography.currencies.iter().position(|currency| currency.code == "USD");
        let home = dollar.and_then(|at| zones[at].iter().copied().max_by_key(|id| self.nations[id.index()].year()));
        home.filter(|id| self.nations[id.index()].active).or_else(|| {
            geography.country_ids().max_by_key(|id| (self.nations[id.index()].year(), std::cmp::Reverse(*id)))
        })
    }

    /// A month of everything. Returns what is worth writing down, in the order it happened.
    pub fn month(
        &mut self,
        geography: &Geography,
        links: &Links,
        seed: Seed,
        day: Date,
        outside: &Outside<'_>,
    ) -> Vec<News> {
        let mut news = Vec::new();
        let zones = members(geography);
        self.nature(geography, seed, day, &mut news);
        self.move_money(geography, &zones, seed, day, outside, &mut news);

        let currencies = &self.currencies;
        let policy = |country: usize| currencies[usize::from(geography.countries[country].currency)].policy;
        let prices = self.trade.prices;
        self.nations.par_iter_mut().enumerate().filter(|(_, nation)| nation.active).for_each(|(country, nation)| {
            nation.plan(policy(country), &prices);
        });
        let bought: Vec<_> = self.nations.iter().map(Nation::asks_the_world).collect();
        let sold = self.trade.sell(links, &bought, Some(&self.nations));
        self.nations.par_iter_mut().enumerate().filter(|(_, nation)| nation.active).for_each(|(country, nation)| {
            nation.settle(&outside.around[country], policy(country), bought[country], sold[country]);
        });
        for (country, nation) in self.nations.iter().enumerate().filter(|(_, nation)| nation.active) {
            self.trade.lose_customers(country, nation.heat(), ratio(nation.demand.exports, nation.capacity));
        }
        self.invest_abroad();

        let changes = self.trade.changes;
        let currencies = &self.currencies;
        let eaten: Vec<i64> = self
            .nations
            .par_iter_mut()
            .enumerate()
            .map(|(country, nation)| {
                if !nation.active {
                    return 0;
                }
                let currency = &currencies[usize::from(geography.countries[country].currency)];
                let mut random = Random::new(seed, stream::ECONOMY, country as u32, day);
                let mut luck = |size: u32| i64::from(random.below(2 * size + 1)) - i64::from(size);
                let month = nation.price(currency.slide, &changes, luck(2_500));
                nation.feel(currency.target, currency.credibility, outside.around[country].approval, luck(36_000));
                month
            })
            .collect();
        self.live_locally(geography, links, &eaten);
        let currencies = &self.currencies;
        for (country, nation) in self.nations.iter_mut().enumerate().filter(|(_, nation)| nation.active) {
            nation.book.revalue(nation.worth);
            nation.finance(currencies[usize::from(geography.countries[country].currency)].policy);
        }
        self.shine(geography, outside.quality);
        for country in geography.country_ids() {
            if self.nations[country.index()].active {
                self.watch(geography, country, seed, day, outside.around[country.index()].approval, &mut news);
            }
        }
        self.watch_the_world(&mut news);
        news
    }

    /// Rain, wells and mines: what happens to the world without anyone deciding it.
    fn nature(&mut self, geography: &Geography, seed: Seed, day: Date, news: &mut Vec<News>) {
        let mut random = Random::new(seed, stream::NATURE, u32::MAX - 1, day);
        for (at, (kind, once_in)) in
            [(EventKind::FoodCrisis, 130), (EventKind::EnergyCrisis, 150)].into_iter().enumerate()
        {
            if self.trade.scarce[at] == 0 && random.chance(1, once_in) {
                self.trade.scarce[at] = 10 + random.below(12) as u8;
                news.push(
                    News::world(kind).because(Because::World(Topic::Nature)).about(Topic::Nature).about(Topic::Trade),
                );
            }
        }
        // What the world buys of each product in a month.
        let asked: [i64; Product::COUNT] =
            std::array::from_fn(|product| self.nations.iter().map(|nation| nation.imports[product]).sum());
        // A city with a flag has nothing under it that nobody saw: a thousand square kilometres is the least.
        let land = |id| geography.total(geography.municipalities_of(id), Field::Area) >= 100_000;
        for id in geography.country_ids() {
            let nation = &mut self.nations[id.index()];
            if !nation.active {
                continue;
            }
            let mut random = Random::new(seed, stream::NATURE, id.0, day);
            // A country that lives from the land suffers a drought every nine years or so.
            if nation.drought == 0 && random.chance(1, 110) {
                nation.drought = 4 + random.below(8) as u8;
                let farming = ratio(nation.output[Sector::Farming.index()], nation.months[0]);
                let lost = part(nation.capacity, part(farming, 180_000));
                nation.capacity -= lost;
                let strength = &mut self.trade.strength[id.index()][Product::Food.index()];
                *strength -= *strength / 8;
                news.push(
                    News::of(EventKind::DroughtBegan, id)
                        .because(Because::Of(Topic::Nature))
                        .about(Topic::Nature)
                        .about(Topic::Production)
                        .with(EffectKind::Share, farming)
                        .with(EffectKind::Cents, -lost * 12),
                );
            } else if land(id) && random.chance(1, 1400) {
                let product = if random.chance(1, 2) { Product::Fuel } else { Product::Ore };
                // Even who sold none of it can now sell a part of what the country makes.
                let least = self.trade.strength_to_sell(product, nation.capacity / 25, asked[product.index()]);
                let strength = &mut self.trade.strength[id.index()][product.index()];
                *strength += (*strength / 2).max(least);
                news.push(
                    News::of(EventKind::MineralsFound, id)
                        .because(Because::Of(Topic::Nature))
                        .about(Topic::Nature)
                        .about(Topic::Trade)
                        .with(EffectKind::Sector, product as i64),
                );
            }
        }
    }

    fn move_money(
        &mut self,
        geography: &Geography,
        zones: &[Vec<CountryId>],
        seed: Seed,
        day: Date,
        outside: &Outside<'_>,
        news: &mut Vec<News>,
    ) {
        let everyone: Vec<CountryId> = geography.country_ids().collect();
        let world_heat = Zone::of(&self.nations, &everyone).heat;
        self.trade.move_prices(seed, day, world_heat);
        let Some(leader) = self.leader(geography, zones) else { return };
        let of_leader = usize::from(geography.country(leader).currency);
        let world = Zone::of(&self.nations, &zones[of_leader]);
        let world_policy = self.currencies[of_leader].policy;
        for (at, members) in zones.iter().enumerate() {
            let currency = &mut self.currencies[at];
            let Some(home) = currency.home.map(CountryId).filter(|home| self.nations[home.index()].active) else {
                continue;
            };
            let zone = Zone::of(&self.nations, members);
            if at == of_leader {
                currency.slide = 0;
            } else {
                news.extend(currency.float(seed, at, day, &zone, &world, world_policy));
            }
            news.extend(currency.decide(day, &zone, outside.around[home.index()].approval));
            let level = self.nations[home.index()].level;
            // With one money, a country cannot be many times dearer than the others: people buy on the other side of the border.
            for member in members.iter().filter(|member| **member != home) {
                let nation = &mut self.nations[member.index()];
                if nation.level > level.saturating_mul(4) {
                    nation.pace = nation.pace.min(target_of(zone.inflation));
                    nation.expected = nation.expected.min(target_of(zone.inflation));
                }
            }
            let luck = Random::new(seed, stream::MONEY, at as u32 | 1 << 30, day).chance(1, 20);
            if currency.needs_reform(level, zone.inflation, luck) {
                let zeros = currency.loses_zeros(level);
                currency.reform(zeros);
                for member in members {
                    self.nations[member.index()].change_money(zeros);
                }
                news.push(reformed(home));
            }
        }
        // What a dollar of the world buys in each country.
        let level = self.nations[leader.index()].level;
        for id in geography.country_ids() {
            let dollar = self.currencies[usize::from(geography.country(id).currency)].dollar;
            let nation = &mut self.nations[id.index()];
            if nation.active {
                nation.worth = scale(dollar, level, nation.level).clamp(250_000, 4_000_000);
            }
        }
    }

    /// Money crosses borders to own companies and to be lent. What leaves one country arrives in another.
    fn invest_abroad(&mut self) {
        let worth = |nation: &Nation| nation.worth.max(1);
        let arrives: Vec<i64> = self
            .nations
            .iter()
            .map(|n| part(part(scale(n.months[0], ONE, worth(n)), n.attracts), n.confidence))
            .collect();
        let earned: Vec<i64> = self.nations.iter().map(|n| part(n.foreign_owned, YIELD) / 12).collect();
        let owners: Vec<u64> =
            self.nations.iter().map(|n| if n.active { n.owned_abroad.max(1) as u64 } else { 0 }).collect();
        let leaves = apportion(arrives.iter().sum::<i64>() as u64, &owners);
        let returns = apportion(earned.iter().sum::<i64>() as u64, &owners);
        // Who owes abroad pays interest to who lent.
        let owes: Vec<i64> = self.nations.iter().map(|n| part((-n.book.abroad()).max(0), 40_000) / 12).collect();
        let lent: Vec<u64> = self.nations.iter().map(|n| n.book.abroad().max(0) as u64).collect();
        let received = if lent.iter().all(|&l| l == 0) {
            vec![0; lent.len()]
        } else {
            apportion(owes.iter().sum::<i64>() as u64, &lent)
        };
        let nobody = lent.iter().all(|&l| l == 0);
        // A country that owes more than it makes in a year does not pay all of it. Who lent takes the loss.
        let relief: Vec<i64> = self
            .nations
            .iter()
            .map(|n| ((-n.book.abroad()).max(0) - scale(n.year(), ONE, worth(n))).max(0) / 18)
            .collect();
        let has_lenders = !nobody;
        let lost = if nobody { Vec::new() } else { apportion(relief.iter().sum::<i64>() as u64, &lent) };
        // Money sent home and help: what some receive, others send.
        let supports: Vec<i64> =
            self.nations.iter().map(|n| part(scale(n.months[0], ONE, worth(n)), n.support)).collect();
        let helped: i64 = supports.iter().map(|s| s.max(&0)).sum();
        let givers: Vec<u64> = supports.iter().map(|s| (-s).max(0) as u64).collect();
        let given = apportion(helped as u64, &givers);
        let has_givers = givers.iter().any(|&g| g > 0);
        for (at, nation) in self.nations.iter_mut().enumerate().filter(|(_, nation)| nation.active) {
            if has_lenders {
                let less = relief[at] - lost[at] as i64;
                nation.book.forgive(less, part(less, nation.worth));
            }
            let invested = arrives[at] - leaves[at] as i64;
            let income = returns[at] as i64 - earned[at] + if nobody { 0 } else { received[at] as i64 - owes[at] };
            let here = |dollars: i64| part(dollars, nation.worth);
            let (invested_here, income_here) = (here(invested), here(income));
            nation.book.from_abroad(Flow::ForeignInvestment, Holder::Companies, invested, invested_here);
            nation.book.from_abroad(Flow::ForeignIncome, Holder::Companies, income, income_here);
            if has_givers {
                let sent = supports[at].max(0) - given[at] as i64;
                let sent_here = part(sent, nation.worth);
                nation.book.from_abroad(Flow::Support, Holder::Families, sent, sent_here);
            }
            nation.foreign_owned += arrives[at] - nation.foreign_owned / 240;
            nation.owned_abroad += leaves[at] as i64 - nation.owned_abroad / 240;
        }
    }

    /// Regions and towns receive, pay and plan.
    fn live_locally(&mut self, geography: &Geography, links: &Links, eaten: &[i64]) {
        let (nations, vigor, currencies) = (&self.nations, &self.vigor, &self.currencies);
        let regions = self.regions.split(geography.country_ids().map(|id| geography.regions_of(id)));
        let towns = self.towns.split(geography.country_ids().map(|id| geography.municipalities_of(id)));
        let lived: Vec<(Together, Together)> = regions
            .into_par_iter()
            .zip(towns)
            .enumerate()
            .map(|(country, (mut region, mut town))| {
                let nation = &nations[country];
                if !nation.active {
                    return Default::default();
                }
                let id = CountryId(country as u32);
                let policy = currencies[usize::from(geography.countries[country].currency)].policy;
                let interest = local_interest(nation.debt_rate, policy);
                let book = &nation.book;
                let needs = region_needs(geography, id);
                let regions =
                    region.month(eaten[country], (book.flow(Flow::RegionTransfers), &needs), (0, &needs), interest);
                let range = geography.municipalities_of(id);
                let output: Vec<u64> = outputs(links, nation, &vigor[range.clone()], range)
                    .iter()
                    .map(|sectors| sectors.iter().sum::<i64>() as u64)
                    .collect();
                let towns = town.month(
                    eaten[country],
                    (book.flow(Flow::TownTransfers), &town_needs(geography, id)),
                    (book.flow(Flow::LocalTax), &output),
                    interest,
                );
                (regions, towns)
            })
            .collect();
        for ((nation, (regions, towns)), &eaten) in
            self.nations.iter_mut().zip(lived).zip(eaten).filter(|((n, _), _)| n.active)
        {
            nation.book.erode(eaten, (regions.cash_lost, regions.debt_lost), (towns.cash_lost, towns.debt_lost));
            nation.book.pay_banks(Flow::RegionInterest, Holder::Regions, regions.interest);
            nation.book.pay_banks(Flow::TownInterest, Holder::Towns, towns.interest);
            nation.book.pay(Flow::LocalTax, Holder::Companies, Holder::Regions, regions.extra);
            nation.book.pay(Flow::LocalTax, Holder::Companies, Holder::Towns, towns.extra);
            nation.book.lend(Debtor::Regions, regions.borrowed);
            nation.book.lend(Debtor::Towns, towns.borrowed);
            (nation.by_regions, nation.by_towns) = (regions.spending, towns.spending);
        }
    }

    /// Towns where life is better than in the rest of the country produce a little more each year, and the others a little less.
    fn shine(&mut self, geography: &Geography, quality: &[u16]) {
        for region in geography.country_ids().filter(|id| self.nations[id.index()].active) {
            let towns = geography.municipalities_of(region);
            let own = &quality[towns.clone()];
            let average = own.iter().map(|&q| i64::from(q)).sum::<i64>() / own.len().max(1) as i64;
            for (vigor, &quality) in self.vigor[towns].iter_mut().zip(own) {
                let goal = 1000 + (i64::from(quality) - average) * 2;
                *vigor = toward(i64::from(*vigor), goal, 150).clamp(300, 3000) as u16;
            }
        }
    }

    /// Looks for what somebody would tell about a country, and why it happened.
    fn watch(
        &mut self,
        geography: &Geography,
        id: CountryId,
        seed: Seed,
        day: Date,
        approval: i64,
        news: &mut Vec<News>,
    ) {
        let in_recession = |economy: &Self, id: u32| economy.nations[id as usize].going[RECESSION];
        let currency = usize::from(geography.country(id).currency);
        let policy = self.currencies[currency].policy;
        let target = self.currencies[currency].target;
        let seller = self.best_customer(geography, id);
        let customer_is_sick = seller.is_some_and(|customer| in_recession(self, customer.0));
        let nation = &mut self.nations[id.index()];
        nation.since.iter_mut().for_each(|months| *months = months.saturating_add(1));
        let mut tell = |what: News| news.push(what);

        // Production of three months against the three months half a year before.
        let recent: i64 = nation.months[..3].iter().sum();
        let before: i64 = nation.months[6..9].iter().sum();
        let change = ratio(recent, before) - ONE;
        if !nation.going[RECESSION] && change < -12_000 && nation.since[RECESSION] > 9 {
            (nation.going[RECESSION], nation.since[RECESSION]) = (true, 0);
            let why = nation.why_less(policy);
            let mut event =
                News::of(EventKind::RecessionBegan, id).about(Topic::Production).with(EffectKind::Change, change);
            event = match seller.filter(|_| why == Topic::Trade && customer_is_sick) {
                Some(customer) => event.because(Because::Abroad(customer, Topic::Production)),
                None if why == Topic::Trade => {
                    event.because(Because::Of(Topic::Trade)).because(Because::World(Topic::Trade))
                }
                // Dear or cheap money is behind every decision to buy and to invest.
                None => event
                    .because(Because::Of(why))
                    .because(Because::Of(Topic::Interest))
                    .because(Because::Of(Topic::Debt)),
            };
            // Companies still wait for the budget that the parliament refused.
            if nation.since[BLOCKED] < 12 {
                event = event.because(Because::Of(Topic::Budget));
            }
            tell(event.with(EffectKind::Topic, why as i64));
        } else if nation.going[RECESSION] && change > 4_000 && nation.since[RECESSION] > 5 {
            (nation.going[RECESSION], nation.since[RECESSION]) = (false, 0);
            tell(
                News::of(EventKind::RecessionEnded, id)
                    .because(Because::Of(Topic::Production))
                    .because(Because::Of(Topic::Interest))
                    .about(Topic::Production)
                    .with(EffectKind::Change, change),
            );
        }

        let idle = nation.idle();
        let more = idle - nation.past_idle[12];
        if more > 20_000 && nation.since[IDLE] > 18 {
            nation.since[IDLE] = 0;
            tell(
                News::of(EventKind::UnemploymentSurged, id)
                    .because(Because::Of(Topic::Production))
                    .about(Topic::Jobs)
                    .with(EffectKind::Share, idle)
                    .with(EffectKind::Change, more),
            );
        }

        let inflation = nation.inflation();
        if !nation.going[PRICES] && inflation > target + 50_000 && inflation > target * 2 && nation.since[PRICES] > 12 {
            (nation.going[PRICES], nation.since[PRICES]) = (true, 0);
            let parts = nation.inflation_by_part();
            let largest = parts.iter().enumerate().max_by_key(|(_, part)| **part).map_or(0, |(at, _)| at);
            let mut event =
                News::of(EventKind::InflationSurged, id).about(Topic::Prices).with(EffectKind::Share, inflation);
            event = match largest {
                0 if nation.drought > 0 => event.because(Because::Of(Topic::Nature)),
                0 | 2 => event.because(Because::World(Topic::Nature)),
                _ => event,
            };
            tell(
                event
                    .because(Because::Of(Topic::Currency))
                    .because(Because::Of(Topic::Interest))
                    .with(EffectKind::Topic, largest as i64),
            );
        } else if nation.going[PRICES] && inflation < target + 15_000 && nation.since[PRICES] > 6 {
            (nation.going[PRICES], nation.since[PRICES]) = (false, 0);
            tell(
                News::of(EventKind::InflationTamed, id)
                    .because(Because::Of(Topic::Interest))
                    .about(Topic::Prices)
                    .with(EffectKind::Share, inflation),
            );
        }

        if nation.bank_capital() < 45_000 {
            let assets = nation.book.lent() + nation.debt() - nation.book.bonds_of_families();
            // A government can only save as much as somebody lends to it.
            let saved = (part(assets, 80_000) - nation.book.equity()).min(nation.year() / 12);
            nation.book.pay_banks(Flow::Rescue, Holder::Nation, saved);
            nation.confidence = (nation.confidence - 80_000).max(600_000);
            nation.finance(policy);
            if nation.since[BANKS] > 24 {
                nation.since[BANKS] = 0;
                tell(
                    News::of(EventKind::BanksRescued, id)
                        .because(Because::Of(Topic::Production))
                        .because(Because::Of(Topic::Currency))
                        .because(Because::Of(Topic::Debt))
                        .about(Topic::Banks)
                        .about(Topic::Debt)
                        .with(EffectKind::Cents, saved),
                );
            }
        }

        let mut random = Random::new(seed, stream::BUDGET, id.0, day);
        let burden = ratio(nation.interest(), nation.revenue().max(1));
        let lost_hope = nation.notch >= 17 && burden > 380_000 && nation.since[DEFAULT] > 96 && random.chance(1, 18);
        if lost_hope || (burden > 750_000 && nation.since[DEFAULT] > 12) {
            // Enough for the rest to be paid one day.
            let share = (ONE - ratio(500_000, nation.debt_share())).clamp(400_000, 950_000);
            let lost = nation.book.cut_bonds(share);
            (nation.since[DEFAULT], nation.notch) = (0, 20);
            nation.debt_rate /= 2;
            nation.confidence = (nation.confidence - 200_000).max(600_000);
            tell(
                News::of(EventKind::DebtDefaulted, id)
                    .because(Because::Of(Topic::Debt))
                    .because(Because::Of(Topic::Budget))
                    .about(Topic::Debt)
                    .with(EffectKind::Cents, lost)
                    .with(EffectKind::Share, burden),
            );
        }
        if nation.since[RATING] >= 6 {
            nation.since[RATING] = 0;
            let deserved = safety(nation, &self.currencies[currency], approval);
            let change = (deserved - nation.notch).clamp(-2, 3);
            // One step may be luck. Two are not.
            if change.abs() >= 2 {
                nation.notch = (nation.notch + change).clamp(0, 20);
                tell(
                    News::of(EventKind::RatingChanged, id)
                        .because(Because::Of(Topic::Debt))
                        .because(Because::Of(Topic::Budget))
                        .because(Because::Of(Topic::Production))
                        .about(Topic::Debt)
                        .with(EffectKind::Notch, nation.notch)
                        .with(EffectKind::Change, change),
                );
            }
        }
        nation.premium = toward(nation.premium, nation.notch * nation.notch * 250, 8);
        nation.past_idle.pop();
        nation.past_idle.insert(0, idle);
    }

    /// The country that buys the most from another one, among the large ones near it.
    fn best_customer(&self, geography: &Geography, seller: CountryId) -> Option<CountryId> {
        geography
            .country_ids()
            .filter(|&id| id != seller && self.nations[id.index()].active)
            .max_by_key(|&id| (self.nations[id.index()].demand.imports, std::cmp::Reverse(id)))
    }

    fn watch_the_world(&mut self, news: &mut Vec<News>) {
        let all: i128 = self.nations.iter().map(|nation| i128::from(nation.months[0])).sum();
        let sick: i128 =
            self.nations.iter().filter(|n| n.going[RECESSION]).map(|nation| i128::from(nation.months[0])).sum();
        let share = if all == 0 { 0 } else { (sick * i128::from(ONE) / all) as i64 };
        if !self.crisis && share > 400_000 {
            self.crisis = true;
            let first = self
                .nations
                .iter()
                .enumerate()
                .filter(|(_, n)| n.going[RECESSION])
                .max_by_key(|(at, n)| (n.months[0], std::cmp::Reverse(*at)))
                .map(|(at, _)| CountryId(at as u32));
            if let Some(first) = first {
                news.push(
                    News::world(EventKind::WorldCrisis)
                        .because(Because::Abroad(first, Topic::Production))
                        .because(Because::World(Topic::Nature))
                        .about(Topic::Production)
                        .about(Topic::Trade)
                        .with(EffectKind::Share, share),
                );
            }
        } else if share < 120_000 {
            self.crisis = false;
        }
    }

    /// The government decides the year (ECO-02, ECO-03): how much to spend, on what, and how much to charge. `needs` says how much worse than the
    /// rest each area is, and `parliament` whether somebody can refuse.
    #[expect(clippy::too_many_arguments, reason = "each one belongs to another system")]
    pub fn budget(
        &mut self,
        geography: &Geography,
        id: CountryId,
        around: &Around,
        needs: &[i64; Area::COUNT],
        parliament: bool,
        seed: Seed,
        day: Date,
    ) -> Option<News> {
        let target = self.currency_of(geography, id).target;
        let nation = &mut self.nations[id.index()];
        if !nation.active {
            return None;
        }
        let year = nation.year().max(1);
        let deficit = ratio(nation.deficit(), year);
        let debt = nation.debt_share();
        // Lenders let the rich owe more. A debt that grows as much as the country stays where it is.
        let goal = (900_000 - nation.notch * 25_000).max(350_000);
        let bearable = part(goal, (nation.progress + 8_000 + target).clamp(10_000, 90_000));
        let gap = deficit - bearable + (debt - goal) / 25;
        let mut change = (gap * 45 / 100).clamp(-10_000, 18_000);
        if nation.going[RECESSION] && nation.notch < 14 {
            // Cutting in a recession makes it worse.
            change = change.min(2_000) - 4_000;
        }
        let mut random = Random::new(seed, stream::BUDGET, id.0 | 1 << 30, day);
        if parliament && change > 5_000 && around.approval < 330_000 && random.chance(55, 100) {
            nation.confidence = (nation.confidence - 60_000).max(600_000);
            nation.since[BLOCKED] = 0;
            return Some(
                News::of(EventKind::BudgetBlocked, id)
                    .because(Because::Of(Topic::Mood))
                    .because(Because::Of(Topic::Government))
                    .about(Topic::Budget)
                    .with(EffectKind::Change, change)
                    .with(EffectKind::Share, around.approval),
            );
        }
        // Who believes in the market cuts more and charges less.
        let by_spending = if change > 0 { 300_000 + around.market * 5_000 } else { 750_000 - around.market * 4_000 };
        let cut = part(part(year, change), by_spending);
        let charged = part(year, change) - cut;
        let own: i64 = nation.areas.iter().sum();
        // The country grew, and so does what it asks for.
        let grown = part(own, nation.growth().clamp(-10_000, 50_000));
        let new = (own + grown - cut).clamp(own * 85 / 100, own * 112 / 100);
        let weights: [u64; Area::COUNT] = std::array::from_fn(|area| {
            (i128::from(nation.areas[area].max(1)) * i128::from(ONE + needs[area].clamp(-150_000, 150_000)) / 1000)
                .max(1) as u64
        });
        let areas = apportion(new.max(0) as u64, &weights);
        nation.areas_before = nation.areas;
        nation.areas = std::array::from_fn(|area| areas[area] as i64);
        let revenue = nation.revenue() * 12;
        let more = ratio(charged, revenue.max(1)).clamp(-80_000, 120_000);
        for tax in [Tax::Income, Tax::Profit, Tax::Consumption, Tax::Contributions, Tax::Other] {
            let rate = &mut nation.taxes[tax.index()];
            *rate = (*rate + part(*rate, more)).clamp(0, 650_000);
        }
        // Old people receive with the country, a little less when there is no money.
        nation.pension += part(nation.pension, (nation.growth() / 2).clamp(-5_000, 15_000) - change.max(0) / 3);
        Some(
            News::of(EventKind::BudgetApproved, id)
                .because(Because::Of(Topic::Budget))
                .because(Because::Of(Topic::Debt))
                .about(Topic::Budget)
                .with(EffectKind::Change, ratio(new - own, own.max(1)))
                .with(EffectKind::Taxes, ratio(charged, year))
                .with(EffectKind::Cents, new),
        )
    }

    /// What each sector produces in a month in each town of a country.
    pub fn outputs_of(&self, geography: &Geography, links: &Links, country: CountryId) -> Vec<[i64; Sector::COUNT]> {
        let towns = geography.municipalities_of(country);
        outputs(links, &self.nations[country.index()], &self.vigor[towns.clone()], towns)
    }

    /// Everything that must be true. Returns every fault, in words.
    pub fn verify(&self, geography: &Geography) -> Vec<String> {
        let mut faults = Vec::new();
        for id in geography.country_ids() {
            let nation = &self.nations[id.index()];
            if !nation.active {
                continue;
            }
            let name = &geography.country(id).name;
            if !nation.is_right() {
                faults.push(format!("{name}: the accounts do not close"));
            }
            for (locals, range, holder, debtor, what) in [
                (&self.regions, geography.regions_of(id), Holder::Regions, Debtor::Regions, "regions"),
                (&self.towns, geography.municipalities_of(id), Holder::Towns, Debtor::Towns, "towns"),
            ] {
                let cash: i64 = locals.cash[range.clone()].iter().sum();
                let debt: i64 = locals.debt[range].iter().sum();
                if cash != nation.book.cash(holder) || debt != nation.book.owed(debtor) {
                    faults.push(format!("{name}: the money of the {what} is not the one in the book"));
                }
            }
        }
        let abroad: i128 = self.nations.iter().map(|nation| i128::from(nation.book.abroad())).sum();
        if abroad != i128::from(self.created) {
            faults.push(format!("the countries together owe {} cents to nobody", abroad - i128::from(self.created)));
        }
        faults
    }

    pub fn fits(&self, geography: &Geography) -> bool {
        let towns = geography.municipalities.names.len();
        self.nations.len() == geography.countries.len()
            && self.currencies.len() == geography.currencies.len()
            && self.trade.strength.len() == geography.countries.len()
            && self.trade.terms.len() == geography.countries.len() * geography.countries.len()
            && self.trade.strength.iter().flatten().all(|&strength| (0..=1 << 41).contains(&strength))
            && self.trade.prices.iter().all(|price| (1..=100 * ONE).contains(price))
            && self.trade.changes.iter().all(|change| change.abs() <= 100 * ONE)
            && self.vigor.len() == towns
            && self.towns.fits(towns)
            && self.regions.fits(geography.regions.len())
            && self.nations.iter().all(Nation::fits)
            && self.currencies.iter().all(|currency| {
                currency.past.len() == 13
                    && currency.dollar > 0
                    && [currency.policy, currency.target, currency.requirement, currency.slide, currency.neutral]
                        .iter()
                        .all(|rate| rate.abs() <= 100 * ONE)
                    && currency.past.iter().all(|&past| past > 0)
                    && currency.home.is_none_or(|home| (home as usize) < geography.countries.len())
            })
            && self.verify(geography).is_empty()
    }
}

fn outputs(links: &Links, nation: &Nation, vigor: &[u16], towns: std::ops::Range<usize>) -> Vec<[i64; Sector::COUNT]> {
    let weights = links.weights_of(towns);
    let mut outputs = vec![[0; Sector::COUNT]; weights.len()];
    for sector in 0..Sector::COUNT {
        // The weights of a country can pass 40 bits, and the vigor has 12.
        let own: Vec<u64> = weights.iter().zip(vigor).map(|(w, &v)| (w[sector] >> 3) * u64::from(v)).collect();
        for (output, amount) in outputs.iter_mut().zip(apportion(nation.output[sector].max(0) as u64, &own)) {
            output[sector] = amount as i64;
        }
    }
    outputs
}

fn town_needs(geography: &Geography, country: CountryId) -> Vec<u64> {
    let towns = geography.municipalities_of(country);
    geography.facts.column(Field::Spending)[towns].iter().map(|&spent| spent.max(0) as u64).collect()
}

fn region_needs(geography: &Geography, country: CountryId) -> Vec<u64> {
    geography
        .regions_of(country)
        .map(|region| {
            let towns = geography.municipalities_of_region(sp_core::RegionId::from_index(region));
            geography.total(towns, Field::Spending).max(0) as u64
        })
        .collect()
}

/// How far from safe the debt of a country is, from 0 to 20.
fn safety(nation: &Nation, currency: &Currency, approval: i64) -> i64 {
    let each = nation.year() / 100 / nation.people.max(1);
    let owed = nation.debt_share() * 6 / ONE;
    let missing = (ratio(nation.deficit(), nation.year()) * 30 / ONE).clamp(-1, 4);
    let prices = (nation.inflation().max(0) * 18 / ONE).min(5);
    let burden = (ratio(nation.interest(), nation.revenue().max(1)) * 10 / ONE).clamp(0, 6);
    let trust = currency.credibility * 4 / ONE;
    let rich = (each.clamp(0, 56_000) / 8_000).min(7);
    let broken = if nation.since[DEFAULT] < 60 { 5 } else { 0 };
    let politics = i64::from(approval < 250_000);
    (7 + owed + missing + prices + burden - trust - rich + broken + politics).clamp(0, 19)
}

/// Prices of who is too dear rise less than the ones of the rest.
fn target_of(inflation: i64) -> i64 {
    (inflation / 2).clamp(0, 20_000)
}
