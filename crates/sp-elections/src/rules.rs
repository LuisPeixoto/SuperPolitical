//! What a campaign is made of, what is asked in a debate and what people organize for. All of it is data (ARQ-08).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sp_society::mood::Crowd;

pub const CROWDS: usize = Crowd::COUNT;
/// By the name in the files. The order is the one of `Crowd`.
const NAMES: [&str; CROWDS] = ["formal", "informal", "servant", "owner", "farmer", "retired", "student", "idle"];

/// Points for each crowd. A hundred of them double the votes of somebody there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "BTreeMap<String, i64>", into = "BTreeMap<String, i64>")]
pub struct Moods(pub [i64; CROWDS]);

impl TryFrom<BTreeMap<String, i64>> for Moods {
    type Error = String;

    fn try_from(map: BTreeMap<String, i64>) -> Result<Self, String> {
        let mut moods = [0; CROWDS];
        for (name, points) in map {
            let at = NAMES.iter().position(|&one| one == name).ok_or_else(|| format!("{name} is not a crowd"))?;
            if points.abs() > 100 {
                return Err(format!("{name}: {points} points are too many"));
            }
            moods[at] = points;
        }
        Ok(Self(moods))
    }
}

impl From<Moods> for BTreeMap<String, i64> {
    fn from(moods: Moods) -> Self {
        NAMES.iter().zip(moods.0).map(|(name, points)| ((*name).to_owned(), points)).collect()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Named {
    pub id: String,
    pub pt: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Tone {
    #[serde(flatten)]
    pub name: Named,
    pub moods: Moods,
    /// How likely it is to go wrong in a debate, in a hundred.
    pub risk: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Role {
    #[serde(flatten)]
    pub name: Named,
    /// The skill it needs, by its position in the traits.
    pub skill: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StopKind {
    #[serde(flatten)]
    pub name: Named,
    pub moods: Moods,
    pub near: i64,
    pub money: i64,
    pub tired: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PromiseKind {
    #[serde(flatten)]
    pub name: Named,
    pub moods: Moods,
    pub law: String,
    pub topic: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Channel {
    #[serde(flatten)]
    pub name: Named,
    pub moods: Moods,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Institute {
    #[serde(flatten)]
    pub name: Named,
    pub sample: i64,
    /// Above zero it favours who governs, in thousandths of the votes.
    pub bias: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Paper {
    #[serde(flatten)]
    pub name: Named,
    pub stance: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CampaignRules {
    pub tones: Vec<Tone>,
    pub roles: Vec<Role>,
    pub stops: Vec<StopKind>,
    pub promises: Vec<PromiseKind>,
    pub channels: Vec<Channel>,
    pub institutes: Vec<Institute>,
    pub press: Vec<Paper>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub kind: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub moods: Moods,
    pub base: i64,
    pub risk: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Question {
    pub number: u8,
    pub id: String,
    pub topic: String,
    /// 0 for who runs, 1 for who governs.
    pub office: u8,
    pub pt: String,
    pub en: String,
    pub answers: Vec<Reply>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cause {
    pub number: u8,
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    pub crowd: String,
    pub force: String,
    pub icon: String,
    pub economy: i64,
    pub customs: i64,
    pub law: String,
}

impl Cause {
    pub fn crowd(&self) -> usize {
        NAMES.iter().position(|&name| name == self.crowd).unwrap_or(0)
    }
}

#[derive(Deserialize)]
struct Questions {
    questions: Vec<Question>,
}

#[derive(Deserialize)]
struct Causes {
    causes: Vec<Cause>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ElectionRules {
    #[serde(flatten)]
    pub campaign: CampaignRules,
    pub questions: Vec<Question>,
    pub causes: Vec<Cause>,
}

impl ElectionRules {
    fn read() -> Result<Self, String> {
        let wrong = |name: &str, why: serde_json::Error| format!("{name}.json: {why}");
        let campaign: CampaignRules = serde_json::from_str(include_str!("../../../data/elections/campaign.json"))
            .map_err(|why| wrong("campaign", why))?;
        let Questions { questions } = serde_json::from_str(include_str!("../../../data/elections/questions.json"))
            .map_err(|why| wrong("questions", why))?;
        let Causes { causes } = serde_json::from_str(include_str!("../../../data/elections/causes.json"))
            .map_err(|why| wrong("causes", why))?;
        let law = |id: &str| sp_government::rules().laws.iter().any(|law| law.id == id);
        if let Some(id) =
            campaign.promises.iter().map(|one| &one.law).chain(causes.iter().map(|one| &one.law)).find(|id| !law(id))
        {
            return Err(format!("there is no law called {id}"));
        }
        if let Some(one) = questions.iter().find(|one| one.answers.len() != 4) {
            return Err(format!("{}: every question has four answers", one.id));
        }
        if let Some(one) = causes.iter().find(|one| !NAMES.contains(&one.crowd.as_str())) {
            return Err(format!("{}: {} is not a crowd", one.id, one.crowd));
        }
        Ok(Self { campaign, questions, causes })
    }

    pub fn cause(&self, number: u8) -> Option<&Cause> {
        self.causes.iter().find(|cause| cause.number == number)
    }

    pub fn question(&self, number: u8) -> Option<&Question> {
        self.questions.iter().find(|question| question.number == number)
    }
}

/// The rules of campaigns.
///
/// # Panics
///
/// When the files that come with the program are wrong, which a test makes impossible.
pub fn election_rules() -> &'static ElectionRules {
    static RULES: OnceLock<ElectionRules> = OnceLock::new();
    RULES.get_or_init(|| ElectionRules::read().unwrap_or_else(|why| panic!("the rules of campaigns are wrong: {why}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_right() {
        let rules = election_rules();
        assert!(rules.questions.iter().filter(|one| one.office == 0).count() >= 12);
        assert!(rules.questions.iter().filter(|one| one.office == 1).count() >= 5);
        assert!(rules.causes.len() >= 10 && rules.campaign.promises.len() >= 10);
        let numbers: std::collections::BTreeSet<u8> = rules.questions.iter().map(|one| one.number).collect();
        assert_eq!(numbers.len(), rules.questions.len());
    }
}
