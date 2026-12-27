//! What the screens of the counter, of the machine of the State and of the families show.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{CountryId, scale};
use sp_supply::{BETS, CHAINS, Order};

use crate::people::passerby;
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct OfCountry {
    country: u32,
}

impl Session {
    /// The four chains of a country with why each price is what it is, and the State behind the counter.
    pub(crate) fn supply(&self, of: OfCountry) -> Result<Value> {
        let country = CountryId(of.country as _);
        self.play()?.look(|world| {
            let state = world.state();
            let Some(table) = state.supply.tables.get(country.index()) else { return Value::Null };
            let level = state.economy.nations[country.index()].level.max(1);
            let measures = |chain: usize| {
                let own = state.supply.measures.iter().filter(|one| one.country == country && usize::from(one.chain) == chain);
                own.map(|one| json!({ "how": one.how, "months": one.months })).collect::<Vec<_>>()
            };
            let me = state.governments.me.as_ref().filter(|me| me.country(world.geography()) == country);
            let governs = me.is_some_and(|me| me.governs(sp_government::rules::rules()));
            json!({
                "chains": table.chains.iter().enumerate().map(|(at, chain)| json!({
                    "id": CHAINS[at],
                    // What it costs against the other prices, and against the first day in the money of today.
                    "price": scale(chain.price, 100, level), "nominal": chain.price / 10_000, "past": chain.past, "stock": chain.stock, "shortage": chain.shortage,
                    "since": chain.since.map(|event| event.0), "purse": table.purses[at] / 10,
                    "causes": chain.causes.iter().map(|&(code, by)| json!({ "cause": code, "by": f64::from(by) / 10.0 })).collect::<Vec<_>>(),
                    "links": chain.links.iter().map(|link| json!({ "owner": link.owner, "margin": f64::from(link.margin) / 10.0, "power": link.power })).collect::<Vec<_>>(),
                    "measures": measures(at),
                })).collect::<Vec<_>>(),
                "capacity": table.capacity / 10, "morale": table.morale / 10, "fear": table.fear / 10, "evasion": table.evasion / 10,
                "informal": table.informal / 10, "shadow": table.shadow / 10,
                "bet": table.bet.map(|(area, months)| json!({ "area": area, "months": months })), "bets": BETS.len(),
                "governs": governs, "nation": governs && me.is_some_and(|me| matches!(me.place, sp_core::Place::Country(_))),
            })
        })
    }

    pub(crate) fn provide(&self, arguments: &Value) -> Result<Value> {
        let order: Order = serde_json::from_value(arguments.clone())
            .map_err(|why| format!("This is not something that can be done: {why}."))?;
        let done = self.play()?.change(|world| world.provide(&order))?;
        Ok(match done {
            Ok(event) => json!({ "event": event.0 }),
            Err(why) => json!({ "refused": why }),
        })
    }

    /// The families of the town of the player, with what is on the table and what happened to them.
    pub(crate) fn families(&self) -> Result<Value> {
        self.play()?.look(|world| {
            let state = world.state();
            let (Some(story), Some(career)) = (state.story.as_ref(), state.elections.career.as_ref()) else { return Value::Null };
            let country = world.geography().country_of(career.home);
            json!(story.families.iter().map(|one| {
                let today = world.today();
                let head = passerby(world, country, one.seed);
                let other = passerby(world, country, one.seed.wrapping_add(1));
                json!({
                    "head": head, "other": other, "trade": one.trade, "works": one.works, "school": one.school,
                    "children": one.children.iter().map(|child| (today.days() - child.days()) / 365).collect::<Vec<_>>(),
                    "income": one.income / 10, "costs": one.costs / 10, "table": one.table,
                    "view": match one.view { ..-20 => 0, -20..-5 => 1, -5..=5 => 2, 6..=20 => 3, _ => 4 },
                    "notes": one.notes.iter().rev().take(6).map(|(day, kind)| json!({ "day": day.days(), "kind": kind })).collect::<Vec<_>>(),
                })
            }).collect::<Vec<_>>())
        })
    }
}
