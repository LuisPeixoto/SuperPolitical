//! A free world (MOD-03): the player changes countries, people, the economy and what happens. The rules go on by themselves after each change, and the
//! accounts still close: money that appears is written down as made by the player.

use serde::{Deserialize, Serialize};
use sp_core::random::stream;
use sp_core::{
    Because, CountryId, EffectKind, EventId, EventKind, News, ONE, PersonId, Place, RegionId, Topic, part, scale,
};
use sp_economy::Product;
use sp_geopolitics::conflicts::kind;
use sp_geopolitics::state::regime;
use sp_government::Refusal;
use sp_government::law;

use crate::World;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "camelCase", deny_unknown_fields)]
pub enum Tool {
    /// What the country makes, in percent of today.
    Product {
        country: u32,
        percent: i64,
    },
    /// Prices in a year, in tenths of a percent.
    Inflation {
        country: u32,
        value: i64,
    },
    /// People without work, in tenths of a percent.
    Idle {
        country: u32,
        value: i64,
    },
    /// Months of drought. None ends it.
    Water {
        country: u32,
        dry: u8,
    },
    /// Who approves the government, in tenths of a percent.
    Approval {
        country: u32,
        value: i64,
    },
    Forces {
        country: u32,
        people: i64,
    },
    /// 0 votes, 1 no vote and 2 a junta.
    Regime {
        country: u32,
        regime: u8,
    },
    Bloc {
        country: u32,
        bloc: u8,
        joins: bool,
    },
    /// Who governs: the leader of a party, or somebody nobody knows.
    Leader {
        country: u32,
        person: Option<u32>,
    },
    /// Another government over a region.
    Border {
        region: u32,
        country: u32,
    },
    /// 0 ends their life, and 1 takes their office.
    Person {
        person: u32,
        how: u8,
    },
    /// The price of a product in the world, in percent of the first day.
    Price {
        product: u8,
        percent: i64,
    },
    /// 0 a drought, 1 an epidemic and 2 an earthquake.
    Disaster {
        country: u32,
        kind: u8,
    },
    /// Two countries begin to fight. The same one twice is a war at home.
    War {
        one: u32,
        other: u32,
    },
    Peace {
        conflict: u32,
    },
    /// Everybody of a country begins to produce more, in tenths of a percent.
    Discovery {
        country: u32,
        percent: i64,
    },
    /// Puts a law in force without asking anybody.
    Law {
        country: u32,
        law: u16,
        values: Vec<i64>,
    },
    /// The interest of the central bank, in hundredths of a percent.
    Rate {
        country: u32,
        value: i64,
    },
    /// What the state spends in an area, in percent of today.
    Spending {
        country: u32,
        area: u8,
        percent: i64,
    },
    /// Workers of the whole country stop.
    Strike {
        country: u32,
    },
    /// Money for the treasury, in millions of dollars.
    Money {
        country: u32,
        millions: i64,
    },
}

impl Tool {
    /// Its number, for the record.
    fn number(&self) -> i64 {
        match self {
            Self::Product { .. } => 0,
            Self::Inflation { .. } => 1,
            Self::Idle { .. } => 2,
            Self::Water { .. } => 3,
            Self::Approval { .. } => 4,
            Self::Forces { .. } => 5,
            Self::Regime { .. } => 6,
            Self::Bloc { .. } => 7,
            Self::Leader { .. } => 8,
            Self::Border { .. } => 9,
            Self::Person { .. } => 10,
            Self::Price { .. } => 11,
            Self::Disaster { .. } => 12,
            Self::War { .. } => 13,
            Self::Peace { .. } => 14,
            Self::Discovery { .. } => 15,
            Self::Law { .. } => 16,
            Self::Money { .. } => 17,
            Self::Rate { .. } => 18,
            Self::Spending { .. } => 19,
            Self::Strike { .. } => 20,
        }
    }
}

/// Applies a change. Everything is checked before anything is touched.
pub(crate) fn apply(world: &mut World, tool: &Tool) -> Result<EventId, Refusal> {
    let countries = world.geography().countries.len();
    let active = |world: &World, id: u32| {
        let country = CountryId(id);
        (country.index() < countries && world.state().economy.nations[country.index()].active)
            .then_some(country)
            .ok_or(Refusal::Gone)
    };
    let between = |value: i64, least: i64, most: i64| {
        (least..=most).contains(&value).then_some(value).ok_or(Refusal::OutOfLimits)
    };
    // The event comes first, so that what follows has it as its cause.
    let tell = |world: &mut World, country: CountryId, topics: &[Topic]| {
        let number = tool.number();
        world.with_lives(|_, _, _, scene| {
            let mut news = News::of(EventKind::WorldEdited, country)
                .because(Because::Of(Topic::Government))
                .with(EffectKind::Tool, number);
            news.about = topics.to_vec();
            scene.write(news)
        })
    };
    match *tool {
        Tool::Product { country, percent } => {
            let id = active(world, country)?;
            let percent = between(percent, 20, 500)?;
            let event = tell(world, id, &[Topic::Production]);
            world.with_lives(|_, _, _, scene| {
                let nation = &mut scene.economy.nations[id.index()];
                nation.capacity = (nation.capacity / 100 * percent).max(1);
                nation.capital = (nation.capital / 100 * percent).max(1);
            });
            Ok(event)
        }
        Tool::Inflation { country, value } => {
            let id = active(world, country)?;
            let value = between(value, -50, 3_000)?;
            let event = tell(world, id, &[Topic::Prices]);
            world.with_lives(|_, _, _, scene| {
                let nation = &mut scene.economy.nations[id.index()];
                (nation.pace, nation.expected) = (value * 1000, value * 1000);
            });
            Ok(event)
        }
        Tool::Idle { country, value } => {
            let id = active(world, country)?;
            let value = between(value, 5, 600)?;
            let event = tell(world, id, &[Topic::Jobs]);
            world.with_lives(|_, _, _, scene| {
                let nation = &mut scene.economy.nations[id.index()];
                nation.employed = part(nation.force, ONE - value * 1000).max(1);
                nation.usual_idle = (nation.usual_idle + value * 1000) / 2;
            });
            Ok(event)
        }
        Tool::Water { country, dry } => {
            let id = active(world, country)?;
            between(dry.into(), 0, 60)?;
            let event = tell(world, id, &[Topic::Nature]);
            world.with_affairs(|affairs, _, scene| {
                scene.economy.nations[id.index()].drought = dry;
                affairs.postures[id.index()].energy.water = if dry > 0 { 260 } else { 720 };
            });
            Ok(event)
        }
        Tool::Approval { country, value } => {
            let id = active(world, country)?;
            let value = between(value, 20, 950)?;
            let event = tell(world, id, &[Topic::Mood]);
            world.with_lives(|_, _, governments, scene| {
                let climate = &mut scene.society.climates[id.index()];
                let more = (value * 1000 - climate.approval) / 4_000;
                climate.approval = value * 1000;
                climate.mood = climate.mood.map(|mood| (mood + more * 2).clamp(20, 980));
                governments.nations[id.index()].said = [more.clamp(-150, 150); sp_government::rules::CROWDS];
            });
            Ok(event)
        }
        Tool::Forces { country, people } => {
            let id = active(world, country)?;
            let most = world.state().economy.nations[id.index()].people / 10;
            let people = between(people, 0, most.max(1))?;
            let event = tell(world, id, &[Topic::War]);
            world.with_affairs(|affairs, _, _| {
                let forces = &mut affairs.postures[id.index()].forces;
                let all = forces.all().max(1);
                forces.active =
                    if forces.all() == 0 { [people, 0, 0] } else { forces.active.map(|own| scale(own, people, all)) };
            });
            Ok(event)
        }
        Tool::Regime { country, regime: wanted } => {
            let id = active(world, country)?;
            between(wanted.into(), 0, 2)?;
            let votes = world.geography().country(id).offices.head.vote.is_some()
                || world.geography().country(id).offices.legislature.vote.is_some();
            if wanted == regime::VOTES && !votes {
                return Err(Refusal::NotNow);
            }
            if world.state().affairs.postures[id.index()].regime == wanted {
                return Err(Refusal::Already);
            }
            let event = tell(world, id, &[Topic::Government]);
            world.with_affairs(|affairs, governments, scene| {
                affairs.change_regime(scene, governments, id, wanted, event);
                if wanted == regime::JUNTA {
                    affairs.postures[id.index()].until = Some(scene.day.plus_years(5));
                }
            });
            if wanted == regime::JUNTA {
                world.replace_head(id, None, event);
            }
            Ok(event)
        }
        Tool::Bloc { country, bloc, joins } => {
            let id = active(world, country)?;
            let known = world.state().affairs.bloc(bloc).ok_or(Refusal::Gone)?;
            if known.members.binary_search(&id).is_ok() == joins {
                return Err(Refusal::Already);
            }
            let event = tell(world, id, &[Topic::Diplomacy]);
            world.with_affairs(|affairs, _, scene| affairs.move_member(scene, bloc, id, joins));
            Ok(event)
        }
        Tool::Leader { country, person } => {
            let id = active(world, country)?;
            let person = person.map(PersonId);
            if let Some(person) = person {
                let leads = world.state().governments.nations[id.index()]
                    .parliament
                    .parties
                    .iter()
                    .any(|party| party.leader == Some(person));
                let free = world.state().offices.post(world.geography(), person).is_none();
                if !leads || !free || !world.state().people.is_alive(person) {
                    return Err(Refusal::Gone);
                }
            }
            let event = tell(world, id, &[Topic::Government]);
            world.replace_head(id, person, event);
            Ok(event)
        }
        Tool::Border { region, country } => {
            let by = active(world, country)?;
            if region as usize >= world.geography().regions.len() {
                return Err(Refusal::Gone);
            }
            let now = world.state().affairs.control(region as usize).and_then(|control| control.by);
            if now.unwrap_or(world.geography().regions[region as usize].country) == by {
                return Err(Refusal::Already);
            }
            let event = tell(world, by, &[Topic::Diplomacy]);
            world.with_affairs(|affairs, governments, scene| {
                let briefs = affairs.briefs(&scene.view(), governments);
                affairs.take_region(scene, &briefs, region, Some(by), String::new(), event);
            });
            Ok(event)
        }
        Tool::Person { person, how } => {
            let person = PersonId(person);
            between(how.into(), 0, 1)?;
            if person.index() >= world.state().people.count() || !world.state().people.is_alive(person) {
                return Err(Refusal::Gone);
            }
            let post = world.state().offices.post(world.geography(), person);
            if how == 1 && post.is_none() {
                return Err(Refusal::Gone);
            }
            let country = world.state().people.country(person);
            let event = tell(world, country, &[Topic::Government]);
            world.remove_person(person, how == 0, post, event);
            Ok(event)
        }
        Tool::Price { product, percent } => {
            let percent = between(percent, 20, 500)?;
            if usize::from(product) >= Product::COUNT {
                return Err(Refusal::Gone);
            }
            let first = (0..countries).find(|&at| world.state().economy.nations[at].active).ok_or(Refusal::Gone)?;
            let event = tell(world, CountryId(first as u32), &[Topic::Trade]);
            world.with_lives(|_, _, _, scene| scene.economy.trade.prices[usize::from(product)] = percent * ONE / 100);
            Ok(event)
        }
        Tool::Disaster { country, kind: what } => {
            let id = active(world, country)?;
            between(what.into(), 0, 2)?;
            let event = tell(world, id, &[Topic::Nature, Topic::Health]);
            world.with_affairs(|affairs, _, scene| match what {
                0 => scene.economy.nations[id.index()].drought = 12,
                1 => {
                    let climate = &mut scene.society.climates[id.index()];
                    (climate.epidemic, climate.severity) = (climate.epidemic.max(9), climate.severity.max(420));
                }
                _ => {
                    // The largest region falls, and is built again in some years.
                    let mut random = scene.random(stream::SANDBOX, id.0);
                    let regions: Vec<usize> = scene
                        .geography
                        .regions_of(id)
                        .filter(|&region| {
                            scene
                                .population
                                .of_towns(scene.geography.municipalities_of_region(RegionId::from_index(region)))
                                > 0
                        })
                        .collect();
                    let Some(&region) = random.pick(&regions) else { return };
                    let towns = scene.geography.municipalities_of_region(RegionId::from_index(region));
                    let people = scene.population.of_towns(towns.clone());
                    scene.population.lose(id, towns, people / 900);
                    let nation = &mut scene.economy.nations[id.index()];
                    let here = scale(nation.capacity, people as i64, nation.people.max(1)) / 5;
                    nation.capacity = (nation.capacity - here).max(1);
                    affairs.postures[id.index()].ruined += here;
                }
            });
            Ok(event)
        }
        Tool::War { one, other } => {
            let (one, other) = (active(world, one)?, active(world, other)?);
            let event = tell(world, one, &[Topic::Diplomacy, Topic::War]);
            world.with_affairs(|affairs, governments, scene| {
                let briefs = affairs.briefs(&scene.view(), governments);
                let inside = one == other;
                let because = [Because::Event(event)];
                let number = affairs.open_dispute(scene, if inside { 8 } else { 6 }, [one, other], None, 880, &because);
                if let Some(at) = affairs.disputes.iter().position(|dispute| dispute.number == number) {
                    let (what, sides) = if inside {
                        (kind::CIVIL_WAR, [Some(one), None])
                    } else {
                        (kind::WAR, [Some(one), Some(other)])
                    };
                    affairs.begin_conflict(scene, &briefs, at, what, sides);
                }
            });
            Ok(event)
        }
        Tool::Peace { conflict } => {
            let at = world
                .state()
                .affairs
                .conflicts
                .iter()
                .position(|one| one.number == conflict && one.is_open())
                .ok_or(Refusal::Gone)?;
            let place = world.state().affairs.conflicts[at].place;
            let event = tell(world, place, &[Topic::Diplomacy]);
            world.with_affairs(|affairs, governments, scene| {
                let briefs = affairs.briefs(&scene.view(), governments);
                affairs.end_conflict(scene, governments, &briefs, at, sp_geopolitics::state::outcome::PEACE);
            });
            Ok(event)
        }
        Tool::Discovery { country, percent } => {
            let id = active(world, country)?;
            let percent = between(percent, 1, 500)?;
            let event = tell(world, id, &[Topic::Production]);
            world.with_lives(|_, _, _, scene| {
                let nation = &mut scene.economy.nations[id.index()];
                nation.capacity += part(nation.capacity, percent * 1000);
                nation.productivity += part(nation.productivity, percent * 1000);
            });
            Ok(event)
        }
        Tool::Law { country, law: number, ref values } => {
            let id = active(world, country)?;
            let rules = sp_government::rules();
            let law = rules.law(number).filter(|law| law.level == sp_government::Level::Nation).ok_or(Refusal::Gone)?;
            let values = law::check(law, values).map_err(|_| Refusal::OutOfLimits)?;
            let event = tell(world, id, &[Topic::Laws]);
            world.with_lives(|_, _, governments, scene| {
                let government = &mut governments.nations[id.index()];
                let before = government.values(law);
                government.laws.retain(|line| line.law != number);
                government.laws.push(law::InForce {
                    law: number,
                    kind: law.kinds.first().copied().unwrap_or(1),
                    values,
                    before,
                    felt: 0,
                    since: scene.day,
                    until: None,
                    party: None,
                    event,
                });
            });
            Ok(event)
        }
        Tool::Rate { country, value } => {
            let id = active(world, country)?;
            let value = between(value, 0, 20_000)?;
            let event = tell(world, id, &[Topic::Interest]);
            let at = usize::from(world.geography().country(id).currency);
            world.with_lives(|_, _, _, scene| scene.economy.currencies[at].policy = value * 100);
            Ok(event)
        }
        Tool::Spending { country, area, percent } => {
            let id = active(world, country)?;
            let percent = between(percent, 20, 300)?;
            if usize::from(area) >= sp_economy::Area::COUNT {
                return Err(Refusal::Gone);
            }
            let event = tell(world, id, &[Topic::Budget]);
            world.with_lives(|_, _, _, scene| {
                let money = &mut scene.economy.nations[id.index()].areas[usize::from(area)];
                *money = *money / 100 * percent;
            });
            Ok(event)
        }
        Tool::Strike { country } => {
            let id = active(world, country)?;
            let event = tell(world, id, &[Topic::Jobs, Topic::Mood]);
            world.with_lives(|_, _, governments, scene| {
                let nation = &mut scene.economy.nations[id.index()];
                nation.confidence = (nation.confidence - 45_000).max(600_000);
                nation.capacity = (nation.capacity - nation.capacity / 160).max(1);
                governments.nations[id.index()].said[0] = (governments.nations[id.index()].said[0] - 40).max(-150);
            });
            Ok(event)
        }
        Tool::Money { country, millions } => {
            let id = active(world, country)?;
            // Up to what the country makes in a year.
            let nation = &world.state().economy.nations[id.index()];
            let most = scale(nation.year(), ONE, nation.worth.max(1)) / 100_000_000;
            let millions = between(millions, 1, most.max(1))?;
            let event = tell(world, id, &[Topic::Budget]);
            world.with_lives(|_, _, _, scene| scene.economy.create_money(id, millions * 100_000_000));
            Ok(event)
        }
    }
}

impl World {
    /// Takes somebody from the world, or only from their office.
    fn remove_person(&mut self, person: PersonId, dies: bool, post: Option<Place>, cause: EventId) {
        if dies {
            self.end_of(person, cause);
        } else if let Some(place) = post {
            self.empty_office(place, cause);
        }
    }
}
