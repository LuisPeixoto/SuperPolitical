//! What the screens of justice, press, network, lobby and intelligence show. What nobody found yet is never told here.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, Event, EventId, EventKind, PersonId, Place, scale};
use sp_engine::World;
use sp_institutions::acts::NO_BODY;
use sp_institutions::cases::{self, Case, outcome};
use sp_institutions::network::{self, Post};
use sp_institutions::{Hands, Institutions, Measure, institution_rules, lobby, media, spies};

use crate::economy::{Months, OfCountry, alive, money_of};
use crate::figures::percent;
use crate::people::card;
use crate::places::name;
use crate::{Result, Session};

pub fn rules() -> Value {
    json!(institution_rules())
}

fn place(world: &World, country: CountryId) -> Value {
    name(world.geography(), Place::Country(country))
}

fn company(world: &World, number: Option<u32>) -> Option<Value> {
    let number = number?;
    Some(crate::economy::company(world, number, world.state().companies.list.get(number as usize)?))
}

/// Numbers that need everything a decision needs, asked in one go.
struct Weighed {
    shame: i64,
    hush: i64,
    /// Of each case, by its number.
    abroad: Vec<(u32, i64)>,
    weights: [i64; 10],
    threats: [i64; 5],
    budget: i64,
}

fn weigh(all: &Institutions, hands: &Hands<'_, '_>, country: CountryId) -> Weighed {
    Weighed {
        shame: all.shame(hands, country),
        hush: all.hush_risk(hands, country),
        abroad: all
            .cases
            .iter()
            .filter(|case| case.act.country == country)
            .map(|case| (case.number, all.sanction_risk(hands, country, case.act.amount)))
            .collect(),
        weights: lobby::weights(hands, country),
        threats: all.threats(hands, country),
        budget: spies::budget(hands, country, &all.services[country.index()]),
    }
}

fn case_line(world: &World, case: &Case, weighed: &Weighed, months: &Months<'_>) -> Value {
    let act = &case.act;
    let (least, most) = case.sentence();
    let office = world.state().offices.post(world.geography(), act.person);
    json!({
        "number": case.number, "practice": act.kind, "person": card(world, act.person), "rank": case.rank, "office": office.map(|at| name(world.geography(), at)),
        "body": (act.body != NO_BODY).then_some(act.body), "company": company(world, act.company),
        "owner": act.company.and_then(|at| world.state().companies.list.get(at as usize)).and_then(|one| one.owner).map(|one| card(world, one)),
        "amount": months.here(act.amount), "since": act.since.days(), "by": case.by, "stage": case.stage, "opened": case.opened.days(), "due": case.due.days(),
        "evidence": case.evidence.iter().map(|one| json!({ "kind": one.kind, "strength": one.strength, "day": one.day.days() })).collect::<Vec<_>>(),
        "strength": case.strength(), "danger": case.danger(), "years": [least, most], "sentence": case.years, "fine": months.here(if case.fine > 0 { case.fine } else { act.amount * 8 / 10 }),
        "stance": case.stance, "outcome": case.outcome, "closed": case.closed.map(sp_core::Date::days), "event": case.event.0,
        "abroad": weighed.abroad.iter().find(|(number, _)| *number == case.number).map(|(_, risk)| risk),
    })
}

fn own_post(post: &Post) -> Value {
    json!({ "number": post.number, "day": post.day.days(), "kind": post.kind, "tone": post.tone, "about": post.about, "moods": post.moods.map(|mood| f64::from(mood) / 10.0),
        "likes": post.likes, "shares": post.shares, "replies": post.replies, "twisted": post.twisted, "event": post.event.map(|event| event.0) })
}

#[derive(Deserialize)]
pub struct PostOf {
    kind: u8,
    tone: u8,
    about: u8,
}

#[derive(Deserialize)]
pub struct PlanOf {
    target: u32,
    goal: u8,
}

impl Session {
    fn weighed(&self, country: u32) -> Result<(CountryId, Weighed)> {
        self.play()?.change(|world| {
            let country = alive(world, country)?;
            Ok((country, world.with_institutions(|all, hands| weigh(all, hands, country))))
        })?
    }

    /// Courts, cases and how close a parliament is to end a government.
    pub(crate) fn justice(&self, of: OfCountry) -> Result<Value> {
        let (country, weighed) = self.weighed(of.country)?;
        self.play()?.look(|world| {
            let state = world.state();
            let all = &state.institutions;
            let courts = all.courts_of(country);
            let months = Months::new(world, country);
            let government = &state.governments.nations[country.index()];
            let presidential = world.geography().country(country).offices.head.vote.is_some();
            let approval = state.society.climates[country.index()].approval;
            let house = |at: usize| {
                let members = i64::from(government.parliament.members(at));
                let votes = cases::count(government, at, weighed.shame, approval);
                json!({ "members": members, "votes": votes, "needed": cases::needed(presidential, members) })
            };
            let votes = cases::count(government, 0, weighed.shame, approval);
            let needed = cases::needed(presidential, i64::from(government.parliament.members(0)));
            // Half of who is in doubt, against what is needed, and nothing without a reason.
            let risk = ((votes[0] + votes[1] / 2) * 100 / needed.max(1) - 42).clamp(0, 100) * (12 + weighed.shame).min(60) / 60;
            let mut list: Vec<&Case> = all.cases.iter().filter(|case| case.act.country == country).collect();
            list.sort_by_key(|case| (std::cmp::Reverse((case.is_open(), 5 - case.rank.min(5), case.strength())), case.number));
            let asked = all.impeachments.iter().find(|one| one.country == country);
            let laws = &government.laws;
            json!({
                "place": place(world, country), "mine": state.governments.is_mine(country), "coin": money_of(world, country)["code"],
                "risk": risk, "against": list.iter().filter(|case| case.is_open() && case.rank < 2).count(), "open": list.iter().filter(|case| case.is_open()).count(),
                "trust": state.society.climates[country.index()].trust as f64 / 10.0,
                "courts": json!({ "independence": courts.independence, "speed": courts.speed, "crowding": courts.crowding, "defenders": courts.defenders, "rights": courts.rights,
                    "judges": courts.judges, "chief": card(world, courts.chief), "mood": courts.mood(), "vacancy": courts.vacancy.map(sp_core::Date::days), "waiting": courts.waiting,
                    "names": courts.names.iter().map(|&(person, lean)| json!({ "person": card(world, person), "lean": lean })).collect::<Vec<_>>() }),
                "challenges": courts.challenges.iter().map(|one| json!({ "number": one.number, "law": one.law, "kind": one.kind, "by": one.by, "due": one.due.days(),
                    "falls": courts.falls(sp_government::rules(), one.law, one.kind) })).collect::<Vec<_>>(),
                "rulings": courts.rulings.iter().map(|one| json!({ "law": one.law, "kept": one.kept, "day": one.day.days(), "event": one.event.0 })).collect::<Vec<_>>(),
                "contestable": laws.iter().rev().filter(|line| line.until.is_none() && !courts.challenges.iter().any(|one| one.law == line.law) && !courts.rulings.iter().any(|one| one.law == line.law))
                    .take(12).map(|line| json!({ "law": line.law, "kind": line.kind, "falls": courts.falls(sp_government::rules(), line.law, line.kind) })).collect::<Vec<_>>(),
                "cases": list.iter().take(14).map(|case| case_line(world, case, &weighed, &months)).collect::<Vec<_>>(),
                "inquiries": all.inquiries.iter().filter(|one| one.country == country).map(|one| json!({ "case": one.case, "until": one.until.days(), "event": one.event.0 })).collect::<Vec<_>>(),
                "impeachment": json!({ "houses": [house(0), house(1)], "asked": asked.map(|one| json!({ "day": one.asked.days(), "vote": one.vote.days(), "requests": one.requests, "event": one.event.0 })),
                    "last": all.votes.iter().find(|vote| vote.country == country).map(|vote| json!({ "votes": vote.votes, "event": vote.event.0 })) }),
                "hush": weighed.hush, "eyes": all.eyes_of(country), "press": all.press(country),
                "jailed": all.jailed.iter().filter(|&&(person, _)| state.people.country(person) == country).map(|&(person, until)| json!({ "person": card(world, person), "until": until.days() })).collect::<Vec<_>>(),
            })
        })
    }

    /// The newspapers of a country, what goes round, and who is looking into what.
    pub(crate) fn media(&self, of: OfCountry) -> Result<Value> {
        let play = self.play()?;
        let news = self.recent(of.country)?;
        play.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let all = &state.institutions;
            let people = state.economy.nations[country.index()].people;
            let reach = all.outlets_of(country).map(|(_, one)| one.reach).sum::<i64>().max(1);
            let outlets: Vec<Value> = all.outlets_of(country).map(|(at, one)| json!({
                "at": at, "name": one.name, "owner": company(world, one.owner), "economy": one.economy, "customs": one.customs, "stance": one.stance, "credit": one.credit,
                "audience": media::audience(people, one), "reporter": one.reporter.map(|person| card(world, person)),
                // What moves the country in a month, in points of support.
                "effect": one.stance as f64 * one.credit as f64 * one.reach as f64 / reach as f64 / 22_000.0,
                "dig": one.dig.map(|dig| json!({ "done": dig.done, "since": dig.since.days(), "body": all.acts.iter().find(|act| act.number == dig.act).map(|act| act.body).filter(|&body| body != NO_BODY) })),
            })).collect();
            let mut facts: Vec<&(EventId, Event)> = news.iter().filter(|(_, event)| event.kind != EventKind::PlayerPosted).collect();
            facts.sort_by_key(|(id, event)| (std::cmp::Reverse(network::heat(event) - i64::from(world.today().days() - event.day.days()) ), *id));
            Ok(json!({
                "place": place(world, country), "mine": state.governments.is_mine(country), "press": all.press(country), "rights": all.courts_of(country).rights, "outlets": outlets,
                "facts": facts.into_iter().take(4).map(|(id, event)| crate::record::describe(world, *id, event)).collect::<Vec<_>>(),
                "chats": chats(world, country, &news, 14), "trends": trends(world, &news), "rumours": rumours(world), "account": all.account.is_some(),
            }))
        })?
    }

    /// The account of the player and everything around it.
    pub(crate) fn network(&self) -> Result<Value> {
        let play = self.play()?;
        let country =
            play.look(|world| world.state().elections.career.as_ref().map(|career| career.country(world.geography())))?;
        let country = country.ok_or("Nobody plays in this world.")?;
        let news = self.recent(country.0)?;
        play.look(|world| {
            let state = world.state();
            let all = &state.institutions;
            let account = all.account.as_ref().ok_or("The account opens on the next day.")?;
            let career = state.elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let government = &state.governments.nations[country.index()];
            // Who talks and is heard: the leaders of parties, the ones who agree and the ones who do not.
            let mut loud: Vec<(i64, PersonId, u8, i64)> = government.parliament.parties.iter()
                .filter_map(|party| party.leader.filter(|&leader| leader != career.person).map(|leader| (party.liked, leader, party.kind, party.bond))).collect();
            loud.sort_by_key(|&(liked, person, ..)| (std::cmp::Reverse(liked), person));
            let people = state.economy.nations[country.index()].people;
            Ok(json!({
                "person": card(world, career.person), "place": place(world, country), "followers": account.followers, "before": account.before, "bots": account.bots as f64 / 10.0,
                "posts": account.posts.iter().take(20).map(own_post).collect::<Vec<_>>(), "tired": account.tired(world.today()), "live": account.live.map(|live| json!({ "watching": live.watching, "asks": live.asks, "said": live.said })),
                "follows": account.follows.iter().map(|&person| card(world, person)).collect::<Vec<_>>(), "reacted": account.reacted.iter().map(|&(post, how)| json!([post, how])).collect::<Vec<_>>(),
                "chats": chats(world, country, &news, 24), "trends": trends(world, &news), "rumours": rumours(world), "opinion": career.opinion,
                "truth": network::truth(&world.view(), country),
                "loud": loud.into_iter().take(5).map(|(liked, person, party, bond)| json!({ "person": card(world, person), "party": party, "followers": scale(people, liked, 3_200_000),
                    "feeling": state.lives.recalls.feeling(person, career.person), "bond": bond / 10 })).collect::<Vec<_>>(),
            }))
        })?
    }

    /// What each group would think of a post.
    pub(crate) fn post_preview(&self, of: &PostOf) -> Result<Value> {
        let rules = institution_rules();
        if usize::from(of.kind) >= rules.posts.len()
            || usize::from(of.tone) >= rules.tones.len()
            || usize::from(of.about) >= network::ABOUTS
        {
            return Err("There is no such post.".into());
        }
        self.play()?.look(|world| {
            let career = world.state().elections.career.as_ref().ok_or("Nobody plays in this world.")?;
            let country = career.country(world.geography());
            let speaking = i64::from(world.view().traits(career.person).skills[0]);
            let moods = network::expected(&world.view(), country, speaking, (of.kind, of.tone, of.about));
            let tired = world.state().institutions.account.as_ref().map_or(1, |account| account.tired(world.today()) + 1);
            Ok(json!({ "moods": moods.map(|mood| mood as f64 / tired as f64 / 10.0), "risk": (rules.posts[usize::from(of.kind)].risk + rules.tones[usize::from(of.tone)].spread * 2).min(95) }))
        })?
    }

    /// Who tries to change decisions, what they want and what they give.
    pub(crate) fn lobby(&self, of: OfCountry) -> Result<Value> {
        let (country, weighed) = self.weighed(of.country)?;
        self.play()?.look(|world| {
            let state = world.state();
            let all = &state.institutions;
            let months = Months::new(world, country);
            let law_rules = sp_government::rules();
            let government = &state.governments.nations[country.index()];
            let mine = state.governments.is_mine(country);
            let bills: Vec<Value> = government.bills.iter().map(|bill| {
                let push = lobby::pressure(law_rules, &weighed.weights, bill);
                let rule = law_rules.law(bill.law);
                let way = rule.map_or(0, |rule| sp_government::law::push(rule, &sp_government::law::shares(rule, &bill.before, &bill.values)).signum());
                let sides: Vec<Value> = (0..weighed.weights.len()).map(|at| (at, lobby::wants(law_rules, at, bill.law) * way)).filter(|(_, want)| want.abs() > 8)
                    .map(|(at, want)| json!({ "group": at, "weight": weighed.weights[at], "want": want })).collect();
                json!({ "number": bill.number, "law": bill.law, "stage": bill.stage, "push": push, "sides": sides })
            }).collect();
            let taken = all.gifts.iter().filter(|one| one.answer == 2).count() as i64;
            let promised = all.groups.iter().filter(|one| one.answer == lobby::answer::PROMISED).count() as i64;
            json!({
                "place": place(world, country), "mine": mine, "coin": money_of(world, country)["code"], "weights": weighed.weights, "agenda": all.agenda,
                "open": (if all.agenda { 92 } else { 38 } - taken * 14 - promised * 4).clamp(0, 100), "clean": taken == 0,
                "groups": if mine { all.groups.iter().map(|one| json!({ "kind": one.kind, "person": card(world, one.person), "company": company(world, one.company), "bond": one.bond,
                    "law": one.law, "way": one.way, "offer": one.offer, "answer": one.answer, "until": one.until.days() })).collect::<Vec<_>>() } else { Vec::new() },
                "gifts": if mine { all.gifts.iter().rev().map(|one| json!({ "group": one.group, "kind": one.kind, "amount": months.here(one.amount), "answer": one.answer, "until": one.until.days() })).collect::<Vec<_>>() } else { Vec::new() },
                "bills": bills,
            })
        })
    }

    /// The bodies linked to ministries.
    pub(crate) fn agencies(&self, of: OfCountry) -> Result<Value> {
        self.play()?.look(|world| {
            let country = alive(world, of.country)?;
            let state = world.state();
            let home = state.elections.career.as_ref().map(|career| career.country(world.geography()));
            let all = &state.institutions;
            // Only the country of the player has them one by one. The others have the rules and how free the state is.
            let list: Vec<Value> = if home == Some(country) {
                all.agencies.iter().map(|one| json!({ "number": one.number, "director": one.director.map(|person| card(world, person)), "until": one.until.map(sp_core::Date::days),
                    "free": one.free, "record": one.record, "skill": one.skill })).collect()
            } else { Vec::new() };
            Ok(json!({ "mine": state.governments.is_mine(country), "agencies": list }))
        })?
    }

    /// What the service of the player knows and does.
    pub(crate) fn intelligence(&self, of: OfCountry) -> Result<Value> {
        let (country, weighed) = self.weighed(of.country)?;
        self.play()?.look(|world| {
            let state = world.state();
            let all = &state.institutions;
            let months = Months::new(world, country);
            let service = &all.services[country.index()];
            let mine = state.governments.is_mine(country);
            let wage = state.economy.nations[country.index()].average_wage().max(1);
            let agents = all.agents.as_ref().filter(|agents| mine && agents.country == country);
            json!({
                "place": place(world, country), "mine": mine, "coin": money_of(world, country)["code"], "skill": service.skill, "guard": service.guard, "money": service.money,
                "budget": months.here(weighed.budget), "agents": weighed.budget / (wage * 4), "threats": weighed.threats,
                "operations": if mine { all.operations.iter().filter(|one| one.by == country).map(|one| json!({ "number": one.number, "name": one.name, "target": place(world, one.target), "goal": one.goal,
                    "cost": months.here(one.cost), "chance": one.chance, "due": one.due.days() })).collect::<Vec<_>>() } else { Vec::new() },
                "service": agents.map(|agents| json!({
                    "director": card(world, agents.director), "loyalty": agents.loyalty, "leaks": agents.leaks, "before": agents.leaks_before, "suspect": agents.suspect.map(|person| card(world, person)), "watched": agents.watched,
                    "friend": agents.friend.map(|(friend, until)| json!({ "place": place(world, friend), "until": until.days() })), "sharing": agents.sharing.map(|friend| place(world, friend)), "illegal": agents.illegal,
                    "reports": agents.reports.iter().map(|one| json!({ "number": one.number, "kind": one.kind, "country": one.country.map(|other| place(world, other)), "person": one.person.map(|person| card(world, person)),
                        "value": one.value, "sure": one.sure, "sources": one.sources, "day": one.day.days(), "event": one.event.0 })).collect::<Vec<_>>(),
                    "known": agents.known.iter().map(|one| json!({ "place": place(world, one.country), "goal": one.goal, "until": one.until.days() })).collect::<Vec<_>>(),
                })),
            })
        })
    }

    /// What an operation would cost and how likely it is to work.
    pub(crate) fn plan(&self, of: &PlanOf) -> Result<Value> {
        if usize::from(of.goal) >= institution_rules().goals.len() {
            return Err("There is no such goal.".into());
        }
        self.play()?.change(|world| {
            let target = alive(world, of.target)?;
            let home = world
                .state()
                .elections
                .career
                .as_ref()
                .map(|career| career.country(world.geography()))
                .ok_or("Nobody plays in this world.")?;
            let (cost, chance) = world.with_institutions(|all, hands| all.plan(hands, home, target, of.goal));
            Ok(json!({ "cost": Months::new(world, home).here(cost), "chance": chance }))
        })?
    }

    pub(crate) fn measure(&self, arguments: &Value) -> Result<Value> {
        let measure: Measure = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        Ok(match self.play()?.change(|world| world.measure(&measure))? {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }

    /// What happened in a country in the last days, the newest first.
    fn recent(&self, country: u32) -> Result<Vec<(EventId, Event)>> {
        let play = self.play()?;
        let since = play.look(World::today)?.plus_days(-45);
        let at = Place::Country(CountryId(country));
        let mut found =
            play.latest(60, |_, event| event.place == at && event.day >= since, |game| game.events_at(at, 60))?;
        found.retain(|(_, event)| event.day >= since && event.place == at && !network::is_private(event.kind));
        Ok(found)
    }
}

fn chats(world: &World, country: CountryId, news: &[(EventId, Event)], most: usize) -> Vec<Value> {
    network::chatter(&world.view(), country, news, most)
        .into_iter()
        .filter_map(|one| {
            let (id, event) = news.iter().find(|(id, _)| *id == one.event)?;
            Some(json!({ "key": one.key, "event": crate::record::describe(world, *id, event), "crowd": one.crowd, "handle": one.handle, "digits": one.digits, "mood": one.mood, "words": one.words,
                "hours": one.hours, "likes": one.likes, "shares": one.shares, "replies": one.replies }))
        })
        .collect()
}

/// What people talk about the most, and how well.
fn trends(world: &World, news: &[(EventId, Event)]) -> Vec<Value> {
    let today = world.today().days();
    let mut found: Vec<(i64, &(EventId, Event))> = news
        .iter()
        .map(|one| (network::heat(&one.1) * i64::from(50 - (today - one.1.day.days()).min(46)), one))
        .collect();
    found.sort_by_key(|&(heat, (id, _))| (std::cmp::Reverse(heat), *id));
    let mut seen = Vec::new();
    found.retain(|(_, one)| {
        let new = !seen.contains(&one.1.kind);
        seen.push(one.1.kind);
        new
    });
    let country =
        news.first().and_then(|(_, event)| if let Place::Country(id) = event.place { Some(id) } else { None });
    let people = country.map_or(0, |id| world.state().economy.nations[id.index()].people);
    found
        .into_iter()
        .take(6)
        .map(|(heat, (id, event))| {
            let all = country.map_or_else(Vec::new, |country| network::chatter(&world.view(), country, std::slice::from_ref(&(*id, event.clone())), 4));
            let mood = all.iter().map(|one| one.mood).sum::<i64>() / all.len().max(1) as i64;
            json!({ "event": crate::record::describe(world, *id, event), "mentions": scale(people, heat, 460_000), "good": percent((mood + 100) * 5_000) })
        })
        .collect()
}

fn rumours(world: &World) -> Vec<Value> {
    let account = world.state().institutions.account.as_ref();
    account.map_or_else(Vec::new, |account| {
        account.rumours.iter().rev().map(|one| json!({ "number": one.number, "kind": one.kind, "person": one.about.map(|person| card(world, person)), "since": one.since.days(),
            "shares": one.shares, "state": one.state, "check": one.check.map(sp_core::Date::days), "event": one.event.0 })).collect()
    })
}

/// Whether a case ended with somebody condemned, for the page of who lost an office.
pub fn condemned(world: &World, person: PersonId) -> Option<Value> {
    let all = &world.state().institutions;
    let case = all.cases.iter().rev().find(|case| case.act.person == person && case.outcome == outcome::CONVICTED);
    let open = all.cases.iter().rev().find(|case| case.act.person == person && case.is_open());
    let until = all.barred.iter().filter(|(one, _)| *one == person).map(|(_, until)| *until).max();
    if case.is_none() && open.is_none() && until.is_none() {
        return None;
    }
    let country = world.state().people.country(person);
    let months = Months::new(world, country);
    Some(json!({
        "barred": until.map(sp_core::Date::days), "fine": case.map(|case| months.here(case.fine)), "years": case.map(|case| case.years),
        "jailed": all.jailed.iter().filter(|(one, _)| *one == person).map(|(_, until)| until.days()).max(), "open": open.map(|case| json!({ "practice": case.act.kind, "stage": case.stage })),
        "vote": all.votes.iter().find(|vote| vote.country == country).map(|vote| json!({ "votes": vote.votes, "event": vote.event.0 })),
    }))
}
