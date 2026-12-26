//! What the file says about work: professions, exams, interviews and courses.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sp_people::traits::PROFESSIONS;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Title {
    pub f: String,
    pub m: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Words {
    pub pt: String,
    pub en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Profession {
    pub id: String,
    /// The position of the sector whose companies hire it. The last one is the public service.
    pub sector: usize,
    pub levels: Vec<Title>,
    pub exam: Words,
    /// The skill that counts the most.
    pub skill: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Answer {
    pub pt: String,
    pub en: String,
    pub skill: usize,
    pub points: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub answers: Vec<Answer>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Course {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// The skill it raises. Less than nothing is a degree.
    pub skill: i64,
    pub months: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WorkRules {
    pub professions: Vec<Profession>,
    pub questions: Vec<Question>,
    pub courses: Vec<Course>,
}

pub const LEVELS: usize = 4;

/// The rules of work.
///
/// # Panics
///
/// When the file that comes with the program is wrong, which a test makes impossible.
pub fn work_rules() -> &'static WorkRules {
    static RULES: OnceLock<WorkRules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: WorkRules =
            serde_json::from_str(include_str!("../../../data/people/work.json")).expect("the rules of work are wrong");
        assert!(rules.professions.len() == usize::from(PROFESSIONS), "a profession is missing");
        assert!(rules.professions.iter().all(|one| one.levels.len() == LEVELS && one.skill < 6 && one.sector < 9));
        assert!(rules.questions.iter().all(|one| one.answers.len() == 3 && one.answers.iter().all(|a| a.skill < 6)));
        assert!(rules.courses.iter().all(|one| one.skill < 6 && one.months > 0));
        rules
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_file_is_right() {
        assert_eq!(super::work_rules().professions.len(), 15);
    }
}
