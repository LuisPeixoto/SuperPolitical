//! What the screens of the government show, and the actions of the player.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, EventKind, MunicipalityId, ONE, Place, part, ratio, scale};
use sp_economy::{Area, Tax};
use sp_engine::{Series, World};
use sp_government::act::{CONTRACTS, Me, TALKS};
use sp_government::law::{self, Bill, STAGES};
use sp_government::parliament::{needed, streets};
use sp_government::rules::{Choice, Law, Level, Lever, Texts};
use sp_government::state::{Trouble, value_of};
use sp_government::{Act, Metric, Ministry, Parliament, Tally, Work, rules};
use sp_society::Service;

use crate::economy::{Months, OfCountry};
use crate::figures::{dollars, percent};
use crate::people::card;
use crate::places::{Kind, name, place as place_of};
use crate::{Result, Session};

fn texts(texts: &Texts) -> Value {
    json!({ "pt": texts.pt, "en": texts.en })
}

fn list<T>(items: &[T], of: impl Fn(&T) -> Value) -> Vec<Value> {
    items.iter().map(of).collect()
}

/// Everything the files say, which never changes while the program runs.
pub fn all_rules() -> Value {
    let rules = rules();
    let option = |option: &Choice| {
        json!({ "id": option.id, "power": option.power.text(), "cost": percent(option.cost), "chance": option.chance,
            "mood": option.mood as f64 / 10.0, "trust": option.trust as f64 / 10.0, "name": texts(&option.texts), "note": texts(&option.notes) })
    };
    json!({
        "stages": STAGES,
        "offices": list(&rules.offices, |o| json!({ "id": o.id, "level": o.level.text(), "least": o.least, "elected": o.elected, "name": texts(&o.texts),
            "powers": o.powers.iter().map(|power| power.text()).collect::<Vec<_>>() })),
        "areas": list(&rules.areas, |a| json!({ "id": a.id, "name": texts(&a.texts) })),
        "kinds": list(&rules.kinds, |k| json!({ "number": k.number, "id": k.id, "majority": percent(k.majority), "houses": k.houses, "by": k.by,
            "days": k.days.iter().map(|&d| u32::from(d)).sum::<u32>(), "sanction": k.sanction, "name": texts(&k.texts), "note": texts(&k.notes) })),
        "laws": list(&rules.laws, |l| json!({ "number": l.number, "id": l.id, "area": l.area, "level": l.level.text(), "kinds": l.kinds, "delay": l.delay,
            "risk": l.risk, "name": texts(&l.texts), "parameters": list(&l.parameters, |p| json!({ "id": p.id, "unit": p.unit, "least": p.least, "most": p.most,
            "step": p.step, "start": p.start, "name": texts(&p.texts) })) })),
        "bodies": list(&rules.bodies, |b| json!({ "number": b.number, "id": b.id, "area": b.budget().index(), "share": b.share, "goals": b.goals,
            "trade": b.profession(), "name": texts(&b.texts) })),
        "works": list(&rules.works, |w| json!({ "number": w.number, "id": w.id, "service": w.service().index(), "level": w.level().text(), "months": w.months,
            "points": w.points, "name": texts(&w.texts) })),
        "workStages": list(&rules.stages, |s| json!({ "id": s.id, "name": texts(&s.texts) })),
        "crises": list(&rules.crises, |c| json!({ "number": c.number, "id": c.id, "days": c.days, "name": texts(&c.texts), "ignore": c.ignore_mood as f64 / 10.0,
            "options": list(&c.options, option) })),
        "asks": list(&rules.asks, |a| json!({ "number": a.number, "id": a.id, "service": a.service().index(), "name": texts(&a.texts),
            "note": json!({ "pt": a.note_pt, "en": a.note_en }), "yes": texts(&a.yes.texts), "no": texts(&a.no.texts) })),
        "currents": list(&rules.currents, |c| json!({ "id": c.id, "name": texts(&c.texts) })),
        "parties": list(&rules.parties, |p| json!({ "number": p.number, "current": p.current, "name": json!({ "pt": p.pt, "en": p.en }),
            "short": json!({ "pt": p.short_pt, "en": p.short_en }) })),
        "contracts": CONTRACTS, "talks": TALKS,
    })
}

fn tally(tally: Tally) -> Value {
    json!({ "yes": tally.yes, "open": tally.open, "no": tally.no })
}

fn parties(world: &World, parliament: &Parliament, head: Option<u8>, purse: &Months<'_>) -> Vec<Value> {
    parliament
        .parties
        .iter()
        .enumerate()
        .map(|(at, party)| {
            json!({
                "at": at, "kind": party.kind, "seats": [parliament.seats[0][at], parliament.seats[1][at]], "economy": party.economy,
                "customs": party.customs, "founded": party.founded, "members": party.members, "funds": purse.here(party.funds),
                "liked": percent(party.liked), "bond": party.bond as f64 / 10.0, "inside": party.inside, "head": head == Some(at as u8),
                "leader": party.leader.map(|leader| card(world, leader)), "past": party.past,
            })
        })
        .collect()
}

fn ministry(world: &World, post: &Ministry, months: &Months<'_>) -> Value {
    let nation = &world.state().economy.nations[months.country.index()];
    let body = rules().body(post.body);
    let money = body.map_or(0, |body| nation.areas[body.budget().index()] * body.share / 100);
    let traits = world.state().people.traits(world.geography(), world.seed(), post.minister);
    // About half of the money of a ministry pays who works there.
    let staff = body.map_or(0, |body| {
        money * 45 / 100 * if body.budget() == Area::Assistance { 1 } else { 10 } / 10 / nation.average_wage().max(1)
    });
    // What the minister remembers of who governs, which says why the loyalty is what it is.
    let head =
        world.state().offices.holder(world.geography(), Place::Country(months.country)).map(|(person, ..)| person);
    let recalls = &world.state().lives.recalls;
    let memory = head.and_then(|head| recalls.strongest(post.minister, head));
    json!({
        "feeling": head.map(|head| recalls.feeling(post.minister, head)), "why": memory.map(|one| json!({ "why": one.why, "event": one.event.0, "weight": one.weight })),
        "body": post.body, "minister": card(world, post.minister), "party": post.party, "skill": post.skill, "loyalty": post.loyalty, "record": post.record,
        "power": post.power, "since": post.since.days(), "money": months.here(money), "staff": staff, "profession": traits.profession, "beliefs": traits.beliefs,
    })
}

fn bill_line(world: &World, bill: &Bill, room: &Parliament, country: CountryId) -> Value {
    let (kind, law) = (rules().kind(bill.kind), rules().law(bill.law));
    let floor = world.floor(room, country);
    let house = usize::from(bill.house).min(usize::from(room.members(1) > 0));
    let sum = bill.count(&floor, house).into_iter().fold(Tally::default(), add);
    let majority = kind.map_or(0, |kind| kind.majority);
    let chance = if majority < 0 {
        100
    } else {
        i64::from(sum.yes) * 100 / i64::from(needed(room.members(house), majority)).max(1)
    };
    json!({
        "number": bill.number, "law": bill.law, "kind": bill.kind, "stage": bill.stage, "house": bill.house, "since": bill.since.days(), "due": bill.due.days(),
        "author": card(world, bill.author), "party": bill.party, "values": bill.values, "before": bill.before, "amended": bill.amended,
        "count": tally(sum), "needed": if majority < 0 { 0 } else { needed(room.members(house), majority) }, "likely": chance.min(200),
        "area": law.map(|law| law.area), "tallies": bill.tallies.map(tally),
    })
}

fn add(a: Tally, b: Tally) -> Tally {
    Tally { yes: a.yes + b.yes, open: a.open + b.open, no: a.no + b.no }
}

fn work(world: &World, work: &Work, months: &Months<'_>) -> Value {
    let (rules, geography) = (rules(), world.geography());
    let kind = rules.work(work.kind);
    // When it would open if nothing else happens.
    let stages: i32 = rules.stages[usize::from(work.stage) + 1..].iter().map(|stage| i32::from(stage.months)).sum();
    let building = kind
        .map_or(0, |kind| if work.stage > 6 { 0 } else { scale(i64::from(kind.months), ONE - work.done, ONE) as i32 });
    let left = i32::from(work.left) + stages + building;
    let town = MunicipalityId(work.town);
    json!({
        "number": work.number, "kind": work.kind, "town": name(geography, Place::Municipality(town)), "level": work.level, "stage": work.stage,
        "done": percent(work.done), "cost": months.here(work.cost), "extra": months.here(work.extra), "paid": months.here(work.paid), "late": work.late,
        "trouble": work.trouble.min(Trouble::ALL.len() as u8 - 1), "since": work.since.days(), "opens": world.today().plus_days(left * 30).days(),
        "served": work.served, "company": work.company.and_then(|at| Some(crate::economy::company(world, at, world.state().companies.list.get(at as usize)?))),
        "at": spot(world, town),
    })
}

/// Where a town is on the map: where most of its people live. In degrees.
fn spot(world: &World, town: MunicipalityId) -> [f64; 2] {
    let places = &world.geography().localities;
    let largest =
        world.geography().localities_of(town).max_by_key(|&at| (places.populations[at], std::cmp::Reverse(at)));
    largest.map_or([0.0, 0.0], |at| [f64::from(places.longitudes[at]) / 1e5, f64::from(places.latitudes[at]) / 1e5])
}

/// The small numbers of the country of the player that a screen shows beside a decision.
fn pays(world: &World, country: CountryId, law: &Law, before: &[i64], values: &[i64]) -> (i64, Vec<Value>) {
    let nation = &world.state().economy.nations[country.index()];
    let year = nation.year();
    let mut cost = 0;
    let mut sums = std::collections::BTreeMap::<Lever, i64>::new();
    for ((parameter, &before), &value) in law.parameters.iter().zip(before).zip(values) {
        for &(lever, full) in &parameter.effects {
            *sums.entry(lever).or_default() += scale(full, value - before, parameter.most - parameter.least);
        }
    }
    for (&lever, &amount) in &sums {
        cost += match (lever.tax(), lever.area()) {
            (Some(tax), _) => {
                let base = match tax {
                    Tax::Income => nation.wages + nation.public_wages,
                    Tax::Profit => nation.profits.max(0),
                    Tax::Consumption => nation.demand.consumption,
                    Tax::Trade => nation.demand.imports,
                    Tax::Contributions => nation.wages,
                    Tax::Other => year / 12,
                } * 12;
                -part(base, amount)
            }
            (_, Some(_)) => part(year, amount),
            _ if lever == Lever::Pension => {
                part(nation.pension * world.state().economy.nations[country.index()].people / 8, amount)
            }
            _ => 0,
        };
    }
    (
        cost,
        sums.into_iter()
            .filter(|(_, amount)| *amount != 0)
            .map(|(lever, amount)| json!({ "lever": lever.text(), "amount": percent(amount) }))
            .collect(),
    )
}

#[derive(Deserialize)]
pub struct BillOf {
    number: u32,
    country: u32,
}

#[derive(Deserialize)]
pub struct Preview {
    law: u16,
    kind: u8,
    values: Vec<i64>,
    /// The country where it would hold. A law of a region or of a city is looked at in the place of the player.
    country: u32,
}

#[derive(Deserialize)]
pub struct LocalsOf {
    kind: Kind,
    id: u32,
}

impl Session {
    /// The cabinet, the parliament, the laws and what is waiting for a decision.
    pub(crate) fn government(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = CountryId(of.country);
            let (state, geography) = (world.state(), world.geography());
            if country.index() >= geography.countries.len() || !state.economy.nations[country.index()].active {
                return Err("This country has no government to show.".into());
            }
            let government = state.governments.of(country);
            let months = Months::new(world, country);
            let approval = state.society.climates[country.index()].approval;
            let nation = &state.economy.nations[country.index()];
            let spent = i64::from(world.today().parts().1) - 1;
            let mut bills: Vec<&Bill> = government.bills.iter().collect();
            bills.sort_by_key(|bill| (bill.party.is_some(), bill.due));
            Ok(json!({
                "place": name(geography, Place::Country(country)),
                "head": state.offices.holder(geography, Place::Country(country)).map(|(person, since, terms)| json!({ "person": card(world, person), "since": since.days(), "terms": terms })),
                "mine": state.governments.is_mine(country), "approval": percent(approval), "governability": government.governability(approval),
                "cohesion": government.cohesion(), "inside": [government.parliament.inside(0), government.parliament.inside(1)],
                "members": [government.parliament.members(0), government.parliament.members(1)], "legislature": government.parliament.legislature,
                "yearDone": spent as f64 * 100.0 / 12.0, "trust": state.society.climates[country.index()].trust as f64 / 10.0,
                "divided": crate::society::divided(world, country),
                "parties": parties(world, &government.parliament, government.head, &months),
                "leak": world.state().lives.leak.filter(|(day, _)| world.state().governments.is_mine(country) && world.today().days() - day.days() < 120).map(|(day, event)| json!({ "day": day.days(), "event": event.0 })),
                "ministries": government.ministries.iter().map(|post| ministry(world, post, &months)).collect::<Vec<_>>(),
                "bills": bills.into_iter().map(|bill| bill_line(world, bill, &government.parliament, country)).collect::<Vec<_>>(),
                "laws": government.laws.iter().rev().map(|line| json!({ "law": line.law, "kind": line.kind, "values": line.values, "before": line.before,
                    "felt": percent(line.felt), "since": line.since.days(), "until": line.until.map(|day| day.days()), "party": line.party })).collect::<Vec<_>>(),
                "crisis": government.crisis.map(|crisis| json!({ "kind": crisis.kind, "event": crisis.event.0, "since": crisis.since.days(), "due": crisis.due.days(),
                    "year": months.here(nation.year()) })),
                "works": government.works.len(), "areas": nation.areas.map(|amount| months.here(amount)), "services": state.society.climates[country.index()].average.offer,
            }))
        })?
    }

    /// A vote up close: each party, why it votes like that and who can change it.
    pub(crate) fn bill(&self, of: BillOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = CountryId(of.country);
            let governments = &world.state().governments;
            if country.index() >= world.geography().countries.len() {
                return Err("There is no such country.".into());
            }
            let government = governments.of(country);
            let local = governments.local_bills.iter().find(|bill| bill.number == of.number);
            let room = match (&governments.me, local) {
                (Some(me), Some(_)) => governments.room(me, country),
                _ => &government.parliament,
            };
            let bill = local.or_else(|| government.bills.iter().find(|bill| bill.number == of.number)).ok_or("This bill is over.")?;
            let law = rules().law(bill.law).ok_or("This law does not exist.")?;
            let floor = world.floor(room, country);
            let house = usize::from(bill.house).min(usize::from(room.members(1) > 0));
            let count = bill.count(&floor, house);
            let motion = bill.motion(law, &floor);
            let mut first = 0;
            let mut rows = Vec::new();
            for (at, tallied) in count.iter().enumerate() {
                let seats = room.seats[house][at];
                let mut sum = [0_i64; 4];
                for seat in first..first + seats {
                    if let Some(member) = room.member(rules(), world.seed(), country, house, seat) {
                        let why = room.weigh(world.seed(), &member, seat, &motion);
                        for (sum, points) in sum.iter_mut().zip([why.belief, why.side, why.streets, why.offer]) {
                            *sum += points;
                        }
                    }
                }
                first += seats;
                let leader = room.parties[at].leader.or_else(|| government.parliament.parties.get(at).and_then(|party| party.leader));
                rows.push(json!({ "at": at, "kind": room.parties[at].kind, "seats": seats, "count": tally(*tallied), "bond": room.parties[at].bond as f64 / 10.0,
                    "inside": room.parties[at].inside, "offer": bill.offers.get(at).copied().unwrap_or(0),
                    "why": sum.map(|sum| sum as f64 / f64::from(seats.max(1))), "leader": leader.map(|leader| card(world, leader)) }));
            }
            let (cost, effects) = pays(world, country, law, &bill.before, &bill.values);
            let months = Months::new(world, country);
            let mut out = bill_line(world, bill, room, country);
            out["rows"] = json!(rows);
            out["place"] = name(world.geography(), bill.place);
            out["members"] = json!(room.members(house));
            out["cost"] = json!(months.here(cost));
            out["effects"] = json!(effects);
            out["mood"] = json!(streets(law, &law::shares(law, &bill.before, &bill.values), &world.state().society.climates[country.index()].sizes));
            Ok(out)
        })?
    }

    /// What a law would do, before anybody proposes it (LEI-05).
    pub(crate) fn preview(&self, of: Preview) -> Result<Value> {
        self.play()?.look(|world| {
            let country = CountryId(of.country);
            let (state, rules) = (world.state(), rules());
            if country.index() >= world.geography().countries.len() || !state.economy.nations[country.index()].active {
                return Err("There is no such country.".into());
            }
            let law = rules.law(of.law).ok_or("There is no such law.")?;
            let kind = rules.kind(of.kind).ok_or("There is no such kind of law.")?;
            let values = law::check(law, &of.values)?;
            let government = state.governments.of(country);
            let before = values_today(world, country, law);
            let climate = &state.society.climates[country.index()];
            let shares = law::shares(law, &before, &values);
            let moods = law::moods(law, &shares);
            let me = state.governments.me.as_ref();
            let room = match me {
                Some(me) if me.level() == law.level && law.level != Level::Nation => state.governments.room(me, country),
                _ => &government.parliament,
            };
            let author = me.map_or(sp_core::PersonId(0), |me| me.person);
            let party = me.filter(|me| !me.governs(rules)).and_then(|me| me.party).map(|at| room.parties[usize::from(at)].kind);
            let bill = Bill::new(u32::MAX, law, kind, Place::Country(country), before.clone(), values.clone(), author, party, world.today(), sp_core::EventId(0));
            let floor = world.floor(room, country);
            let votes: Vec<Value> = (0..2)
                .filter(|&house| kind.majority >= 0 && room.members(house) > 0 && house < usize::from(kind.houses))
                .map(|house| {
                    let sum = bill.count(&floor, house).into_iter().fold(Tally::default(), add);
                    json!({ "count": tally(sum), "needed": needed(room.members(house), kind.majority), "members": room.members(house) })
                })
                .collect();
            let (cost, effects) = pays(world, country, law, &before, &values);
            let mood = streets(law, &shares, &climate.sizes);
            // What people think of it, month by month: it comes in half a year and fades in the next one.
            let line = |with: bool| -> Vec<f64> {
                (0..=12).map(|month: i64| percent(climate.approval + if with { mood * 1_900 * (month * (18 - month)) / 72 } else { 0 })).collect()
            };
            let months = Months::new(world, country);
            Ok(json!({
                "before": before, "values": values, "votes": votes, "days": kind.days.iter().map(|&days| u32::from(days)).sum::<u32>(),
                "cost": months.here(cost), "effects": effects, "with": line(true), "without": line(false),
                "groups": moods.iter().zip(climate.sizes).enumerate().map(|(at, (&mood, size))| json!({ "group": at, "mood": mood as f64 / 10.0, "people": size })).collect::<Vec<_>>(),
                // The larger the change and the slower the law, the less anybody knows.
                "margin": (law.risk + law.delay / 2 + shares.iter().map(|share| share.abs() / 25).sum::<i64>()).min(90),
                "risk": (law.risk * if kind.houses == 0 { 3 } else { 1 }).min(95), "delay": law.delay,
            }))
        })?
    }

    pub(crate) fn works(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = CountryId(of.country);
            let state = world.state();
            if country.index() >= world.geography().countries.len() || !state.economy.nations[country.index()].active {
                return Err("There is no such country.".into());
            }
            let government = state.governments.of(country);
            let nation = &state.economy.nations[country.index()];
            let months = Months::new(world, country);
            let building: i64 = government
                .works
                .iter()
                .filter(|work| work.stage == 6)
                .map(|work| (work.cost + work.extra) / i64::from(rules().work(work.kind).map_or(24, |kind| kind.months)) * 12)
                .sum();
            let year = world.today().year();
            let geography = world.geography();
            Ok(json!({
                "place": name(geography, Place::Country(country)),
                "works": government.works.iter().map(|one| work(world, one, &months)).collect::<Vec<_>>(),
                "opened": government.opened.iter().rev().take(40).map(|one| json!({ "kind": one.kind, "town": name(geography, Place::Municipality(MunicipalityId(one.town))),
                    "since": one.since.days(), "condition": one.condition,
                    "at": spot(world, MunicipalityId(one.town)) })).collect::<Vec<_>>(),
                "openedThisYear": government.opened.iter().filter(|one| one.since.year() == year).count(),
                "worn": government.opened.iter().filter(|one| one.condition < 60).count(),
                "invested": months.here(building), "budget": months.here(nation.areas[Area::Infrastructure.index()]),
                // A worker in a building site costs about the average pay.
                "jobs": building * 35 / 100 / nation.average_wage().max(1),
            }))
        })?
    }

    /// The office of the player: what it can do, what it has to answer and with whom.
    pub(crate) fn office(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let governments = &world.state().governments;
            let Some(me) = &governments.me else { return Value::Null };
            let country = me.country(world.geography());
            let months = Months::new(world, country);
            let governs = me.governs(rules());
            json!({
                "office": me.office, "place": name(world.geography(), me.place), "country": country.0, "level": me.level().text(), "governs": governs, "since": me.since.days(),
                "capital": me.capital as f64 / 1000.0, "fame": me.fame as f64 / 10.0, "party": me.party, "approval": percent(world.approval_of(me.place)),
                "powers": me.rule(rules()).map(|rule| rule.powers.iter().map(|power| power.text()).collect::<Vec<_>>()),
                "council": me.council.as_ref().map(|council| json!({ "members": council.members(0), "inside": council.inside(0), "parties": parties(world, council, me.party, &months) })),
                "bills": governments.local_bills.iter().map(|bill| bill_line(world, bill, governments.room(me, country), country)).collect::<Vec<_>>(),
                "team": me.team.iter().map(|post| ministry(world, post, &months)).collect::<Vec<_>>(),
                "asks": me.asks.iter().map(|ask| json!({ "number": ask.number, "kind": ask.kind, "since": ask.since.days(), "due": ask.due.days() })).collect::<Vec<_>>(),
                "shortlist": me.shortlist.iter().map(|one| candidate(world, one)).collect::<Vec<_>>(),
                "talks": me.talks.iter().map(|talk| json!({ "region": talk.region, "topic": talk.topic, "since": talk.since.days(), "state": talk.state })).collect::<Vec<_>>(),
                "found": me.found.iter().map(|one| json!({ "contract": one.contract, "strange": one.strange, "day": one.day.days() })).collect::<Vec<_>>(),
                "moved": me.moved,
            })
        })
    }

    /// The government of a region or of a city, whoever governs it.
    pub(crate) fn locals(&self, of: LocalsOf) -> Result<Value> {
        self.play()?.look(|world| {
            let (geography, state) = (world.geography(), world.state());
            let (place, towns) = place_of(geography, of.kind, of.id)?;
            let (level, at, country) = match place {
                Place::Region(id) => (Level::Region, id.index(), geography.regions[id.index()].country),
                Place::Municipality(id) => (Level::Town, id.index(), geography.country_of(id)),
                _ => return Err("Choose a region or a city.".into()),
            };
            let locals = if level == Level::Region { &state.economy.regions } else { &state.economy.towns };
            let months = Months::new(world, country);
            let local = &state.governments.local;
            let laws: Vec<Value> = rules().laws_of(level).zip(local.of(rules(), level, at)).map(|(law, &byte)| json!({ "law": law.number, "value": value_of(law, byte) })).collect();
            let people = state.population.of_towns(towns.clone());
            // The cities of a region, by how many live there.
            let mut inside: Vec<usize> = if level == Level::Region { towns.clone().collect() } else { Vec::new() };
            inside.sort_by_key(|&town| std::cmp::Reverse(state.population.of(MunicipalityId::from_index(town))));
            let largest = &inside[..inside.len().min(12)];
            let usual: [i32; Service::COUNT] = std::array::from_fn(|at| {
                let sum: i32 = largest.iter().map(|&town| i32::from(state.society.towns[town].offer[at])).sum();
                sum / largest.len().max(1) as i32
            });
            let mayors: Vec<Value> = largest
                .iter()
                .map(|&town| {
                    let id = MunicipalityId::from_index(town);
                    let offer = &state.society.towns[town].offer;
                    // What a mayor asks for is what falls most behind the rest of the region.
                    let worst = (0..Service::COUNT)
                        .min_by_key(|&at| i32::from(offer[at]) - usual[at])
                        .unwrap_or(0);
                    json!({ "town": name(geography, Place::Municipality(id)), "approval": percent(world.approval_of(Place::Municipality(id))), "asks": worst,
                        "content": f64::from(state.society.towns[town].content) / 10.0,
                        "mayor": state.offices.holder(geography, Place::Municipality(id)).map(|(person, ..)| card(world, person)) })
                })
                .collect();
            Ok(json!({
                "place": name(geography, place), "people": people, "towns": towns.len(),
                "holder": state.offices.holder(geography, place).map(|(person, since, terms)| json!({ "person": card(world, person), "since": since.days(), "terms": terms })),
                "approval": percent(world.approval_of(place)), "revenue": months.here(locals.revenue[at] * 12), "spending": months.here(locals.spending[at] * 12),
                "debt": months.here(locals.debt[at]), "cash": months.here(locals.cash[at]), "effort": f64::from(locals.effort[at]) / 10.0,
                "servants": locals.spending[at] * 12 * 58 / 100 / state.economy.nations[country.index()].average_wage().max(1),
                "bond": (level == Level::Region).then(|| f64::from(local.bonds[at]) / 10.0), "laws": laws, "mayors": mayors,
                "choice": (level == Level::Town).then(|| state.society.towns[at].choice),
                "offers": offers(world, &towns), "country": country.0, "region": geography.municipalities.regions.get(towns.start).map(|region| region.0),
                "dollars": dollars(locals.revenue[at] * 12), "neighbourhoods": if level == Level::Town { quarters(world, at) } else { Vec::new() },
            }))
        })?
    }

    pub(crate) fn decisions(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let governments = &world.state().governments;
            let country = governments.me.as_ref().map(|me| me.country(world.geography()));
            json!({
                "decisions": governments.decisions.iter().rev().map(|one| json!({ "number": one.number, "day": one.day.days(), "act": serde_json::from_str::<Value>(&one.act).unwrap_or_default(),
                    "event": one.event.0, "metric": Metric::ALL.get(usize::from(one.metric)), "expected": one.expected, "months": one.months, "before": one.before, "seen": one.seen })).collect::<Vec<_>>(),
                "approval": country.map(|country| world.state().statistics.of(Series::Approval, Some(country)).iter().map(|&value| percent(value)).collect::<Vec<_>>()),
                "months": world.state().statistics.months().iter().map(|day| day.days()).collect::<Vec<_>>(),
            })
        })
    }

    /// The month that ended, for the summary: what the player did, what the world did alone and the accounts.
    pub(crate) fn month_of_mine(&self) -> Result<Value> {
        let play = self.play()?;
        let (from, to, country, me) = play.look(|world| {
            let (year, month, _) = world.today().parts();
            let to = sp_core::Date::new(year, month, 1).unwrap_or(world.today());
            let (year, month, _) = to.plus_days(-1).parts();
            let from = sp_core::Date::new(year, month, 1).unwrap_or(to);
            let me = world.state().governments.me.clone();
            let country = me
                .as_ref()
                .map(|me: &Me| me.country(world.geography()))
                .or_else(|| world.state().people.player().map(|player| world.state().people.country(player.person)));
            (from, to, country, me)
        })?;
        let country = country.ok_or("Nobody plays in this world.")?;
        let mine = |event: &sp_core::Event| (from..to).contains(&event.day) && event.place == Place::Country(country);
        let world_kinds = |kind: EventKind| {
            matches!(
                kind,
                EventKind::GovernmentFell
                    | EventKind::DebtDefaulted
                    | EventKind::RecessionBegan
                    | EventKind::ProtestsBegan
                    | EventKind::EpidemicBegan
                    | EventKind::FoodCrisis
                    | EventKind::EnergyCrisis
                    | EventKind::WorldCrisis
                    | EventKind::CompanyMerged
                    | EventKind::CompanyFailed
                    | EventKind::BanksRescued
            )
        };
        let abroad = |event: &sp_core::Event| {
            (from..to).contains(&event.day) && world_kinds(event.kind) && event.place != Place::Country(country)
        };
        let home = play.latest(400, |_, event| mine(event), |game| game.events_at(Place::Country(country), 200))?;
        let away = play.latest(
            400,
            |_, event| abroad(event),
            |game| {
                // The first days of a year have thousands of events, so the pages go back until the month begins.
                let (mut found, mut before) = (Vec::new(), sp_core::EventId(i64::MAX as u64));
                loop {
                    let page = game.events_of_countries(before, 2_000)?;
                    let Some((last, oldest)) = page.last() else { break };
                    before = *last;
                    let past = oldest.day < from;
                    found.extend(page.into_iter().filter(|(_, event)| abroad(event)));
                    if past {
                        break;
                    }
                }
                Ok(found)
            },
        )?;
        play.look(|world| {
            let governments = &world.state().governments;
            let government = governments.of(country);
            let nation = &world.state().economy.nations[country.index()];
            let months = Months::new(world, country);
            let describe = |list: &[(sp_core::EventId, sp_core::Event)], keep: &dyn Fn(&sp_core::Event) -> bool, most: usize| -> Vec<Value> {
                list.iter().filter(|(_, event)| keep(event)).take(most).map(|(id, event)| crate::record::describe(world, *id, event)).collect()
            };
            let mut next: Vec<Value> = government.bills.iter().map(|bill| json!({ "day": bill.due.days(), "law": bill.law, "stage": bill.stage })).collect();
            next.sort_by_key(|one| one["day"].as_i64());
            next.truncate(4);
            let approval = months.all(Series::Approval);
            json!({
                "from": from.days(), "to": to.plus_days(-1).days(), "country": country.0, "office": me.as_ref().map(|me| me.office.clone()),
                "decided": governments.decisions.iter().rev().filter(|one| (from..to).contains(&one.day)).take(6).map(|one| json!({ "day": one.day.days(),
                    "act": serde_json::from_str::<Value>(&one.act).unwrap_or_default(), "metric": Metric::ALL.get(usize::from(one.metric)), "expected": one.expected })).collect::<Vec<_>>(),
                "home": describe(&home, &mine, 5), "away": describe(&away, &abroad, 4),
                "approval": approval.iter().rev().take(13).rev().map(|&value| percent(value)).collect::<Vec<_>>(),
                "inside": government.parliament.inside(0), "inflation": percent(nation.inflation()),
                "inflationBefore": percent(months.ago(Series::Inflation, usize::from(months.count() > 1))),
                "came": months.here(nation.revenue()), "went": months.here(nation.nation_spending() + nation.interest()), "next": next,
                "crisis": government.crisis.map(|crisis| crisis.kind),
            })
        })
    }

    /// The player does something. A refusal is an answer, with its reason, and not a mistake of the interface.
    pub(crate) fn act(&self, arguments: &Value) -> Result<Value> {
        let act: Act = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let play = self.play()?;
        let done = play.change(|world| world.act(&act))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            // Strength is the one thing that comes back alone, so how much is missing is worth saying.
            Err(why) => json!({ "refused": why, "needs": act.price(), "has": play.look(strength)? }),
        })
    }
}

/// How much strength the player has left, out of 100.
fn strength(world: &World) -> i64 {
    world.state().governments.me.as_ref().map_or(0, |me| me.capital / 1000)
}

fn values_today(world: &World, country: CountryId, law: &Law) -> Vec<i64> {
    let governments = &world.state().governments;
    let place = governments.me.as_ref().filter(|me| me.level() == law.level).map(|me| me.place);
    let local = |level: Level, at: usize| {
        let line = rules().laws_of(level).position(|line| line.number == law.number).unwrap_or(0);
        vec![value_of(law, governments.local.of(rules(), level, at)[line])]
    };
    match place {
        Some(Place::Region(id)) => local(Level::Region, id.index()),
        Some(Place::Municipality(id)) => local(Level::Town, id.index()),
        _ if law.level == Level::Nation => governments.of(country).values(law),
        _ => law::starting(law),
    }
}

fn candidate(world: &World, one: &sp_government::act::Candidate) -> Value {
    let traits = world.state().people.traits(world.geography(), world.seed(), one.person);
    let skill = sp_government::run::skill_for(rules(), one.body, &traits)
        .saturating_add(if one.party.is_none() { 14 } else { 0 })
        .min(100);
    json!({ "body": one.body, "person": card(world, one.person), "party": one.party, "skill": skill, "honesty": traits.nature[1], "loyalty": traits.nature[5],
        "profession": traits.profession, "beliefs": traits.beliefs })
}

fn offers(world: &World, towns: &std::ops::Range<usize>) -> Vec<f64> {
    let state = world.state();
    let mut sums = [0_i64; Service::COUNT];
    let mut people = 0;
    for town in towns.clone() {
        let count = state.population.of(MunicipalityId::from_index(town)) as i64;
        people += count;
        for (sum, &offer) in sums.iter_mut().zip(&state.society.towns[town].offer) {
            *sum += count * i64::from(offer);
        }
    }
    sums.iter().map(|&sum| percent(ratio(sum, people.max(1) * 1000))).collect()
}

/// The places inside a city, from the largest.
fn quarters(world: &World, town: usize) -> Vec<Value> {
    let mut places = world.locality_populations(MunicipalityId::from_index(town));
    places.sort_by_key(|&(place, people)| (std::cmp::Reverse(people), place));
    let names = &world.geography().localities.names;
    places.iter().take(8).map(|&(place, people)| json!({ "name": names[place.index()], "people": people })).collect()
}
