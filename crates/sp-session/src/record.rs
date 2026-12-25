//! What happened and why, from the record of events.

use serde::Deserialize;
use serde_json::{Value, json};
use sp_core::{EffectKind, Event, EventId, EventKind, PersonId, Place};
use sp_engine::World;

use crate::people::card;
use crate::places::{Kind, name, place};
use crate::{Result, Session};

#[derive(Deserialize)]
pub struct EventsOf {
    /// Without a place, the events about whole countries.
    kind: Option<Kind>,
    id: Option<u32>,
    /// Only the ones before this number, to go on from where the last answer stopped.
    before: Option<u64>,
    limit: u32,
    /// Only these kinds: elections, offices, deaths, years, parliaments.
    #[serde(default)]
    only: Vec<Subject>,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Subject {
    Elections,
    Offices,
    Deaths,
    Years,
    Parliaments,
}

#[derive(Deserialize)]
pub struct EventOf {
    id: u64,
}

fn subject(kind: EventKind) -> Option<Subject> {
    match kind {
        EventKind::WorldBegan => None,
        EventKind::ElectionHeld => Some(Subject::Elections),
        EventKind::TookOffice => Some(Subject::Offices),
        EventKind::PersonDied => Some(Subject::Deaths),
        EventKind::FiscalYearBegan => Some(Subject::Years),
        EventKind::LegislatureBegan => Some(Subject::Parliaments),
    }
}

/// An event with the names of everyone in it. The interface writes the sentence, in the language of the player.
pub fn describe(world: &World, id: EventId, event: &Event) -> Value {
    let amount = |what: EffectKind| event.effects.iter().find(|effect| effect.what == what).map(|effect| effect.amount);
    let known = |person: PersonId| (person.index() < world.state().people.count()).then(|| card(world, person));
    json!({
        "id": id.0, "day": event.day.days(), "kind": event.kind as u16, "place": name(world.geography(), event.place),
        "person": event.people.first().copied().and_then(known), "tier": amount(EffectKind::Tier), "offices": amount(EffectKind::Offices),
        "age": amount(EffectKind::Age), "left": amount(EffectKind::Vacancy).and_then(|id| u32::try_from(id).ok()).map(PersonId).and_then(known),
        "causes": event.causes.iter().map(|cause| cause.0).collect::<Vec<_>>(),
    })
}

impl Session {
    pub(crate) fn events(&self, of: EventsOf) -> Result<Value> {
        let play = self.play()?;
        let limit = of.limit.clamp(1, 500);
        let before = EventId(of.before.unwrap_or(i64::MAX as u64));
        let at = match (of.kind, of.id) {
            (Some(kind), Some(id)) => Some(place(&self.data()?.geography, kind, id)?.0),
            _ => None,
        };
        let passes = |id: EventId, event: &Event| {
            let here =
                at.map_or_else(|| matches!(event.place, Place::Country(_) | Place::World), |at| event.place == at);
            here && id < before
                && (of.only.is_empty() || subject(event.kind).is_some_and(|subject| of.only.contains(&subject)))
        };
        // The disk is asked for more than what is needed, because it does not know the kinds.
        let wide = if of.only.is_empty() { limit } else { 5000 };
        let mut found = play.latest(usize::MAX, passes, |game| match at {
            Some(place) => game.events_at(place, 5000),
            None => game.events_of_countries(before, wide),
        })?;
        found.retain(|(id, event)| passes(*id, event));
        found.truncate(limit as usize);
        play.look(|world| json!(found.iter().map(|(id, event)| describe(world, *id, event)).collect::<Vec<_>>()))
    }

    /// An event and everything that led to it, from the last to the first.
    pub(crate) fn event(&self, of: EventOf) -> Result<Value> {
        let play = self.play()?;
        let mut chain = Vec::new();
        let mut next = Some(EventId(of.id));
        while let Some(id) = next.filter(|_| chain.len() < 40) {
            let Some(event) = play.event(id)? else { break };
            next = event.causes.first().copied().filter(|cause| *cause < id);
            chain.push((id, event));
        }
        if chain.is_empty() {
            return Err("This event is not in the record.".into());
        }
        play.look(|world| json!(chain.iter().map(|(id, event)| describe(world, *id, event)).collect::<Vec<_>>()))
    }
}
