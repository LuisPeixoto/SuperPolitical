//! What the file says about what is bought and sold, and about companies and missions of the player.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Good {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub product: usize,
    /// In cents of dollar.
    pub price: i64,
    /// In hundredths of a percent.
    pub moves: i64,
    pub unit_pt: String,
    pub unit_en: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Coin {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub price: i64,
    pub moves: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Fund {
    pub id: String,
    pub pt: String,
    pub en: String,
    /// Shares, bonds and property, in percent.
    pub mix: [i64; 3],
    /// In hundredths of a percent a year.
    pub fee: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChanceRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub note_pt: String,
    pub note_en: String,
    /// In thousandths of what the company sells in a year.
    pub size: i64,
    pub public: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MissionRule {
    pub id: String,
    pub pt: String,
    pub en: String,
    pub days: i32,
    pub hard: i64,
    pub trust: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct MarketRules {
    pub goods: Vec<Good>,
    pub coins: Vec<Coin>,
    pub funds: Vec<Fund>,
    pub chances: Vec<ChanceRule>,
    pub missions: Vec<MissionRule>,
}

/// The rules of the markets.
///
/// # Panics
///
/// When the file that comes with the program is wrong, which a test makes impossible.
pub fn market_rules() -> &'static MarketRules {
    static READ: OnceLock<MarketRules> = OnceLock::new();
    READ.get_or_init(|| {
        let wrong = "the rules of the markets are wrong";
        let rules: MarketRules =
            serde_json::from_str(include_str!("../../../data/progress/markets.json")).expect(wrong);
        assert!(rules.goods.iter().all(|one| one.product < 5 && one.price > 0), "{wrong}");
        assert!(rules.funds.iter().all(|one| one.mix.iter().sum::<i64>() == 100), "{wrong}");
        assert!(!rules.coins.is_empty() && !rules.chances.is_empty() && !rules.missions.is_empty(), "{wrong}");
        rules
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_file_is_right() {
        assert_eq!(super::market_rules().goods.len(), 8);
    }
}
