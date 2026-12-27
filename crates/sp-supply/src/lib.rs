//! From the field to the table. Each country has four chains of four links, each with an owner, a stock and a margin; a price is born of what they do, and
//! remembers why. Around them are the machine of the State, which may or may not deliver what the law says, and what lives outside of it.
//!
//! Prices are in millionths of the first day and shares in thousandths. Nothing here is a coin thrown to surprise: the draws are harvests and roads.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventId, EventKind, News, ONE, Topic, codec, scale, toward};
use sp_economy::sector::{Product, Sector, Tax};
use sp_government::act::Me;
use sp_government::{Governments, Refusal, Scene};

/// What a family cannot go without.
pub const CHAINS: [&str; 4] = ["bread", "meat", "fuel", "medicine"];
/// Field, mill, maker and shop.
pub const LINKS: usize = 4;
const MONTHS: usize = 36;

pub mod owner {
    pub const FAMILY: u8 = 0;
    pub const FUND: u8 = 1;
    pub const STATE: u8 = 2;
    pub const COOPERATIVE: u8 = 3;
    pub const FOREIGN: u8 = 4;
    pub const COUNT: u8 = 5;
}

/// Why a price moved.
pub mod cause {
    pub const HARVEST: u8 = 0;
    pub const WORLD: u8 = 1;
    pub const CURRENCY: u8 = 2;
    pub const TRANSPORT: u8 = 3;
    pub const WAGES: u8 = 4;
    pub const TAX: u8 = 5;
    /// Who stands in the middle and has nobody to compete with.
    pub const MIDDLEMAN: u8 = 6;
    /// What gangs charge on the road.
    pub const TOLL: u8 = 7;
    pub const MEASURE: u8 = 8;
    pub const COUNT: u8 = 9;
}

/// What a government can do with a chain.
pub mod measure {
    /// Sells what the State has stored.
    pub const RELEASE: u8 = 0;
    pub const CUT_TAX: u8 = 1;
    pub const SUBSIDY: u8 = 2;
    /// Lets it come from abroad without tariff.
    pub const IMPORT: u8 = 3;
    /// Forbids to charge more. It works until the shelf is empty.
    pub const FREEZE: u8 = 4;
    /// Breaks up who has the middle.
    pub const COMPETITION: u8 = 5;
    pub const COUNT: u8 = 6;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub owner: u8,
    /// What it keeps of each sale, in thousandths.
    pub margin: i16,
    /// How much of the market is in few hands, out of 100.
    pub power: i16,
}

codec!(Link { owner, margin, power });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub links: [Link; LINKS],
    pub price: i64,
    /// Days the country can go on with what is stored.
    pub stock: i64,
    /// Out of 100: how many go home without it.
    pub shortage: i64,
    /// What pushed the price last month, in thousandths, the strongest first.
    pub causes: Vec<(u8, i16)>,
    /// The last months of the price, in hundredths of the first day.
    pub past: Vec<u16>,
    /// The event that began what is missing.
    pub since: Option<EventId>,
}

codec!(Chain { links, price, stock, shortage, causes, past, since });

/// A country behind the counter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub chains: Vec<Chain>,
    /// How much of what the law says happens on the street, in thousandths.
    pub capacity: i64,
    /// How the ones who work for the State feel, and how afraid they are of losing their place.
    pub morale: i64,
    pub fear: i64,
    /// What is sold without paying tax, and how many work outside of the law.
    pub evasion: i64,
    pub informal: i64,
    /// How much of the country obeys somebody who was not elected.
    pub shadow: i64,
    /// Money each chain has for politics, against the first day in thousandths.
    pub purses: Vec<i64>,
    /// What the country chose to be good at, and how many months ago.
    pub bet: Option<(u8, u16)>,
}

codec!(Table { chains, capacity, morale, fear, evasion, informal, shadow, purses, bet });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub country: CountryId,
    pub chain: u8,
    pub how: u8,
    pub months: u8,
}

codec!(Measure { country, chain, how, months });

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Supply {
    pub tables: Vec<Table>,
    pub measures: Vec<Measure>,
}

codec!(Supply { tables, measures });

/// What the player does about it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "supply", rename_all = "camelCase", deny_unknown_fields)]
pub enum Order {
    Measure {
        chain: u8,
        how: u8,
    },
    /// 0 changes everybody for people of the party, 1 pays better, 2 trains and 3 protects who says no.
    Staff {
        how: u8,
    },
    /// Goes after who does not pay.
    Inspect,
    /// 0 with the police, 1 with schools and light, 2 with a conversation.
    Shadow {
        how: u8,
    },
    /// A link of a chain changes hands: 0 is sold, 1 is bought by the State, 2 gets a friend as its head and 3 keeps its price down by order.
    Own {
        chain: u8,
        link: u8,
        how: u8,
    },
    /// What the country will be good at in twenty years.
    Bet {
        area: u8,
    },
}

/// What a country can choose to be good at: the product of the world it will sell more of.
pub const BETS: [Product; 5] = [Product::Food, Product::Fuel, Product::Ore, Product::Goods, Product::Services];

/// The product of the world inside each chain.
const INSIDE: [Product; 4] = [Product::Food, Product::Food, Product::Fuel, Product::Goods];

impl Supply {
    /// The first day of every country, from how it is and not from a guess that is the same for all.
    fn begin(&mut self, governments: &Governments, scene: &Scene<'_>) {
        let _ = governments;
        self.tables = scene
            .geography
            .country_ids()
            .map(|country| {
                let nation = &scene.economy.nations[country.index()];
                let mut random = scene.random(stream::SUPPLY, country.0);
                let towns = scene.geography.municipalities_of(country);
                let many = towns.len().max(1) as i64;
                let order = towns.map(|town| i64::from(scene.society.towns[town].development)).sum::<i64>() / many;
                let capacity = (order * 9 / 10 + 40).clamp(120, 960);
                let chains = (0..CHAINS.len())
                    .map(|chain| {
                        let mut links = [Link::default(); LINKS];
                        for (at, link) in links.iter_mut().enumerate() {
                            // The field is of many, and the middle is of few.
                            let power =
                                [18, 62, 44, 26][at] + random.below(26) as i16 - 13 + if chain >= 2 { 14 } else { 0 };
                            let owner = if chain == 2 && at < 2 && random.chance(1, 2) {
                                owner::STATE
                            } else {
                                random.below(u32::from(owner::COUNT)) as u8
                            };
                            *link = Link { owner, margin: 40 + power * 2, power };
                        }
                        Chain {
                            links,
                            price: ONE,
                            stock: 40 + i64::from(random.below(40)),
                            shortage: 0,
                            causes: Vec::new(),
                            past: vec![100],
                            since: None,
                        }
                    })
                    .collect();
                Table {
                    chains,
                    capacity,
                    morale: 560,
                    fear: 200,
                    evasion: (480 - capacity * 4 / 10).clamp(60, 460),
                    informal: (700 - capacity * 6 / 10).clamp(70, 640),
                    shadow: (380 - capacity * 4 / 10 + scale(nation.usual_idle, 1_000, ONE)).clamp(10, 420),
                    purses: vec![1_000; CHAINS.len()],
                    bet: None,
                }
            })
            .collect();
    }

    /// A month from the field to the table, in every country.
    pub fn month(&mut self, governments: &mut Governments, scene: &mut Scene<'_>) {
        if self.tables.len() != scene.geography.countries.len() {
            self.begin(governments, scene);
        }
        for measure in &mut self.measures {
            measure.months = measure.months.saturating_sub(1);
        }
        self.measures.retain(|measure| measure.months > 0);
        for country in scene.geography.country_ids() {
            if scene.economy.nations[country.index()].active {
                self.machine(scene, country);
                self.live(governments, scene, country);
            }
        }
    }

    fn has(&self, country: CountryId, chain: usize, how: u8) -> bool {
        self.measures.iter().any(|one| one.country == country && usize::from(one.chain) == chain && one.how == how)
    }

    /// The people who work for the State, what escapes them and who takes their place.
    fn machine(&mut self, scene: &Scene<'_>, country: CountryId) {
        let nation = &scene.economy.nations[country.index()];
        let regions = scene.geography.regions_of(country);
        let gangs = regions.clone().map(|region| i64::from(scene.society.gangs[region])).sum::<i64>()
            / regions.len().max(1) as i64;
        let paid = scale(nation.public_wages, 1_000, nation.wages.max(1));
        let burden = scale(nation.taxes.iter().sum::<i64>(), 1_000, ONE);
        let idle = nation.past_idle.last().map_or(0, |&idle| scale(idle, 1_000, ONE));
        let table = &mut self.tables[country.index()];
        table.morale = toward(table.morale, (560 + (paid - 1_000) / 3 - table.fear / 5).clamp(80, 940), 14);
        table.fear = toward(table.fear, 160, 30);
        // A machine that is tired and afraid still signs, and nothing arrives.
        let goal = (table.capacity + (table.morale - 520) / 10 - table.fear / 40).clamp(60, 980);
        table.capacity = toward(table.capacity, goal, 24);
        table.evasion = toward(table.evasion, (430 - table.capacity * 4 / 10 + burden / 14).clamp(30, 700), 30);
        table.informal =
            toward(table.informal, (600 - table.capacity * 6 / 10 + idle + burden / 16).clamp(40, 850), 40);
        table.shadow =
            toward(table.shadow, (260 - table.capacity * 3 / 10 + (gangs - 900) / 4 + idle).clamp(5, 900), 36);
    }

    fn live(&mut self, governments: &mut Governments, scene: &mut Scene<'_>, country: CountryId) {
        let nation = &scene.economy.nations[country.index()];
        let mut random = scene.random(stream::SUPPLY, country.0 | 1 << 24);
        let trade = &scene.economy.trade;
        let level = nation.level.max(1);
        let money = scale(nation.worth, 1_000, ONE).clamp(1, 1_000_000);
        let fuel = self.tables[country.index()].chains[2].price;
        let (drought, taxed) = (i64::from(nation.drought > 0), nation.taxes[Tax::Consumption as usize]);
        // When few look for work, who hires pays more, and it arrives at the counter.
        let idle = nation.past_idle.last().copied().unwrap_or(nation.usual_idle);
        let wages = scale(nation.usual_idle - idle, 6_000, ONE).clamp(-120, 260);
        let shadow = self.tables[country.index()].shadow;
        let bought: Vec<i64> = INSIDE
            .iter()
            .map(|&product| {
                let (from, own) = (nation.imports[product as usize], nation.output[Sector::of(product) as usize]);
                scale(from, 1_000, (from + own).max(1))
            })
            .collect();
        let mut news = Vec::new();
        for chain in 0..CHAINS.len() {
            let product = INSIDE[chain] as usize;
            let [release, cut, subsidy, import, freeze, competition] =
                std::array::from_fn(|how| self.has(country, chain, how as u8));
            let one = &mut self.tables[country.index()].chains[chain];
            let farm = chain < 2;
            let scarce = i64::from(trade.scarce[usize::from(chain == 2)] > 0 && chain < 3);
            let harvest = if farm { drought * 130 + i64::from(random.below(70)) - 35 } else { 0 };
            let world = scale(trade.prices[product], 1_000, ONE) - 1_000;
            let middle = one.links.iter().map(|link| i64::from(link.margin)).sum::<i64>() - 560;
            let mut causes = [
                (cause::HARVEST, harvest),
                (cause::WORLD, world * bought[chain] / 1_400 + scarce * 90),
                (cause::CURRENCY, (1_000 - money).clamp(-400, 900) * bought[chain] / 1_600),
                (cause::TRANSPORT, if chain == 2 { 0 } else { (scale(fuel, 1_000, ONE) - 1_000) / 5 }),
                (cause::WAGES, wages),
                (cause::TAX, if cut { -scale(taxed, 700, ONE) } else { 0 }),
                (cause::MIDDLEMAN, middle / 3),
                (cause::TOLL, (shadow - 180).max(0) / 9),
                (
                    cause::MEASURE,
                    i64::from(subsidy) * -120 + i64::from(import) * -bought[chain] / 12 + i64::from(release) * -70,
                ),
            ];
            let real = 1_000 + causes.iter().map(|(_, by)| by).sum::<i64>();
            let goal = scale(level, real.clamp(350, 4_000), 1_000);
            // What cannot cost more is sold somewhere else, and the shelf is empty.
            let next = if freeze { one.price.min(goal) } else { toward(one.price, goal, 3) };
            let held = scale((goal - next).max(0), 1_000, goal.max(1));
            one.price = next.clamp(ONE / 20, ONE * 1_000_000);
            let arrives = 30 - drought * i64::from(farm) * 5 - scarce * bought[chain] / 90 - held / 14
                + i64::from(import) * 3
                + i64::from(release) * 9;
            one.stock = (one.stock + arrives - 29 + i64::from(random.below(3)) - 1).clamp(0, 120);
            one.shortage = toward(one.shortage, (100 - one.stock * 6).clamp(0, 100), 3);
            for link in &mut one.links {
                let free = i16::from(competition) * 5;
                link.power = (link.power + i16::from(random.chance(1, 5)) - free).clamp(5, 96);
                link.margin = toward(i64::from(link.margin), i64::from(40 + link.power * 2), 10) as i16;
            }
            causes.sort_by_key(|(code, by)| (std::cmp::Reverse(by.abs()), *code));
            one.causes = causes
                .iter()
                .filter(|(_, by)| by.abs() >= 8)
                .take(5)
                .map(|&(code, by)| (code, by.clamp(-3_000, 3_000) as i16))
                .collect();
            one.past.push((scale(one.price, 100, level)).clamp(0, 60_000) as u16);
            if one.past.len() > MONTHS {
                one.past.remove(0);
            }
            if one.since.is_none() && one.shortage >= 34 {
                news.push((chain, true));
            } else if one.since.is_some() && one.shortage < 12 {
                news.push((chain, false));
            }
            // A chain that profits more has more to give to who writes the laws.
            let profit: i64 = one.links.iter().map(|link| i64::from(link.margin)).sum::<i64>() * 1_000 / 640;
            let purse = &mut self.tables[country.index()].purses[chain];
            *purse = toward(*purse, profit, 18);
        }
        for (chain, begins) in news {
            let kind = if begins { EventKind::ShortageBegan } else { EventKind::ShortageEnded };
            let since = self.tables[country.index()].chains[chain].since;
            let why =
                since.map_or_else(|| Because::Event(scene.memory.of(Some(country), Topic::Prices)), Because::Event);
            let event = scene.write(News::of(kind, country).because(why).with(EffectKind::Choice, chain as i64));
            self.tables[country.index()].chains[chain].since = begins.then_some(event);
        }
        // People forgive a crisis on the news sooner than an empty shelf.
        let table = &self.tables[country.index()];
        let missing: i64 = table.chains.iter().map(|chain| chain.shortage).sum::<i64>() / 14;
        if missing > 0 {
            for said in &mut governments.nations[country.index()].said {
                *said = (*said - missing).clamp(-1_000, 1_000);
            }
        }
        if let Some((area, months)) = &mut self.tables[country.index()].bet {
            *months = months.saturating_add(1);
            // For five years it only costs. After that the world begins to buy.
            if *months > 60 {
                let product = BETS[usize::from(*area)] as usize;
                let strength = &mut scene.economy.trade.strength[country.index()][product];
                *strength = (*strength + *strength / 260 + 1).min(1 << 39);
            }
        }
    }

    /// Does something about it. A town and a state do the same as a country, with the arm they have.
    pub fn act(
        &mut self,
        governments: &mut Governments,
        scene: &mut Scene<'_>,
        order: &Order,
    ) -> Result<EventId, Refusal> {
        let me = governments.me.clone().ok_or(Refusal::NoOffice)?;
        if !me.governs(scene.rules) {
            return Err(Refusal::NotYourPower);
        }
        let country = me.country(scene.geography);
        let nation = matches!(me.place, sp_core::Place::Country(_));
        let arm = match me.place {
            sp_core::Place::Country(_) => 12,
            sp_core::Place::Region(_) => 4,
            _ => 2,
        };
        if self.tables.len() != scene.geography.countries.len() {
            self.begin(governments, scene);
        }
        let (cost, amount) = match *order {
            Order::Measure { chain, how } => {
                if usize::from(chain) >= CHAINS.len() || how >= measure::COUNT {
                    return Err(Refusal::OutOfLimits);
                }
                if !nation {
                    return Err(Refusal::OtherLevel);
                }
                if self.has(country, usize::from(chain), how) {
                    return Err(Refusal::Already);
                }
                ([4, 6, 8, 5, 3, 12][usize::from(how)], i64::from(how) + i64::from(chain) * 10)
            }
            Order::Staff { how } if how < 4 => ([4, 9, 7, 5][usize::from(how)], 100 + i64::from(how)),
            Order::Inspect => (6, 110),
            Order::Shadow { how } if how < 3 => ([9, 10, 3][usize::from(how)], 120 + i64::from(how)),
            Order::Own { chain, link, how } => {
                if usize::from(chain) >= CHAINS.len() || usize::from(link) >= LINKS || how > 3 {
                    return Err(Refusal::OutOfLimits);
                }
                if !nation {
                    return Err(Refusal::OtherLevel);
                }
                // What is not of the State cannot be sold by it, and what already is cannot be bought.
                let state = self.tables[country.index()].chains[usize::from(chain)].links[usize::from(link)].owner
                    == owner::STATE;
                if state == (how == 1) {
                    return Err(if state { Refusal::Already } else { Refusal::Gone });
                }
                ([12, 14, 3, 2][usize::from(how)], 200 + i64::from(how) + i64::from(link) * 10 + i64::from(chain) * 100)
            }
            Order::Bet { area } if usize::from(area) < BETS.len() => {
                if !nation {
                    return Err(Refusal::OtherLevel);
                }
                if self.tables[country.index()].bet.is_some_and(|(now, _)| now == area) {
                    return Err(Refusal::Already);
                }
                (14, 130 + i64::from(area))
            }
            _ => return Err(Refusal::OutOfLimits),
        };
        spend(governments, cost)?;
        self.change(governments, country, order, arm);
        Ok(decided(scene, &me, country, amount))
    }

    fn change(&mut self, governments: &mut Governments, country: CountryId, order: &Order, arm: i64) {
        let table = &mut self.tables[country.index()];
        let mut glad = 0;
        match *order {
            Order::Measure { chain, how } => {
                let months = [3, 12, 12, 9, 6, 10][usize::from(how)];
                self.measures.push(Measure { country, chain, how, months });
                glad = if how == measure::FREEZE { 14 } else { 5 };
            }
            // Friends in every desk obey at once and know nothing.
            Order::Staff { how: 0 } => {
                table.fear = (table.fear + 26 * arm).min(1_000);
                table.capacity = (table.capacity - 9 * arm).max(60);
                table.morale = (table.morale - 10 * arm).max(0);
            }
            Order::Staff { how: 1 } => table.morale = (table.morale + 12 * arm).min(1_000),
            Order::Staff { how: 2 } => table.capacity = (table.capacity + 3 * arm).min(980),
            Order::Staff { .. } => {
                table.fear = (table.fear - 14 * arm).max(0);
                table.morale = (table.morale + 5 * arm).min(1_000);
            }
            Order::Inspect => {
                table.evasion = (table.evasion - table.capacity * arm / 160).max(20);
                table.informal = (table.informal + arm).min(850);
                glad = -3;
            }
            Order::Shadow { how: 0 } => table.shadow = (table.shadow - 7 * arm).max(0),
            Order::Shadow { how: 1 } => {
                table.shadow = (table.shadow - 4 * arm).max(0);
                glad = 6;
            }
            Order::Shadow { .. } => {
                // Quiet today, and somebody else's town tomorrow.
                table.shadow = (table.shadow + 5 * arm).min(1_000);
                glad = 8;
            }
            Order::Own { chain, link, how } => {
                let one = &mut table.chains[usize::from(chain)].links[usize::from(link)];
                match how {
                    // It pays well today, and whoever buys wants it back.
                    0 => {
                        one.owner = if one.power > 60 { owner::FUND } else { owner::FOREIGN };
                        one.power = (one.power + 12).min(96);
                        glad = -6;
                    }
                    1 => {
                        one.owner = owner::STATE;
                        one.power = (one.power - 18).max(5);
                        glad = 5;
                    }
                    // A friend at the top opens doors and closes books.
                    2 => {
                        one.margin += 45;
                        table.capacity = (table.capacity - 12).max(60);
                    }
                    _ => {
                        one.margin = (one.margin - 70).max(-40);
                        glad = 7;
                    }
                }
            }
            Order::Bet { area } => table.bet = Some((area, 0)),
        }
        for said in &mut governments.nations[country.index()].said {
            *said = (*said + glad * arm / 12).clamp(-1_000, 1_000);
        }
    }

    pub fn fits(&self, countries: usize, next: EventId) -> bool {
        let share = |value: i64| (0..=1_000).contains(&value);
        let fits = |chain: &Chain| {
            chain.price > 0
                && (0..=120).contains(&chain.stock)
                && (0..=100).contains(&chain.shortage)
                && chain.causes.len() <= 9
                && chain.causes.iter().all(|(code, _)| *code < cause::COUNT)
                && chain.past.len() <= MONTHS
                && chain.since.is_none_or(|event| event < next)
                && chain.links.iter().all(|link| link.owner < owner::COUNT && (0..=100).contains(&link.power))
        };
        (self.tables.is_empty() || self.tables.len() == countries)
            && self.tables.iter().all(|table| {
                table.chains.len() == CHAINS.len()
                    && table.chains.iter().all(fits)
                    && table.purses.len() == CHAINS.len()
                    && [table.capacity, table.morale, table.fear, table.evasion, table.informal, table.shadow]
                        .into_iter()
                        .all(share)
                    && table.bet.is_none_or(|(area, _)| usize::from(area) < BETS.len())
            })
            && self.measures.len() <= countries * 24
            && self.measures.iter().all(|one| {
                one.country.index() < countries && usize::from(one.chain) < CHAINS.len() && one.how < measure::COUNT
            })
    }
}

fn spend(governments: &mut Governments, points: i64) -> Result<(), Refusal> {
    let me = governments.me.as_mut().ok_or(Refusal::NoOffice)?;
    if me.capital < points * 1_000 {
        return Err(Refusal::NoCapital);
    }
    me.capital -= points * 1_000;
    Ok(())
}

fn decided(scene: &mut Scene<'_>, me: &Me, country: CountryId, amount: i64) -> EventId {
    let cause = scene.memory.of(Some(country), Topic::Prices);
    let mut news = News::of(EventKind::SupplyDecided, country)
        .because(Because::Event(cause))
        .person(me.person)
        .with(EffectKind::Choice, amount);
    news.place = me.place;
    scene.write(news)
}
