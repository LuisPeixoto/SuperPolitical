//! The world cup: thirty-two teams, four years apart. A title is forgotten in about a year, and until then people are happier with everything.

use sp_core::random::stream;
use sp_core::{Because, CountryId, EffectKind, EventKind, News, Topic};
use sp_institutions::Hands;

use crate::rules::culture_rules;
use crate::{Culture, Cup};

const TEAMS: usize = 32;

/// How strong a team is in one game: a stronger one usually wins, and not always.
fn weight(team: i64) -> u32 {
    let above = (team - 40).max(4) as u32;
    above * above
}

/// How likely each country is to win, in thousandths, from the strength of the teams.
pub fn chances(teams: &[(CountryId, i64)]) -> Vec<(CountryId, i64)> {
    // Five games in a row make a small difference a large one.
    let powers: Vec<(CountryId, i64)> =
        teams.iter().map(|&(country, team)| (country, (i64::from(weight(team)) / 40).pow(3).max(1))).collect();
    let all = powers.iter().map(|&(_, power)| power).sum::<i64>().max(1);
    powers.into_iter().map(|(country, power)| (country, power * 1000 / all)).collect()
}

impl Culture {
    /// The teams that would go to the cup today, the strongest first.
    pub fn qualified(&self) -> Vec<(CountryId, i64)> {
        let mut teams: Vec<(CountryId, i64)> =
            self.lives.iter().enumerate().map(|(at, life)| (CountryId(at as u32), life.team)).collect();
        teams.sort_by_key(|&(country, team)| (std::cmp::Reverse(team), country));
        teams.truncate(TEAMS);
        teams
    }

    pub(crate) fn play_cup(&mut self, hands: &mut Hands<'_, '_>) {
        let rules = culture_rules().cup;
        let (year, month, day) = hands.scene.day.parts();
        if month != rules.month || day != rules.day || (year - rules.first).rem_euclid(rules.every) != 0 {
            return;
        }
        let mut random = hands.scene.random(stream::CULTURE, 1 << 30);
        let teams = self.qualified();
        // The strongest do not meet at once: the first plays with the last.
        let mut left: Vec<(CountryId, i64)> = Vec::new();
        for at in 0..teams.len() / 2 {
            left.extend([teams[at], teams[teams.len() - 1 - at]]);
        }
        let mut best = Vec::new();
        while left.len() > 1 {
            let mut won = Vec::new();
            for game in left.as_chunks::<2>().0 {
                let (one, other) = (weight(game[0].1), weight(game[1].1));
                let first = random.chance(one, one + other);
                let (winner, loser) = if first { (game[0], game[1]) } else { (game[1], game[0]) };
                won.push(winner);
                if left.len() <= 4 {
                    best.insert(0, loser.0);
                }
            }
            left = won;
        }
        let Some(&(winner, _)) = left.first() else { return };
        best.insert(0, winner);
        let event = hands.scene.write(
            News::of(EventKind::CupWon, winner)
                .because(Because::Of(Topic::Mood))
                .about(Topic::Mood)
                .with(EffectKind::Country, i64::from(best.get(1).map_or(winner.0, |other| other.0))),
        );
        self.lives[winner.index()].titles = self.lives[winner.index()].titles.saturating_add(1);
        for (at, &country) in best.iter().enumerate() {
            self.cheer(hands, country, [260, 120, 60, 60][at], [26, 10, 5, 5][at]);
        }
        // Who was sure of winning does not forgive an early defeat.
        for &(country, _) in teams.iter().take(5).filter(|(country, _)| !best.contains(country)) {
            self.cheer(hands, country, -90, -9);
        }
        self.cup = Some(Cup { event, day: hands.scene.day, best, received: false });
    }

    /// Joy or sadness of a whole country, and what falls on who governs.
    pub(crate) fn cheer(&mut self, hands: &mut Hands<'_, '_>, country: CountryId, glory: i64, said: i64) {
        self.lives[country.index()].glory += glory;
        let government = &mut hands.governments.nations[country.index()];
        government.said = government.said.map(|now| (now + said).clamp(-150, 150));
    }
}
