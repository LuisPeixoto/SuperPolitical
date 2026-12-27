//! What the world of countries is on a day: who is close to whom, what was signed, who argues, who fights and who keeps the peace.

use sp_core::codec;
use sp_core::{CountryId, Date, EventId, ONE, PersonId};
use sp_geo::Geography;

use crate::rules::{RESOURCES, SOURCES, world_rules};
use crate::ties::Ties;

/// How a country chooses who governs it.
pub mod regime {
    pub const VOTES: u8 = 0;
    /// It never voted for who governs.
    pub const NO_VOTE: u8 = 1;
    /// Somebody took power by force and stopped the votes.
    pub const JUNTA: u8 = 2;
}

/// Army, navy and air force.
pub const BRANCHES: usize = 3;
pub const PROGRAMS_AT_ONCE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    pub kind: u8,
    pub since: Date,
    /// In millionths.
    pub done: i64,
    /// Months more than what was promised.
    pub late: u8,
}

codec!(Program { kind, since, done, late });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forces {
    /// Active people of each branch.
    pub active: [i64; BRANCHES],
    /// Trained people who can be called.
    pub reserve: i64,
    /// How ready and how modern each branch is, in thousandths.
    pub ready: [i64; BRANCHES],
    pub modern: [i64; BRANCHES],
    /// 0 volunteers, 1 some are called, 2 an obligation.
    pub service: u8,
    /// Part of the budget for equipment, in thousandths.
    pub equipment: i64,
    pub programs: Vec<Program>,
    /// Town and branch of each base.
    pub bases: Vec<(u32, u8)>,
    /// How many of the reserve were called, and since when.
    pub called: i64,
    pub since_called: Option<Date>,
    /// How well energy, ports and networks are protected, in thousandths.
    pub guard: i64,
    /// What the country was used to spend on defence, over its production, in millionths.
    pub usual: i64,
}

codec!(Forces {
    active,
    reserve,
    ready,
    modern,
    service,
    equipment,
    programs,
    bases,
    called,
    since_called,
    guard,
    usual
});

/// A source of energy that is being built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plant {
    pub number: u32,
    pub source: u8,
    pub region: u32,
    /// In megawatts.
    pub power: i64,
    pub left: u16,
    pub since: Date,
}

codec!(Plant { number, source, region, power, left, since });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Energy {
    /// Power of each source, in megawatts.
    pub power: [i64; SOURCES],
    /// Whether the first mix is known or worked out.
    pub known: bool,
    /// Water of the dams, in thousandths.
    pub water: i64,
    /// What the country needs of its power, in megawatts, and its production on the first day.
    pub need: i64,
    first_need: i64,
    first_product: i64,
    /// Margin over what is needed, in thousandths. Less than nothing is what is missing.
    pub margin: i64,
    /// The last 24 months of water and margin, the newest first.
    pub past: Vec<(i16, i16)>,
    /// Months without enough of it.
    pub short: u8,
    pub plants: Vec<Plant>,
    /// Price of fuel against the world, help for solar energy and price of carbon, in thousandths of their range. 500, 0 and 0 are doing nothing.
    pub choices: [i64; 3],
    /// Grams of carbon for each kilowatt hour.
    pub carbon: i64,
}

codec!(Energy { power, known, water, need, first_need, first_product, margin, past, short, plants, choices, carbon });

impl Energy {
    pub(crate) fn new(power: [i64; SOURCES], known: bool, need: i64, product: i64) -> Self {
        Self {
            power,
            known,
            water: 640,
            need,
            first_need: need,
            first_product: product.max(1),
            margin: 150,
            past: Vec::new(),
            short: 0,
            plants: Vec::new(),
            choices: [500, 0, 0],
            carbon: 0,
        }
    }

    pub(crate) fn first(&self) -> (i64, i64) {
        (self.first_need, self.first_product)
    }
}

/// What a country does in the world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posture {
    pub regime: u8,
    pub since: Date,
    /// When a junta promised to let people vote again.
    pub until: Option<Date>,
    /// What it wants the most, by its position in the rules.
    pub goals: [u8; 2],
    /// How close the country is to break, from 0 to 1000.
    pub strain: i64,
    pub forces: Forces,
    pub energy: Energy,
    /// What is left of each resource and what is taken in a year, in the units of the rules.
    pub left: [i64; RESOURCES],
    pub taken: [i64; RESOURCES],
    /// Border, refuge, naturalization and attracting professionals, from 0 (closed) to 100 (open).
    pub doors: [u8; 4],
    /// People who came running from a conflict and are still here.
    pub refugees: i64,
    /// Money for a war that is already in the budget of defence, in cents of a year.
    pub war: i64,
    /// What was destroyed and not built again yet, in cents of a month of production.
    pub ruined: i64,
}

codec!(Posture { regime, since, until, goals, strain, forces, energy, left, taken, doors, refugees, war, ruined });

/// Something two countries signed (GEO-03).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Treaty {
    pub number: u32,
    pub kind: u8,
    pub sides: [CountryId; 2],
    /// Each clause and the side that gives it.
    pub clauses: Vec<(u8, u8)>,
    pub since: Date,
    pub until: Date,
    /// When it ended before its time.
    pub ended: Option<Date>,
    pub event: EventId,
}

codec!(Treaty { number, kind, sides, clauses, since, until, ended, event });

impl Treaty {
    pub fn holds(&self) -> bool {
        self.ended.is_none()
    }

    pub fn has(&self, a: CountryId) -> bool {
        self.sides.contains(&a)
    }

    pub fn other(&self, a: CountryId) -> CountryId {
        if self.sides[0] == a { self.sides[1] } else { self.sides[0] }
    }

    pub fn clause(&self, id: &str) -> bool {
        self.clauses.iter().any(|&(number, _)| world_rules().clause(number).is_some_and(|clause| clause.id == id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loan {
    pub number: u32,
    pub from: CountryId,
    pub to: CountryId,
    /// In cents of dollar of the world.
    pub amount: i64,
    pub left: i64,
    pub since: Date,
    /// Whether it was given with conditions for the budget.
    pub conditions: bool,
    /// Payments that did not come.
    pub late: u8,
}

codec!(Loan { number, from, to, amount, left, since, conditions, late });

/// An organization as it is today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bloc {
    pub number: u8,
    pub members: Vec<CountryId>,
    /// In cents of dollar.
    pub money: i64,
    /// Who thinks of entering or leaving, and for how many months.
    pub doubts: Vec<(CountryId, u8)>,
    pub chair: CountryId,
}

codec!(Bloc { number, members, money, doubts, chair });

/// Something an organization votes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Motion {
    pub number: u32,
    pub bloc: u8,
    pub kind: u8,
    pub by: CountryId,
    /// The country or the conflict it is about.
    pub about: Option<CountryId>,
    pub conflict: Option<u32>,
    pub since: Date,
    pub due: Date,
    /// Points that a campaign or a change of the text gave to somebody.
    pub pushed: Vec<(CountryId, i16)>,
    /// How soft the text was made.
    pub softer: u8,
    /// What who plays chose for their country: 1 yes, 2 abstains and 3 no.
    pub said: Vec<(CountryId, u8)>,
    /// Yes, abstentions and no, when it was counted.
    pub votes: [i64; 3],
    pub passed: Option<bool>,
    pub vetoed: Option<CountryId>,
    pub event: EventId,
}

codec!(Motion {
    number,
    bloc,
    kind,
    by,
    about,
    conflict,
    since,
    due,
    pushed,
    softer,
    said,
    votes,
    passed,
    vetoed,
    event
});

impl Motion {
    /// What somebody who plays chose for a country, or nothing.
    pub fn said_by(&self, country: CountryId) -> u8 {
        self.said.iter().find(|(id, _)| *id == country).map_or(0, |(_, vote)| *vote)
    }
}

/// A disagreement with a history (GEO-07, DEF-02). Between two countries, or inside one when both sides are the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dispute {
    pub number: u32,
    pub kind: u8,
    pub sides: [CountryId; 2],
    /// The region of a dispute about land or autonomy.
    pub region: Option<u32>,
    pub tension: i64,
    pub since: Date,
    /// What happened, from the first cause to today.
    pub chain: Vec<EventId>,
    /// Months over the line where it breaks.
    pub hot: u8,
    /// Who is trying to help, and how far they got, in thousandths.
    pub mediator: Option<CountryId>,
    pub talks: i64,
    /// The conflict it became.
    pub conflict: Option<u32>,
    pub ended: Option<Date>,
}

codec!(Dispute { number, kind, sides, region, tension, since, chain, hot, mediator, talks, conflict, ended });

impl Dispute {
    pub fn is_inside(&self) -> bool {
        self.sides[0] == self.sides[1]
    }

    /// Remembers what happened, without the same thing twice.
    pub fn link(&mut self, event: EventId) {
        if event != EventId(0) && !self.chain.contains(&event) {
            self.chain.push(event);
            if self.chain.len() > 12 {
                // The first cause stays.
                self.chain.remove(1);
            }
        }
    }
}

/// Where two sides meet. Nobody commands units: each side gives one order for the region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Front {
    pub region: u32,
    /// How much of it the first side holds, in thousandths, and how much it held when it began.
    pub held: i64,
    pub held_first: i64,
    /// Orders of each side, by their position in the rules.
    pub orders: [u8; 2],
    pub dead: i64,
    pub moved: i64,
    /// Cents of a month of production.
    pub ruined: i64,
}

codec!(Front { region, held, held_first, orders, dead, moved, ruined });

pub mod phase {
    pub const ACTIVE: u8 = 0;
    pub const TRUCE: u8 = 1;
    pub const ENDED: u8 = 2;
}

/// How a conflict ended.
pub mod outcome {
    pub const NONE: u8 = 0;
    pub const PEACE: u8 = 1;
    pub const FIRST_WON: u8 = 2;
    pub const SECOND_WON: u8 = 3;
    pub const FADED: u8 = 4;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub number: u32,
    pub kind: u8,
    pub dispute: u32,
    /// Who began and who answers. Inside a country, the first is the government and the second has no country.
    pub sides: [Option<CountryId>; 2],
    pub allies: [Vec<CountryId>; 2],
    pub place: CountryId,
    pub since: Date,
    pub event: EventId,
    pub fronts: Vec<Front>,
    /// What each side can put there, from 0 to 1000 of the first day of the conflict, and what it was in people.
    pub strength: [i64; 2],
    pub people: [i64; 2],
    /// Dead of each side and of who does not fight.
    pub dead: [i64; 3],
    pub refugees: i64,
    pub ruined: i64,
    /// In cents, all of it and the last month.
    pub cost: [i64; 2],
    pub monthly: [i64; 2],
    /// How many at home want to go on, in thousandths.
    pub support: [i64; 2],
    pub phase: u8,
    /// The end of a truce.
    pub until: Option<Date>,
    /// How far the talks are, in thousandths.
    pub talks: i64,
    pub mediator: Option<CountryId>,
    pub outcome: u8,
    pub ended: Option<Date>,
    /// The mission of peace that is there.
    pub mission: Option<u32>,
    /// Dead of each of the last 24 months, the newest first.
    pub past: Vec<i64>,
}

codec!(Conflict {
    number,
    kind,
    dispute,
    sides,
    allies,
    place,
    since,
    event,
    fronts,
    strength,
    people,
    dead,
    refugees,
    ruined,
    cost,
    monthly,
    support,
    phase,
    until,
    talks,
    mediator,
    outcome,
    ended,
    mission,
    past
});

impl Conflict {
    pub fn is_open(&self) -> bool {
        self.phase != phase::ENDED
    }

    /// The side of a country: who fights or helps.
    pub fn side_of(&self, country: CountryId) -> Option<usize> {
        (0..2).find(|&at| self.sides[at] == Some(country) || self.allies[at].contains(&country))
    }

    pub fn all_dead(&self) -> i64 {
        self.dead.iter().sum()
    }
}

/// People of several countries between who fights (DEF-09).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mission {
    pub number: u32,
    pub bloc: u8,
    pub conflict: u32,
    pub place: CountryId,
    /// Each country and how many people it sent.
    pub troops: Vec<(CountryId, i64)>,
    pub since: Date,
    pub until: Date,
    /// Cents of dollar for each month.
    pub monthly: i64,
    pub dead: i64,
    /// How much it holds the fight, in thousandths.
    pub hold: i64,
    pub ended: Option<Date>,
    pub event: EventId,
}

codec!(Mission { number, bloc, conflict, place, troops, since, until, monthly, dead, hold, ended, event });

/// A region with somebody else over it (MUN-06). `new` is a country that was not there on the first day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub region: u32,
    pub by: Option<CountryId>,
    pub name: String,
    pub since: Date,
    /// Who accepts it.
    pub accepted: Vec<CountryId>,
    pub event: EventId,
}

codec!(Control { region, by, name, since, accepted, event });

/// Changes of regime, border and bloc, for the history of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    /// 0 a regime, 1 a border, 2 a bloc.
    pub kind: u8,
    pub country: CountryId,
    /// The regime, the region or the organization.
    pub what: u32,
    pub before: u32,
    pub day: Date,
    pub event: EventId,
}

codec!(Change { kind, country, what, before, day, event });

/// Clauses on a table that nobody signed yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub number: u32,
    pub kind: u8,
    pub with: CountryId,
    /// Each clause, the side that gives it (0 is the player) and whether it is in the proposal.
    pub clauses: Vec<((u8, u8), bool)>,
    /// What the other side will never give, by the number of the clause, and what the country of the player will not accept.
    pub lines: [Vec<u8>; 2],
    pub round: u8,
    /// From 0 to 100.
    pub patience: i64,
    pub since: Date,
    /// 0 open, 1 signed, 2 ended without an agreement.
    pub state: u8,
    pub event: EventId,
}

codec!(Table { number, kind, with, clauses, lines, round, patience, since, state, event });

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ambassador {
    pub country: CountryId,
    pub person: PersonId,
    pub since: Date,
    /// How well they are received, from 0 to 100.
    pub grip: i64,
    /// Named because a party asked for it.
    pub favour: bool,
}

codec!(Ambassador { country, person, since, grip, favour });

/// Something of the diplomatic agenda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Visit {
    pub number: u32,
    /// 0 the player goes, 1 somebody comes, 2 is a summit of an organization.
    pub kind: u8,
    pub with: CountryId,
    pub bloc: u8,
    /// What it is about, by its position in the goals.
    pub topic: u8,
    pub day: Date,
    /// 0 waits for an answer, 1 is confirmed, 2 was prepared, 3 happened, 4 was refused.
    pub state: u8,
    /// What it moved, in points of trust.
    pub result: i64,
}

codec!(Visit { number, kind, with, bloc, topic, day, state, result });

/// Something another country asks the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub number: u32,
    /// 0 money, 1 troops for a mission, 2 a treaty, 3 to recognize a new country, 4 support in a vote.
    pub kind: u8,
    pub from: CountryId,
    /// Cents of dollar, people, a treaty, a region or a motion.
    pub what: i64,
    pub since: Date,
    pub due: Date,
}

codec!(Request { number, kind, from, what, since, due });

/// What the player has on the table when they govern a country.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Desk {
    pub country: CountryId,
    pub tables: Vec<Table>,
    pub ambassadors: Vec<Ambassador>,
    pub visits: Vec<Visit>,
    pub requests: Vec<Request>,
    /// Who commands each branch, and how loyal they are, from 0 to 100.
    pub commanders: Vec<(PersonId, i64)>,
    /// Calls of this month, so that nobody is called every day.
    pub called: Vec<CountryId>,
    /// How much of what was promised was kept, from 0 to 100.
    pub word: i64,
}

codec!(Desk { country, tables, ambassadors, visits, requests, commanders, called, word });

/// Everything between countries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Affairs {
    pub ties: Ties,
    pub postures: Vec<Posture>,
    pub treaties: Vec<Treaty>,
    pub loans: Vec<Loan>,
    pub blocs: Vec<Bloc>,
    pub motions: Vec<Motion>,
    pub disputes: Vec<Dispute>,
    pub conflicts: Vec<Conflict>,
    pub missions: Vec<Mission>,
    pub controls: Vec<Control>,
    pub changes: Vec<Change>,
    pub desk: Option<Desk>,
    pub next: u32,
}

codec!(Affairs {
    ties,
    postures,
    treaties,
    loans,
    blocs,
    motions,
    disputes,
    conflicts,
    missions,
    controls,
    changes,
    desk,
    next
});

impl Affairs {
    pub fn number(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    pub fn treaties_of(&self, country: CountryId) -> impl Iterator<Item = &Treaty> {
        self.treaties.iter().filter(move |treaty| treaty.holds() && treaty.has(country))
    }

    pub fn between(&self, a: CountryId, b: CountryId) -> impl Iterator<Item = &Treaty> {
        self.treaties_of(a).filter(move |treaty| treaty.has(b))
    }

    pub fn bloc(&self, number: u8) -> Option<&Bloc> {
        self.blocs.iter().find(|bloc| bloc.number == number)
    }

    pub fn bloc_called(&self, id: &str) -> Option<&Bloc> {
        let number = world_rules().organizations.iter().find(|one| one.id == id)?.number;
        self.bloc(number)
    }

    pub fn conflict(&self, number: u32) -> Option<&Conflict> {
        self.conflicts.iter().find(|one| one.number == number)
    }

    pub fn dispute(&self, number: u32) -> Option<&Dispute> {
        self.disputes.iter().find(|one| one.number == number)
    }

    /// The conflicts a country is in today.
    pub fn conflicts_of(&self, country: CountryId) -> impl Iterator<Item = &Conflict> {
        self.conflicts.iter().filter(move |one| one.is_open() && one.side_of(country).is_some())
    }

    /// Who governs a region that changed hands.
    pub fn control(&self, region: usize) -> Option<&Control> {
        self.controls.iter().find(|control| control.region as usize == region)
    }

    /// Everything has its length and names things that exist. Data from outside passes here first.
    pub fn fits(&self, geography: &Geography, people: usize, next: EventId) -> bool {
        let count = geography.countries.len();
        let rules = world_rules();
        let known = |id: CountryId| id.index() < count;
        let region = |at: u32| (at as usize) < geography.regions.len();
        let branches = |forces: &Forces| {
            forces.active.iter().all(|&people| (0..1 << 40).contains(&people))
                && forces.ready.iter().chain(&forces.modern).all(|value| (0..=1000).contains(value))
                && forces.service < 3
                && forces.programs.iter().all(|one| rules.programs.iter().any(|kind| kind.number == one.kind))
                && forces.bases.iter().all(|&(town, branch)| {
                    (town as usize) < geography.municipalities.names.len() && usize::from(branch) < BRANCHES
                })
        };
        self.ties.fits(count, next)
            && self.postures.len() == count
            && self.postures.iter().all(|one| {
                one.regime < 3
                    && one.goals.iter().all(|&goal| usize::from(goal) < rules.goals.len())
                    && branches(&one.forces)
                    && one.doors.iter().all(|&door| door <= 100)
                    && one.energy.power.iter().all(|&power| (0..1 << 40).contains(&power))
                    && one.energy.first_product > 0
                    && one.energy.plants.iter().all(|plant| usize::from(plant.source) < SOURCES && region(plant.region))
            })
            && self.treaties.iter().all(|one| {
                one.sides.iter().all(|&side| known(side))
                    && one.event < next
                    && rules.treaties.iter().any(|kind| kind.number == one.kind)
                    && one.clauses.iter().all(|&(clause, side)| rules.clause(clause).is_some() && side < 2)
            })
            && self.loans.iter().all(|one| known(one.from) && known(one.to) && one.left <= one.amount)
            && self.blocs.len() == rules.organizations.len()
            && self.blocs.iter().all(|one| {
                rules.organization(one.number).is_some()
                    && one.members.iter().all(|&member| known(member))
                    && one.members.is_sorted()
                    && known(one.chair)
            })
            && self.motions.iter().all(|one| {
                self.bloc(one.bloc).is_some()
                    && rules.motion(one.kind).is_some()
                    && known(one.by)
                    && one.about.is_none_or(known)
                    && one.event < next
            })
            && self.disputes.iter().all(|one| {
                one.sides.iter().all(|&side| known(side))
                    && one.region.is_none_or(region)
                    && rules.disputes.iter().any(|kind| kind.number == one.kind)
                    && one.chain.iter().all(|&event| event < next)
            })
            && self.conflicts.iter().all(|one| {
                rules.conflicts.iter().any(|kind| kind.number == one.kind)
                    && one.sides.iter().flatten().all(|&side| known(side))
                    && one.allies.iter().flatten().all(|&ally| known(ally))
                    && known(one.place)
                    && one.event < next
                    && one.fronts.iter().all(|front| {
                        region(front.region)
                            && front.orders.iter().all(|&order| usize::from(order) < rules.orders.len())
                    })
                    && self.dispute(one.dispute).is_some()
            })
            && self.missions.iter().all(|one| {
                self.conflict(one.conflict).is_some()
                    && one.troops.iter().all(|&(country, _)| known(country))
                    && known(one.place)
            })
            && self.controls.iter().all(|one| {
                region(one.region)
                    && one.by.is_none_or(known)
                    && one.accepted.iter().all(|&id| known(id))
                    && one.event < next
            })
            && self.changes.iter().all(|one| known(one.country) && one.event < next)
            && self.desk.as_ref().is_none_or(|desk| {
                known(desk.country)
                    && desk.ambassadors.iter().all(|one| known(one.country) && one.person.index() < people)
                    && desk.commanders.iter().all(|(person, _)| person.index() < people)
                    && desk.tables.iter().all(|one| {
                        known(one.with)
                            && one.event < next
                            && one.clauses.iter().all(|&((clause, side), _)| rules.clause(clause).is_some() && side < 2)
                    })
                    && desk.visits.iter().all(|one| known(one.with) && usize::from(one.topic) < rules.goals.len())
                    && desk.requests.iter().all(|one| known(one.from))
            })
    }
}

/// A share of a year as a share of a month, in millionths.
pub const fn a_month(share: i64) -> i64 {
    share / 12
}

pub const HALF: i64 = ONE / 2;
