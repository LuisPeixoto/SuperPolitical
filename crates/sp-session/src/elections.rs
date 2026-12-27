//! What the screens of politics show: races, voters, campaigns, the career of the player and movements.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::random::stream;
use sp_core::{CountryId, Date, MunicipalityId, ONE, PersonId, Place, Random, RegionId, ratio, scale};
use sp_elections::career::{Career, Debate, Founding, Press};
use sp_elections::race::Candidate;
use sp_elections::voters::{self, Runner, Unit};
use sp_elections::{CROWDS, Elections, Race, Seat, Step, election_rules, movement, step};
use sp_engine::World;
use sp_government::View;
use sp_people::{GROUPS, Group, Sex, traits};
use sp_politics::system::{self, HouseKind};
use sp_society::mood::Crowd;

use crate::economy::{Months, OfCountry, alive};
use crate::figures::percent;
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct VoteOf {
    country: u32,
    race: Option<u32>,
}

#[derive(Deserialize)]
pub struct ElectorateOf {
    country: u32,
    /// `income`, `age`, `school`, `region` or `work`.
    by: String,
    /// Which voter to see up close.
    #[serde(default)]
    voter: u32,
}

pub fn rules() -> Value {
    json!(election_rules())
}

fn seat_line(world: &World, race: &Race) -> Value {
    json!({
        "number": race.number, "seat": race.seat, "place": name(world.geography(), race.place), "day": race.day.days(), "next": race.next().days(),
        "starts": race.starts.days(), "open": race.is_open(world.today()), "you": race.you, "winner": race.winner.map(|at| card(world, race.candidates[usize::from(at)].person)),
        "yours": race.won_by_you(),
    })
}

fn candidate(world: &World, race: &Race, at: usize, one: &Candidate, months: &Months<'_>) -> Value {
    let parliament = &world.state().governments.nations[race.country.index()].parliament;
    let party = one.party.and_then(|party| parliament.parties.get(usize::from(party)));
    let holder =
        world.state().offices.holder(world.geography(), race.place).is_some_and(|(person, ..)| person == one.person);
    json!({
        "at": at, "person": card(world, one.person), "party": one.party, "kind": party.map(|party| party.kind), "you": race.you == Some(at as u8),
        "economy": one.economy, "customs": one.customs, "fame": f64::from(one.fame) / 10.0, "holds": holder, "spent": months.here(one.spent),
        "inside": party.is_some_and(|party| party.inside),
    })
}

fn rounds(world: &World, race: &Race) -> Vec<Value> {
    let geography = world.geography();
    let first = geography.regions_of(race.country).start;
    race.rounds
        .iter()
        .map(|round| {
            let valid: u64 = round.votes.iter().sum();
            let all = valid + round.blank + round.absent;
            let share = |votes: u64, of: u64| percent(ratio(votes as i64, of.max(1) as i64));
            let mut regions: Vec<Value> = round
                .regions
                .iter()
                .enumerate()
                .filter(|(_, votes)| votes.iter().any(|&votes| votes > 0))
                .map(|(at, votes)| {
                    let sum: u64 = votes.iter().map(|&votes| u64::from(votes)).sum();
                    let best = (0..votes.len()).max_by_key(|&at| votes[at]).unwrap_or(0);
                    json!({ "place": name(geography, Place::Region(RegionId::from_index(first + at))), "votes": sum, "best": round.runners[best],
                        "shares": votes.iter().map(|&votes| share(votes.into(), sum)).collect::<Vec<_>>() })
                })
                .collect();
            regions.sort_by_key(|row| std::cmp::Reverse(row["votes"].as_u64()));
            // The largest towns, where the office is not of the whole country.
            let mut towns: Vec<(usize, u8, u16, u64)> = round
                .towns
                .iter()
                .enumerate()
                .map(|(at, &(best, share))| {
                    let town = round.first as usize + at;
                    (town, round.runners[usize::from(best)], share, world.state().population.of(MunicipalityId::from_index(town)))
                })
                .collect();
            towns.sort_by_key(|&(town, .., people)| (std::cmp::Reverse(people), town));
            json!({
                "day": round.day.days(), "runners": round.runners, "votes": round.votes, "blank": round.blank, "absent": round.absent,
                "shares": round.votes.iter().map(|&votes| share(votes, valid)).collect::<Vec<_>>(), "blankShare": share(round.blank, valid + round.blank),
                "absentShare": share(round.absent, all), "regions": regions, "line": round.line,
                "crowds": round.crowds.iter().map(|row| {
                    let sum: u64 = row.iter().map(|&votes| u64::from(votes)).sum();
                    row.iter().map(|&votes| share(votes.into(), sum)).collect::<Vec<_>>()
                }).collect::<Vec<_>>(),
                "towns": towns.iter().take(12).map(|&(town, best, share, people)| json!({ "place": name(geography, Place::Municipality(MunicipalityId::from_index(town))),
                    "best": best, "share": f64::from(share) / 10.0, "people": people })).collect::<Vec<_>>(),
                "counted": round.towns.len(),
            })
        })
        .collect()
}

/// Where the votes of who is out would go, from how close their ideas are, in hundredths.
fn moves(race: &Race) -> Option<Value> {
    let (first, standing) = (race.rounds.first()?, race.standing());
    if race.runoff.is_none() || standing.len() != 2 {
        return None;
    }
    let out = (0..first.runners.len())
        .filter(|&at| !standing.contains(&first.runners[at]))
        .max_by_key(|&at| first.votes[at])?;
    let from = &race.candidates[usize::from(first.runners[out])];
    let close = |at: u8| {
        let to = &race.candidates[usize::from(at)];
        let far = (i64::from(from.economy) - i64::from(to.economy)).abs() * 6
            + (i64::from(from.customs) - i64::from(to.customs)).abs() * 4;
        (1_000 - far).max(60)
    };
    let (a, b, none) = (close(standing[0]), close(standing[1]), 320);
    let all = a + b + none;
    Some(
        json!({ "from": first.runners[out], "to": [[standing[0], a * 100 / all], [standing[1], b * 100 / all]], "blank": none * 100 / all }),
    )
}

fn race_detail(world: &World, race: &Race) -> Value {
    let geography = world.geography();
    let months = Months::new(world, race.country);
    let government = &world.state().governments.nations[race.country.index()];
    let rule = system::system(&geography.country(race.country).code);
    let coming = government.elected.as_ref().map(|seats| &seats[0]).filter(|_| race.seat() == Seat::Head);
    let own =
        race.mine.map(|mine| json!({ "votes": mine.votes, "rank": mine.rank, "won": mine.won, "seats": mine.seats }));
    let mut line = seat_line(world, race);
    line["candidates"] = json!(
        race.candidates
            .iter()
            .enumerate()
            .map(|(at, one)| candidate(world, race, at, one, &months))
            .collect::<Vec<_>>()
    );
    line["polls"] = json!(race.polls.iter().map(|poll| json!({ "day": poll.day.days(), "institute": poll.institute, "sample": poll.sample,
        "shares": poll.shares.iter().map(|&share| f64::from(share) / 10.0).collect::<Vec<_>>(), "undecided": f64::from(poll.undecided) / 10.0,
        // Two deviations of a sample at a half.
        "margin": 100.0 / f64::from(poll.sample).sqrt() })).collect::<Vec<_>>());
    line["rounds"] = json!(rounds(world, race));
    line["best"] = json!(race.winner);
    line["mine"] = json!(own);
    line["allies"] = json!(race.allies);
    line["recount"] = json!(race.recount);
    line["moves"] = json!(moves(race));
    line["house"] = json!(coming.map(|seats| {
        let people = sp_elections::voters::regions(&world.view(), race.country);
        let votes: u64 = race.rounds.first().map_or(0, |round| round.votes.iter().sum());
        json!({ "seats": seats, "quota": votes / u64::from(seats.iter().sum::<u16>()).max(1), "regions": people.len() })
    }));
    line["parties"] = json!(government.parliament.parties.iter().map(|party| party.kind).collect::<Vec<_>>());
    line["system"] = json!({ "head": format!("{:?}", rule.head), "house": match rule.house.kind { HouseKind::Proportional => "proportional", HouseKind::Majority => "majority",
        HouseKind::Mixed => "mixed" }, "turnout": rule.turnout, "duty": rule.duty, "threshold": rule.house.threshold as f64 / 100.0 });
    line["event"] = json!(race.event.0);
    line
}

/// Everybody who would run for the country today, to ask what people think without waiting for a vote.
struct Imagined {
    race: Race,
    /// Which of them are shown: the player or who governs, and the two strongest of the others.
    shown: Vec<usize>,
}

fn imagine(world: &World, country: CountryId) -> Option<Imagined> {
    let state = world.state();
    let elections = &state.elections;
    let real = elections
        .races
        .iter()
        .rev()
        .find(|race| {
            race.country == country && race.you.is_some() && race.seat().governs() && race.is_open(world.today())
        })
        .or_else(|| {
            elections
                .races
                .iter()
                .rev()
                .find(|race| race.country == country && race.seat() == Seat::Head && race.is_open(world.today()))
        });
    let race = match real {
        Some(race) => race.clone(),
        None => {
            let government = &state.governments.nations[country.index()];
            let regions = world.geography().regions_of(country).len();
            let place = Place::Country(country);
            let holder = state.offices.holder(world.geography(), place).map(|(person, ..)| person);
            let candidates: Vec<Candidate> = government
                .parliament
                .parties
                .iter()
                .enumerate()
                .filter_map(|(at, party)| {
                    let own = government.head == Some(at as u8);
                    let person = if own { holder.or(party.leader) } else { party.leader }?;
                    Some(Candidate {
                        person,
                        party: Some(at as u8),
                        economy: party.economy,
                        customs: party.customs,
                        base: party.liked,
                        record: if own {
                            100
                        } else if party.inside {
                            20
                        } else {
                            -35
                        },
                        fame: if own { 700 } else { 420 },
                        push: vec![0; CROWDS],
                        local: vec![0; regions],
                        money: 0,
                        spent: 0,
                    })
                })
                .collect();
            if candidates.is_empty() {
                return None;
            }
            let you = elections
                .career
                .as_ref()
                .and_then(|career| candidates.iter().position(|one| one.person == career.person));
            Race {
                number: u32::MAX,
                seat: Seat::Head as u8,
                country,
                place,
                day: world.today().plus_days(400),
                runoff: None,
                starts: world.today().plus_days(500),
                candidates,
                you: you.map(|at| at as u8),
                polls: Vec::new(),
                rounds: Vec::new(),
                winner: None,
                mine: None,
                allies: Vec::new(),
                recount: None,
                event: sp_core::EventId(0),
            }
        }
    };
    let (among, count) = race.today(&world.view());
    let mut order: Vec<usize> = (0..among.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(count.votes[at]));
    let first = race
        .you
        .map(usize::from)
        .or_else(|| race.candidates.iter().position(|one| one.record == 100))
        .unwrap_or(usize::from(among[order[0]]));
    let mut shown = vec![first];
    shown.extend(order.into_iter().map(|at| usize::from(among[at])).filter(|&at| at != first).take(2));
    Some(Imagined { race, shown })
}

/// A part of the voters: its name, how many they are and how they would vote.
struct Slice {
    id: Value,
    people: i64,
    votes: Vec<i64>,
    crowds: [i64; CROWDS],
}

fn slices(world: &World, imagined: &Imagined, by: &str) -> Vec<Slice> {
    let view = world.view();
    let race = &imagined.race;
    let climate = voters::climate(&view, race.country);
    let among: Vec<u8> = (0..race.candidates.len() as u8).collect();
    let runners = race.runners(&among);
    let units = race.units(&view, false);
    let of_unit = |unit: &Unit, crowds: &[i64; CROWDS]| -> Vec<i64> {
        let mut votes = vec![0; runners.len()];
        for (crowd, &people) in crowds.iter().enumerate().filter(|(_, people)| **people > 0) {
            for (votes, share) in votes.iter_mut().zip(voters::shares(unit, &climate, crowd, &runners, &[])) {
                *votes += scale(people, share, ONE);
            }
        }
        votes
    };
    let add = |into: &mut Slice, votes: Vec<i64>, crowds: &[i64; CROWDS]| {
        into.votes.iter_mut().zip(votes).for_each(|(a, b)| *a += b);
        into.crowds.iter_mut().zip(crowds).for_each(|(a, &b)| *a += b);
        into.people += crowds.iter().sum::<i64>();
    };
    let empty = |id: Value| Slice { id, people: 0, votes: vec![0; runners.len()], crowds: [0; CROWDS] };
    if by == "region" || by == "work" {
        let first = world.geography().regions_of(race.country).start;
        let mut all: Vec<Slice> = if by == "work" {
            (0..CROWDS).map(|crowd| empty(json!(crowd))).collect()
        } else {
            units
                .iter()
                .map(|unit| empty(name(world.geography(), Place::Region(RegionId::from_index(first + unit.region)))))
                .collect()
        };
        for (at, unit) in units.iter().enumerate() {
            if by == "work" {
                for (crowd, slice) in all.iter_mut().enumerate() {
                    let mut only = [0; CROWDS];
                    only[crowd] = unit.voters[crowd];
                    add(slice, of_unit(unit, &only), &only);
                }
            } else {
                add(&mut all[at], of_unit(unit, &unit.voters), &unit.voters);
            }
        }
        all.retain(|slice| slice.people > 0);
        all.sort_by_key(|slice| std::cmp::Reverse(slice.people));
        if by == "region" {
            all.truncate(10);
        }
        return all;
    }
    // The groups the population is counted in say age, income and school.
    let society = &world.state().society.climates[race.country.index()];
    let workers: i64 = [Crowd::Formal, Crowd::Informal, Crowd::Servant, Crowd::Farmer]
        .iter()
        .map(|&crowd| society.sizes[crowd.index()])
        .sum();
    let share = |crowd: Crowd| ratio(society.sizes[crowd.index()], workers.max(1));
    let groups = match race.place {
        Place::Region(id) => world.state().population.groups_in(world.geography().municipalities_of_region(id)),
        Place::Municipality(id) => world.state().population.groups_of(id),
        _ => world.state().population.groups_in(world.geography().municipalities_of(race.country)),
    };
    let mut sums = [0_i64; GROUPS];
    groups.iter().enumerate().for_each(|(at, &count)| sums[at % GROUPS] += i64::from(count));
    // One place that thinks like the average of all of them.
    let whole: i64 = units.iter().map(Unit::all).sum::<i64>().max(1);
    let mean =
        |of: &dyn Fn(&Unit) -> i64| units.iter().map(|unit| of(unit) * unit.all() / 1_000).sum::<i64>() * 1_000 / whole;
    let average = Unit {
        region: usize::MAX,
        entity: 0,
        voters: [0; CROWDS],
        shift: [mean(&|unit| unit.shift[0]), mean(&|unit| unit.shift[1])],
        content: mean(&|unit| unit.content),
    };
    let count = match by {
        "age" => 4,
        "school" => 2,
        _ => 3,
    };
    let mut all: Vec<Slice> = (0..count).map(|at| empty(json!(at))).collect();
    for (at, &people) in sums.iter().enumerate() {
        let group = Group::at(at);
        if group.age == 0 || people == 0 {
            continue;
        }
        let slot = match by {
            "age" => group.age - 1,
            "school" => usize::from(group.schooled),
            _ => group.income,
        };
        let crowds = voters::crowds_of_group(at, people, share(Crowd::Farmer), share(Crowd::Servant));
        add(&mut all[slot], of_unit(&average, &crowds), &crowds);
    }
    all
}

fn founding(one: &Founding, months: &Months<'_>) -> Value {
    json!({ "name": one.name, "short": one.short, "motto": one.motto, "symbol": one.symbol, "color": one.color, "economy": one.economy, "customs": one.customs,
        "flags": one.flags, "monthly": months.here(one.monthly), "monthlyCents": one.monthly, "signed": one.signed.min(one.needed), "needed": one.needed, "since": one.since.days() })
}

fn debate(one: &Debate) -> Value {
    json!({ "day": one.day.days(), "questions": one.questions, "done": one.done, "calm": f64::from(one.calm) / 10.0,
        "line": one.line.iter().map(|row| row.iter().map(|&score| f64::from(score) / 10.0).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "said": one.said.iter().map(|said| json!({ "question": said.question, "choice": said.choice, "right": said.right, "points": said.points })).collect::<Vec<_>>() })
}

fn press(world: &World, career: &Career, one: &Press) -> Value {
    json!({ "day": one.day.days(), "questions": one.questions, "done": one.done, "tension": f64::from(one.tension) / 10.0,
        "said": one.said.iter().map(|said| json!({ "question": said.question, "choice": said.choice, "right": said.right, "points": said.points })).collect::<Vec<_>>(),
        "journalists": career.journalists.iter().map(|&person| card(world, person)).collect::<Vec<_>>() })
}

fn name_of(world: &World, one: &sp_government::act::Candidate, skill: usize) -> Value {
    let traits = world.state().people.traits(world.geography(), world.seed(), one.person);
    json!({ "body": one.body, "person": card(world, one.person), "party": one.party, "skill": traits.skills[skill], "honesty": traits.nature[1],
        "loyalty": traits.nature[5], "profession": traits.profession, "beliefs": traits.beliefs })
}

/// The offices of a career, with what each one asks for (PER-06).
fn ladder(view: &View<'_>, elections: &Elections, world: &World) -> Vec<Value> {
    let Some(career) = &elections.career else { return Vec::new() };
    let governments = &world.state().governments;
    let country = career.country(view.geography);
    let weights = elections.weights(view, country);
    Seat::ALL
        .into_iter()
        .map(|seat| {
            let place = seat.place(view, career.home);
            let known = career.known(view.geography, place, &weights);
            let rule = seat.tier().rule(&view.geography.country(country).offices);
            let may = elections.may_run(view, governments, seat);
            json!({
                "seat": seat as u8, "id": seat.id(), "place": name(view.geography, place), "known": known as f64 / 10.0, "asks": seat.known() as f64 / 10.0,
                "least": sp_government::rules().office(seat.id()).map(|office| office.least), "vote": rule.vote.map(|vote| vote.after(view.day).days()),
                "limit": rule.limit, "now": governments.me.as_ref().is_some_and(|me| me.office == seat.id()), "refused": may.err(),
                "held": career.held.iter().rev().find(|held| held.seat == seat as u8).map(|held| json!({ "won": held.won, "from": held.from.days() })),
            })
        })
        .collect()
}

impl Session {
    /// The races of a country, and one of them from close: the one that was asked for, the one of the player or the most important.
    pub(crate) fn vote(&self, of: VoteOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let races: Vec<&Race> = world.state().elections.races.iter().filter(|race| race.country == country).collect();
            let today = world.today();
            let chosen = of
                .race
                .and_then(|number| races.iter().find(|race| race.number == number))
                .or_else(|| races.iter().rev().find(|race| race.you.is_some() && (race.is_open(today) || today.days() - race.next().days() < 90)))
                .or_else(|| races.iter().rev().find(|race| race.seat() == Seat::Head && !race.rounds.is_empty()))
                .or_else(|| races.last());
            Ok(json!({
                "place": name(world.geography(), Place::Country(country)), "races": races.iter().rev().map(|race| seat_line(world, race)).collect::<Vec<_>>(),
                "race": chosen.map(|race| race_detail(world, race)),
            }))
        })?
    }

    /// How each part of the voters sees who runs, and why (ELE-04, ELE-05).
    pub(crate) fn electorate(&self, of: ElectorateOf) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (view, geography) = (world.view(), world.geography());
            let imagined = imagine(world, country).ok_or("Nobody asks for votes here.")?;
            let race = &imagined.race;
            let months = Months::new(world, country);
            let climate = voters::climate(&view, country);
            let society = &world.state().society.climates[country.index()];
            let slices = slices(world, &imagined, &of.by);
            let promises = &election_rules().campaign.promises;
            // What each crowd misses the most, among what a promise can answer.
            let wants = |crowds: &[i64; CROWDS]| {
                promises
                    .iter()
                    .enumerate()
                    .max_by_key(|(at, promise)| (promise.moods.0.iter().zip(crowds).map(|(&points, &people)| points * (people / 1_000)).sum::<i64>(), std::cmp::Reverse(*at)))
                    .map(|(at, _)| at)
            };
            let mood = |crowds: &[i64; CROWDS]| {
                let all: i64 = crowds.iter().sum::<i64>().max(1);
                crowds.iter().zip(&climate.mood).map(|(&people, &mood)| people / 1_000 * mood).sum::<i64>() * 1_000 / all
            };
            let rows: Vec<Value> = slices
                .iter()
                .map(|slice| {
                    let all = slice.votes.iter().sum::<i64>().max(1);
                    json!({ "id": slice.id, "people": slice.people, "shares": imagined.shown.iter().map(|&at| percent(ratio(slice.votes[at], all))).collect::<Vec<_>>(),
                        "mood": mood(&slice.crowds) as f64 / 10.0, "promise": wants(&slice.crowds),
                        "crowd": (0..CROWDS).max_by_key(|&crowd| slice.crowds[crowd]) })
                })
                .collect();
            // Why the crowds vote for the first one, or do not, by how many they are.
            let among: Vec<u8> = (0..race.candidates.len() as u8).collect();
            let runners = race.runners(&among);
            let units = race.units(&view, false);
            let me: &Runner<'_> = &runners[imagined.shown[0]];
            let mut sums = [[0_i64; 2]; 4];
            for unit in &units {
                for crowd in 0..CROWDS {
                    let why = voters::why(unit, &climate, crowd, me);
                    let people = unit.voters[crowd] / 1_000;
                    for (sum, points) in sums.iter_mut().zip([why.ideas, why.life, why.fame, why.campaign]) {
                        sum[usize::from(points < 0)] += points.abs() * people;
                    }
                }
            }
            let base = me.base / 2_500 * units.iter().map(Unit::all).sum::<i64>() / 1_000 / 10;
            let reasons = |side: usize| {
                let all: i64 = sums.iter().map(|sum| sum[side]).sum::<i64>() + if side == 0 { base } else { 0 };
                let mut list: Vec<Value> = ["ideas", "life", "fame", "campaign"].iter().zip(&sums).map(|(id, sum)| json!({ "id": id, "weight": percent(ratio(sum[side], all.max(1))) })).collect();
                if side == 0 {
                    list.push(json!({ "id": "party", "weight": percent(ratio(base, all.max(1))) }));
                }
                list.retain(|one| one["weight"].as_f64().is_some_and(|weight| weight >= 1.0));
                list.sort_by(|a, b| b["weight"].as_f64().partial_cmp(&a["weight"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
                list
            };
            let rule = system::system(&geography.country(country).code);
            let voters_all: i64 = units.iter().map(Unit::all).sum();
            let turnout: Vec<Value> = (0..CROWDS)
                .map(|crowd| json!({ "crowd": crowd, "turnout": percent(voters::turnout(rule, &climate, crowd)), "people": units.iter().map(|unit| unit.voters[crowd]).sum::<i64>() }))
                .collect();
            Ok(json!({
                "place": name(geography, race.place), "voters": voters_all, "towns": geography.municipalities_of(country).len(), "seat": race.seat,
                "real": race.number != u32::MAX, "race": race.number, "rows": rows,
                "shown": imagined.shown.iter().map(|&at| candidate(world, race, at, &race.candidates[at], &months)).collect::<Vec<_>>(),
                "why": reasons(0), "whyNot": reasons(1), "turnout": turnout, "trust": society.trust as f64 / 10.0,
                "polls": race.polls.iter().map(|poll| json!({ "day": poll.day.days(), "institute": poll.institute, "sample": poll.sample, "margin": 100.0 / f64::from(poll.sample).sqrt(),
                    "undecided": f64::from(poll.undecided) / 10.0, "shares": imagined.shown.iter().map(|&at| f64::from(poll.shares[at]) / 10.0).collect::<Vec<_>>() })).collect::<Vec<_>>(),
                "voter": self::voter(world, &imagined, &units, of.voter, &months),
            }))
        })?
    }

    pub(crate) fn career(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let (view, geography) = (world.view(), world.geography());
            let elections = &world.state().elections;
            let career = elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let country = career.country(geography);
            let months = Months::new(world, country);
            let first = geography.regions_of(country).start;
            let nation = &world.state().economy.nations[country.index()];
            let adults: i64 = world.state().society.climates[country.index()].sizes.iter().sum();
            let rule = system::system(&geography.country(country).code);
            let mut regions: Vec<Value> = career
                .regions
                .iter()
                .enumerate()
                .map(|(at, &known)| json!({ "place": name(geography, Place::Region(RegionId::from_index(first + at))), "known": f64::from(known) / 10.0 }))
                .collect();
            regions.sort_by(|a, b| b["known"].as_f64().partial_cmp(&a["known"].as_f64()).unwrap_or(std::cmp::Ordering::Equal));
            let held = |held: &sp_elections::career::Held| {
                json!({ "seat": held.seat, "place": name(geography, held.place), "from": held.from.days(), "to": held.to.map(Date::days), "votes": held.votes, "won": held.won })
            };
            let transition = career.transition.as_ref().map(|one| {
                let race = elections.race(one.race);
                json!({ "race": one.race, "seat": one.seat, "starts": one.starts.days(), "leaves": one.leaves.map(|person| card(world, person)),
                    "names": one.names.iter().map(|name| transition_name(world, name)).collect::<Vec<_>>(), "picks": one.picks.iter().map(|name| transition_name(world, name)).collect::<Vec<_>>(),
                    "first": one.first, "helps": f64::from(one.helps) / 10.0, "asked": one.asked, "share": race.map(|race| percent(race.share(race.you.unwrap_or(0)))),
                    "rounds": race.map(|race| race.rounds.len()) })
            });
            let fall = career.falls.iter().rev().find(|fall| !fall.seen).or(career.falls.last()).map(|fall| {
                json!({ "kind": fall.kind, "seat": fall.seat, "place": name(geography, fall.place), "day": fall.day.days(), "event": fall.event.0, "race": fall.race, "seen": fall.seen })
            });
            Ok(json!({
                "person": card(world, career.person), "country": country.0, "home": name(geography, Place::Municipality(career.home)), "town": f64::from(career.town) / 10.0,
                "regions": regions, "opinion": career.opinion, "party": career.party, "leads": career.leads, "hold": f64::from(career.hold) / 10.0, "joined": career.joined.days(),
                "strength": career.strength as f64 / 1000.0, "savings": months.here(career.savings), "savingsCents": career.savings, "ladder": ladder(&view, elections, world),
                "held": career.held.iter().rev().map(held).collect::<Vec<_>>(), "fall": fall, "court": crate::institutions::condemned(world, career.person), "transition": transition, "promised": career.promised, "judged": career.judged.map(Date::days),
                "founding": career.founding.as_ref().map(|one| founding(one, &months)), "founded": career.founded.as_ref().map(|one| founding(one, &months)),
                "press": career.press.as_ref().map(|one| press(world, career, one)), "wage": months.here(nation.average_wage() / 12),
                "partyNeeds": { "signatures": (adults * rule.signatures / 1000).max(300), "cost": months.here(adults / 40 + 100_000), "each": months.here(40) },
                "each": months.here(1), "campaign": career.campaign.as_ref().map(|campaign| campaign.race),
                "led": elections.movements.iter().find(|one| one.led).map(|one| one.number),
            }))
        })?
    }

    pub(crate) fn campaign(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let (view, geography) = (world.view(), world.geography());
            let elections = &world.state().elections;
            let career = elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let Some(campaign) = &career.campaign else { return Ok(Value::Null) };
            let race = elections.race(campaign.race).ok_or("This race is over.")?;
            let country = career.country(geography);
            let months = Months::new(world, country);
            let parliament = &world.state().governments.nations[country.index()].parliament;
            let first = geography.regions_of(country).start;
            let roles = &election_rules().campaign.roles;
            // What an internal poll would say in each region, for the player and for the strongest of the others.
            let among = race.standing();
            let runners = race.runners(&among);
            let climate = voters::climate(&view, country);
            let rule = system::system(&geography.country(country).code);
            let units = race.units(&view, false);
            let mut sum = voters::Count::default();
            let you = race.you.and_then(|you| among.iter().position(|&at| at == you)).unwrap_or(0);
            let counts: Vec<voters::Count> = units.iter().map(|unit| voters::count(unit, rule, &climate, &runners, &[])).collect();
            counts.iter().for_each(|count| sum.add(count));
            let rival = (0..among.len()).filter(|&at| at != you).max_by_key(|&at| sum.votes[at]);
            let share = |count: &voters::Count, at: usize| percent(ratio(count.votes[at] as i64, count.votes.iter().sum::<u64>().max(1) as i64));
            let mut regions: Vec<(i64, Value)> = units
                .iter()
                .zip(&counts)
                .filter(|(unit, _)| unit.all() > 0)
                .map(|(unit, count)| {
                    let place = match race.place {
                        Place::Country(_) => Place::Region(RegionId::from_index(first + unit.region)),
                        _ => Place::Municipality(MunicipalityId(unit.entity)),
                    };
                    (unit.all(), json!({ "region": unit.region, "place": name(geography, place), "voters": unit.all(), "you": share(count, you), "rival": rival.map(|at| share(count, at)),
                        "effort": campaign.effort.get(unit.region) }))
                })
                .collect();
            regions.sort_by_key(|(people, _)| std::cmp::Reverse(*people));
            regions.truncate(30);
            // Who would never vote for the player: far in ideas, and with the memory of who governs.
            let me = &runners[you];
            let (mut against, mut all) = (0_i64, 0_i64);
            for unit in &units {
                for crowd in 0..CROWDS {
                    let why = voters::why(unit, &climate, crowd, me);
                    against += unit.voters[crowd] * (34 - (why.ideas + why.life + why.campaign / 3) / 3).clamp(6, 85) / 100;
                    all += unit.voters[crowd];
                }
            }
            // Partners are the leaders of parties that think alike.
            let own = career.party.map(usize::from);
            let partners: Vec<Value> = parliament
                .parties
                .iter()
                .enumerate()
                .filter(|&(at, party)| Some(at) != own && own.is_some_and(|own| party.close_to(&parliament.parties[own]) >= 58))
                .filter_map(|(at, party)| Some(json!({ "person": card(world, party.leader?), "party": at, "kind": party.kind, "liked": percent(party.liked) })))
                .collect();
            Ok(json!({
                "race": campaign.race, "seat": race.seat, "place": name(geography, race.place), "day": race.next().days(), "runoff": race.runoff.is_some(), "since": campaign.since.days(),
                "tone": campaign.tone, "color": campaign.color, "slogan": campaign.slogan, "vice": campaign.vice.map(|vice| json!({ "person": card(world, vice.person), "party": vice.party })),
                "partners": partners, "team": campaign.team.iter().zip(roles).map(|(person, role)| person.map(|person| {
                    let traits = world.state().people.traits(geography, world.seed(), person);
                    json!({ "person": card(world, person), "skill": traits.skills[role.skill] })
                })).collect::<Vec<_>>(),
                "names": campaign.names.iter().map(|one| name_of(world, one, roles[usize::from(one.body)].skill)).collect::<Vec<_>>(),
                "promises": campaign.promises, "split": campaign.split, "cash": months.here(campaign.cash), "raised": campaign.raised.map(|cents| months.here(cents)),
                "spent": months.here(campaign.spent), "limit": months.here(campaign.limit), "fined": months.here(campaign.fined), "hidden": campaign.hidden > 0,
                "offers": campaign.offers.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "amount": months.here(one.amount), "legal": one.legal, "until": one.until.days() })).collect::<Vec<_>>(),
                "agenda": campaign.agenda.iter().map(|stop| json!({ "day": stop.day.days(), "kind": stop.kind, "place": name(geography, Place::Region(RegionId::from_index(first + stop.region as usize))) })).collect::<Vec<_>>(),
                "auto": campaign.auto, "tired": campaign.tired, "push": campaign.push, "debates": campaign.debates.iter().map(debate).collect::<Vec<_>>(),
                "share": share(&sum, you), "rival": rival.map(|at| usize::from(among[at])), "rivalShare": rival.map(|at| share(&sum, at)), "against": percent(ratio(against, all.max(1))),
                "regions": regions.into_iter().map(|(_, row)| row).collect::<Vec<_>>(), "knows": world.state().people.traits(geography, world.seed(), career.person).skills,
                "helps": months.here(campaign.limit / 60), "asks": months.here(campaign.limit / 200), "poll": race.polls.last().map(|poll| poll.day.days()),
            }))
        })?
    }

    pub(crate) fn movements(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let (view, geography) = (world.view(), world.geography());
            let elections = &world.state().elections;
            let career = elections.career.as_ref();
            let beliefs = career.map(|career| view.traits(career.person).beliefs);
            let first = geography.regions_of(country).start;
            let list: Vec<Value> = elections
                .movements
                .iter()
                .filter(|one| one.country == country)
                .map(|one| {
                    let cause = election_rules().cause(one.cause);
                    json!({ "number": one.number, "cause": one.cause, "name": one.name, "strength": one.strength as f64 / 10.0, "people": one.people, "stage": one.stage,
                        "since": one.since.days(), "bond": one.bond as f64 / 10.0, "led": one.led, "event": one.event.0,
                        "close": cause.zip(beliefs).map(|(cause, beliefs)| movement::closeness(cause, &beliefs) as f64 / 10.0),
                        "reason": cause.map(|cause| movement::reason(&view, country, cause)) })
                })
                .collect();
            let causes: Vec<Value> = election_rules()
                .causes
                .iter()
                .map(|cause| json!({ "number": cause.number, "reason": movement::reason(&view, country, cause), "taken": elections.movements.iter().any(|one| one.country == country && one.cause == cause.number) }))
                .collect();
            let led = elections.movements.iter().find(|one| one.led || career.is_some());
            let own = career.map(|career| career.regions.iter().map(|&known| i64::from(known)).collect::<Vec<_>>());
            // How many would come, with nothing spent and with all the savings.
            let crowds: Vec<Value> = led
                .zip(own)
                .filter(|_| career.is_some_and(|career| career.country(geography) == country))
                .map(|(one, known)| {
                    known
                        .iter()
                        .enumerate()
                        .map(|(region, &known)| {
                            json!({ "region": region, "place": name(geography, Place::Region(RegionId::from_index(first + region))),
                                "none": step::crowd_of(&view, country, region, one, known, 0), "all": step::crowd_of(&view, country, region, one, known, career.map_or(0, |career| career.savings)) })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let climate = &world.state().society.climates[country.index()];
            Ok(json!({
                "place": name(geography, Place::Country(country)), "movements": list, "causes": causes, "crowds": crowds, "trust": climate.trust as f64 / 10.0,
                "governs": world.state().governments.me.as_ref().is_some_and(|me| me.governs(sp_government::rules())),
                "mine": career.is_some_and(|career| career.country(geography) == country),
            }))
        })?
    }

    /// The player does something for a campaign, a party or a cause. A refusal is an answer, with its reason.
    pub(crate) fn take_step(&self, arguments: &Value) -> Result<Value> {
        let step: Step = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.step(&step))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }
}

fn transition_name(world: &World, one: &sp_government::act::Candidate) -> Value {
    let traits = world.state().people.traits(world.geography(), world.seed(), one.person);
    let mut line = name_of(world, one, 2);
    line["skill"] = json!(
        sp_government::run::skill_for(sp_government::rules(), one.body, &traits)
            .saturating_add(if one.party.is_none() { 14 } else { 0 })
            .min(100)
    );
    line
}

/// Somebody among the millions, drawn from the people who live there. They are not one of the people with a record.
fn voter(world: &World, imagined: &Imagined, units: &[Unit], number: u32, months: &Months<'_>) -> Option<Value> {
    let race = &imagined.race;
    let geography = world.geography();
    let mut random =
        Random::new(world.seed(), stream::VOTERS, number | 1 << 30, Date::from_days(world.today().days() / 90));
    let weights: Vec<u64> = units.iter().map(|unit| unit.all() as u64).collect();
    let unit = &units[sp_government::parliament::pick(&weights, &mut random)?];
    let crowds: Vec<u64> = unit.voters.iter().map(|&people| people as u64).collect();
    let crowd = sp_government::parliament::pick(&crowds, &mut random)?;
    let town = match race.place {
        Place::Country(_) => {
            let first = geography.regions_of(race.country).start;
            let towns = geography.municipalities_of_region(RegionId::from_index(first + unit.region));
            let people: Vec<u64> =
                towns.clone().map(|town| world.state().population.of(MunicipalityId::from_index(town))).collect();
            towns.start + sp_government::parliament::pick(&people, &mut random)?
        }
        _ => unit.entity as usize,
    };
    let culture = &geography.cultures[usize::from(geography.country(race.country).culture)];
    let female = random.chance(1, 2);
    let sex = if female { Sex::Female } else { Sex::Male };
    let traits = traits::of(
        world.seed(),
        PersonId(u32::MAX - number % 100_000 - world.today().days().unsigned_abs() / 90 % 1_000),
        sex,
        culture,
    );
    let age = match crowd {
        5 => 65 + random.below(20),
        6 => 16 + random.below(8),
        _ => 22 + random.below(40),
    };
    let names = if female { &culture.female } else { &culture.male };
    let climate = voters::climate(&world.view(), race.country);
    let among: Vec<u8> = (0..race.candidates.len() as u8).collect();
    let runners = race.runners(&among);
    let shares = voters::shares(unit, &climate, crowd, &runners, &[]);
    let choice = (0..shares.len()).max_by_key(|&at| shares[at])?;
    let why = voters::why(unit, &climate, crowd, &runners[choice]);
    let nation = &world.state().economy.nations[race.country.index()];
    let wage = nation.average_wage() / 12;
    // What each crowd lives with, against the average wage.
    let income = scale(wage, [100, 62, 125, 290, 70, 58, 22, 25][crowd] * i64::from(75 + random.below(51)), 10_000);
    let main = [("ideas", why.ideas), ("life", why.life), ("fame", why.fame), ("campaign", why.campaign)]
        .into_iter()
        .max_by_key(|(_, points)| points.abs())?
        .0;
    let promise = election_rules()
        .campaign
        .promises
        .iter()
        .enumerate()
        .max_by_key(|(at, promise)| (promise.moods.0[crowd], std::cmp::Reverse(*at)))?
        .0;
    Some(json!({
        "given": random.pick(names), "family": random.pick(&culture.family), "female": female, "age": age, "looks": crate::library::looks_json(&traits), "crowd": crowd,
        "town": name(geography, Place::Municipality(MunicipalityId::from_index(town))), "income": months.here(income), "choice": choice, "sure": percent(shares[choice]),
        "why": main, "promise": promise, "profession": traits.profession,
    }))
}

/// The share of who is looked at in the last vote for the country, in a place: the player when they ran, and who won when they did not.
pub fn votes_at(world: &World, country: CountryId, tier: crate::map::Tier) -> Option<f64> {
    let race = world
        .state()
        .elections
        .races
        .iter()
        .rev()
        .find(|race| race.country == country && race.seat() == Seat::Head && !race.rounds.is_empty())?;
    let round = race.rounds.last()?;
    let who = race.you.filter(|you| round.runners.contains(you)).or(race.winner).unwrap_or(round.runners[0]);
    let at = round.runners.iter().position(|&one| one == who)?;
    let share = |votes: &[u32]| {
        let all: u64 = votes.iter().map(|&votes| u64::from(votes)).sum();
        (all > 0).then(|| percent(ratio(votes[at].into(), all as i64)))
    };
    match tier {
        crate::map::Tier::Country(_) => Some(percent(race.share(who))),
        crate::map::Tier::Region(id) => {
            share(round.regions.get(id.index() - world.geography().regions_of(country).start)?)
        }
        crate::map::Tier::Town(town) => {
            let &(best, share) = round.towns.get(town.checked_sub(round.first as usize)?)?;
            // Only who won is known in each town. Where it was somebody else, the most that is left.
            Some(if usize::from(best) == at {
                f64::from(share) / 10.0
            } else {
                (100.0 - f64::from(share) / 10.0) / 2.0
            })
        }
    }
}
