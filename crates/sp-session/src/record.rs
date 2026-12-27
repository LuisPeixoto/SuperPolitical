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
    /// Only these kinds.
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
    /// Recessions, prices, jobs, money, debts and budgets.
    Economy,
    Companies,
    /// Protests, strikes, crime and diseases.
    Society,
    /// Droughts, crises of the world and what is found underground.
    Nature,
    /// Every change of an interest rate. There are too many of them to be with the rest.
    Rates,
    /// Laws on their way, approved, refused and struck down.
    Laws,
    /// Ministers, parties that join and leave, crises and deals between levels.
    Government,
    /// Public works that begin, stop and open.
    Works,
    /// What the player decided.
    Mine,
    /// Campaigns, second rounds, winners, debates and parties.
    Races,
    /// People who organize for a cause.
    Causes,
    /// Treaties, sanctions, visits and votes between countries.
    Diplomacy,
    /// Disputes, conflicts, coups and what they change.
    Conflicts,
    /// Families, jobs, exams and lives that end.
    Lives,
    /// Scandals, cases, courts and parliaments that look into governments.
    Justice,
    /// What goes round in the network, and secrets that come out.
    Secrets,
    /// What countries learn to make, and what it does to work.
    Science,
}

#[derive(Deserialize)]
pub struct EventOf {
    pub id: u64,
}

fn subject(kind: EventKind) -> Option<Subject> {
    match kind {
        EventKind::WorldBegan => None,
        EventKind::ElectionHeld => Some(Subject::Elections),
        EventKind::TookOffice => Some(Subject::Offices),
        EventKind::PersonDied => Some(Subject::Deaths),
        // A budget that passes is news only for who is looking for it: most countries have theirs on the same day.
        EventKind::FiscalYearBegan | EventKind::BudgetApproved => Some(Subject::Years),
        EventKind::LegislatureBegan => Some(Subject::Parliaments),
        EventKind::RecessionBegan
        | EventKind::RecessionEnded
        | EventKind::UnemploymentSurged
        | EventKind::InflationSurged
        | EventKind::InflationTamed
        | EventKind::CurrencyFell
        | EventKind::CurrencyReformed
        | EventKind::BudgetBlocked
        | EventKind::RatingChanged
        | EventKind::DebtDefaulted
        | EventKind::BanksRescued
        | EventKind::BankerNamed
        | EventKind::WorldCrisis => Some(Subject::Economy),
        EventKind::RateDecided => Some(Subject::Rates),
        EventKind::CompanyFounded | EventKind::CompanyFailed | EventKind::CompanyMerged => Some(Subject::Companies),
        EventKind::ProtestsBegan
        | EventKind::ProtestsEnded
        | EventKind::StrikeBegan
        | EventKind::GovernmentFell
        | EventKind::EpidemicBegan
        | EventKind::EpidemicEnded
        | EventKind::CrimeSurged
        | EventKind::CrimeFell => Some(Subject::Society),
        EventKind::DroughtBegan | EventKind::EnergyCrisis | EventKind::FoodCrisis | EventKind::MineralsFound => {
            Some(Subject::Nature)
        }
        EventKind::LawProposed
        | EventKind::LawPassed
        | EventKind::LawRejected
        | EventKind::LawVetoed
        | EventKind::LawFell
        | EventKind::LocalLaws => Some(Subject::Laws),
        EventKind::MinisterNamed
        | EventKind::MinisterLeft
        | EventKind::MinistryChanged
        | EventKind::PartyJoined
        | EventKind::PartyLeft
        | EventKind::CrisisDecided
        | EventKind::LevelsAgreed
        | EventKind::LevelsClashed => Some(Subject::Government),
        EventKind::WorkBegan | EventKind::WorkStopped | EventKind::WorkOpened => Some(Subject::Works),
        // What was said face to face is of who was there, and the world does not read it.
        EventKind::SceneLived => Some(Subject::Mine),
        EventKind::ShortageBegan | EventKind::ShortageEnded => Some(Subject::Society),
        EventKind::SignSeen | EventKind::SwanCame => Some(Subject::Nature),
        EventKind::ChainBroke => Some(Subject::Economy),
        EventKind::OwnTrouble | EventKind::ProjectDone | EventKind::ToolSpread | EventKind::PlanetOrder => {
            Some(Subject::Government)
        }
        EventKind::OrderShifted | EventKind::SecretFound | EventKind::SummitSigned | EventKind::SummitFailed => {
            Some(Subject::Diplomacy)
        }
        EventKind::AllyLeft | EventKind::ScreenLit | EventKind::FireFell | EventKind::WarOrder => {
            Some(Subject::Conflicts)
        }
        EventKind::SupplyDecided | EventKind::CharterDecided | EventKind::RegionRose | EventKind::RegimeOrder => {
            Some(Subject::Government)
        }
        EventKind::PlayerDecided | EventKind::OfficeLost | EventKind::PressHeard | EventKind::CampaignFined => {
            Some(Subject::Mine)
        }
        EventKind::CampaignBegan
        | EventKind::RaceDecided
        | EventKind::RunoffCalled
        | EventKind::PartyFounded
        | EventKind::PartySwitched
        | EventKind::PartyLed
        | EventKind::DebateHeld
        | EventKind::CandidacyDeclared => Some(Subject::Races),
        EventKind::MovementBegan | EventKind::MovementMarched | EventKind::MovementFaded => Some(Subject::Causes),
        EventKind::TreatySigned
        | EventKind::TreatyBroken
        | EventKind::SanctionsImposed
        | EventKind::SanctionsLifted
        | EventKind::DiplomatsExpelled
        | EventKind::RelationsBroken
        | EventKind::RelationsRestored
        | EventKind::ResolutionPassed
        | EventKind::ResolutionRejected
        | EventKind::BlocJoined
        | EventKind::BlocLeft
        | EventKind::AidSent
        | EventKind::VisitMade
        | EventKind::StateRecognized => Some(Subject::Diplomacy),
        EventKind::DisputeBegan
        | EventKind::DisputeSettled
        | EventKind::ConflictBegan
        | EventKind::ConflictTruce
        | EventKind::ConflictEnded
        | EventKind::CoupHappened
        | EventKind::RegimeChanged
        | EventKind::BorderChanged
        | EventKind::StateDeclared
        | EventKind::MissionBegan
        | EventKind::MissionEnded
        | EventKind::ForcesMobilized => Some(Subject::Conflicts),
        EventKind::EnergyShort | EventKind::PlantOpened => Some(Subject::Nature),
        EventKind::MinisterDisagreed | EventKind::SecretLeaked => Some(Subject::Government),
        EventKind::ScandalBroke
        | EventKind::CaseOpened
        | EventKind::EvidenceFound
        | EventKind::Charged
        | EventKind::CaseDecided
        | EventKind::InquiryOpened
        | EventKind::ImpeachmentAsked
        | EventKind::ImpeachmentVoted
        | EventKind::CourtDecided
        | EventKind::JudgeNamed
        | EventKind::CoverUpFound
        | EventKind::WorldPunished => Some(Subject::Justice),
        EventKind::VoteContested => Some(Subject::Races),
        EventKind::TechMastered | EventKind::JobsReplaced => Some(Subject::Science),
        EventKind::FloodHit
        | EventKind::FireSpread
        | EventKind::LandslideHit
        | EventKind::HeatWave
        | EventKind::StormHit
        | EventKind::EarthquakeHit
        | EventKind::WorldWarmed => Some(Subject::Nature),
        EventKind::OutbreakSpread | EventKind::OutbreakAnswered => Some(Subject::Society),
        EventKind::MarketCrashed | EventKind::RentsSoared => Some(Subject::Economy),
        EventKind::CupWon | EventKind::TeamReceived | EventKind::FaithMet => Some(Subject::Society),
        EventKind::AssetTraded | EventKind::FirmChanged | EventKind::MissionDone | EventKind::AdviceJudged => {
            Some(Subject::Mine)
        }
        EventKind::SpyCaught | EventKind::CyberAttack | EventKind::RumourSpread | EventKind::RumourAnswered => {
            Some(Subject::Secrets)
        }
        EventKind::OperationEnded | EventKind::GroupAnswered | EventKind::AgencyNamed | EventKind::PlayerPosted => {
            Some(Subject::Mine)
        }
        EventKind::ChildBorn
        | EventKind::Married
        | EventKind::HeirRose
        | EventKind::LegacyWritten
        | EventKind::WentOn => Some(Subject::Lives),
        EventKind::Hired
        | EventKind::JobLost
        | EventKind::Promoted
        | EventKind::ExamTaken
        | EventKind::CourseEnded
        | EventKind::Investigated
        | EventKind::BusinessOpened
        | EventKind::RaiseAsked
        | EventKind::WorldEdited => Some(Subject::Mine),
    }
}

/// An event with the names of everyone in it. The interface writes the sentence, in the language of the player.
pub fn describe(world: &World, id: EventId, event: &Event) -> Value {
    let amount = |what: EffectKind| event.effects.iter().find(|effect| effect.what == what).map(|effect| effect.amount);
    let known = |person: PersonId| (person.index() < world.state().people.count()).then(|| card(world, person));
    let share = |what: EffectKind| amount(what).map(|value| value as f64 / 10_000.0);
    let companies: Vec<Value> = event
        .effects
        .iter()
        .filter(|effect| effect.what == EffectKind::Company)
        .filter_map(|effect| {
            let at = usize::try_from(effect.amount).ok()?;
            Some(crate::economy::company(world, at as u32, world.state().companies.list.get(at)?))
        })
        .collect();
    let mut told = json!({
        "change": share(EffectKind::Change), "rate": share(EffectKind::Rate), "share": share(EffectKind::Share), "taxes": share(EffectKind::Taxes),
        "money": amount(EffectKind::Cents).map(|cents| cents as f64 / 100.0), "people": amount(EffectKind::People), "topic": amount(EffectKind::Topic),
        "sector": amount(EffectKind::Sector), "notch": amount(EffectKind::Notch), "companies": companies,
        "law": amount(EffectKind::Law), "party": amount(EffectKind::Party), "yes": amount(EffectKind::Yes), "no": amount(EffectKind::No),
        "body": amount(EffectKind::Body), "work": amount(EffectKind::Work), "choice": amount(EffectKind::Choice), "crisis": amount(EffectKind::Crisis),
        "cause": amount(EffectKind::Cause), "seat": amount(EffectKind::Seat), "second": share(EffectKind::Second),
        "other": event.people.get(1).copied().and_then(known), "worked": amount(EffectKind::Worked).map(|worked| worked == 1),
        "id": id.0, "day": event.day.days(), "kind": event.kind as u16, "place": name(world.geography(), event.place),
        "person": event.people.first().copied().and_then(known), "tier": amount(EffectKind::Tier), "offices": amount(EffectKind::Offices),
        "age": amount(EffectKind::Age), "left": amount(EffectKind::Vacancy).and_then(|id| u32::try_from(id).ok()).map(PersonId).and_then(known),
        "causes": event.causes.iter().map(|cause| cause.0).collect::<Vec<_>>(),
    });
    // What happens between countries has names of its own.
    let abroad = json!({
        "treaty": amount(EffectKind::Treaty), "conflict": amount(EffectKind::Conflict), "bloc": amount(EffectKind::Organization), "motion": amount(EffectKind::Motion),
        "profession": amount(EffectKind::Profession), "level": amount(EffectKind::Level), "score": amount(EffectKind::Score), "tool": amount(EffectKind::Tool),
        "practice": amount(EffectKind::Practice), "evidence": amount(EffectKind::Evidence), "watcher": amount(EffectKind::Watcher), "years": amount(EffectKind::Years),
        "outlet": amount(EffectKind::Outlet), "rumour": amount(EffectKind::Rumour), "goal": amount(EffectKind::Goal), "group": amount(EffectKind::Group), "agency": amount(EffectKind::Agency),
        "technology": amount(EffectKind::Technology), "danger": amount(EffectKind::Danger), "illness": amount(EffectKind::Illness), "asset": amount(EffectKind::Asset), "faith": amount(EffectKind::Faith),
        "dispute": amount(EffectKind::Dispute), "dead": amount(EffectKind::Dead), "refugees": amount(EffectKind::Refugees), "source": amount(EffectKind::Source),
        "country": amount(EffectKind::Country).and_then(|id| u32::try_from(id).ok()).filter(|&id| (id as usize) < world.geography().countries.len())
            .map(|id| name(world.geography(), Place::Country(sp_core::CountryId(id)))),
        "region": amount(EffectKind::Region).and_then(|id| u32::try_from(id).ok()).filter(|&id| (id as usize) < world.geography().regions.len())
            .map(|id| name(world.geography(), Place::Region(sp_core::RegionId(id))))
    });
    if let (Some(told), Value::Object(abroad)) = (told.as_object_mut(), abroad) {
        told.extend(abroad);
    }
    told
}

/// Fewer people than this make no news in the rest of the world, except when somebody new governs them.
const FEW: u64 = 400_000;

fn is_large(world: &World, event: &Event) -> bool {
    let Place::Country(id) = event.place else { return true };
    let everyday = matches!(
        subject(event.kind),
        Some(
            Subject::Economy
                | Subject::Companies
                | Subject::Society
                | Subject::Nature
                | Subject::Rates
                | Subject::Laws
                | Subject::Government
                | Subject::Works
                | Subject::Causes
        )
    );
    !everyday || world.state().population.of_towns(world.geography().municipalities_of(id)) >= FEW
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
        if at.is_none() {
            // The news of the world is about places many people live in. A small island tells its own in its panel.
            play.look(|world| found.retain(|(_, event)| is_large(world, event)))?;
        }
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
