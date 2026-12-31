//! The weather over the places of a game, one for all of them.

use crate::noise::noise;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Weather {
    #[default]
    Clear,
    Rain,
    Snow,
    Fog,
    Night,
}

/// The weather of the game of a turn, clear in half of them. `person` and `game` are the seeds of who looks and
/// of this one game. Two games in a row may both be clear, but any other weather waits for a game at least:
/// what falls from the sky comes in every second game, and what dims it in those between.
pub fn weather(person: i64, game: i64, turn: u64, is_winter: bool) -> Weather {
    if noise(game, 0) < 0.5 {
        return Weather::Clear;
    }
    let chance = noise(game, 1);
    if (turn % 2 == 0) == (person % 2 == 0) {
        let snow = if is_winter { 0.8 } else { 0.2 };
        if chance < snow {
            Weather::Snow
        } else {
            Weather::Rain
        }
    } else if chance < 0.5 {
        Weather::Fog
    } else {
        Weather::Night
    }
}

/// Whether a `YYYY-MM-DD` date is from December to February.
pub fn is_winter(date: &str) -> bool {
    matches!(date.get(5..7), Some("12" | "01" | "02"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// How many of 4000 games have each weather, for two people.
    fn shares(is_winter: bool) -> BTreeMap<Weather, usize> {
        let mut shares = BTreeMap::new();
        for person in [7, 8] {
            let games: Vec<Weather> = (0..2000)
                .map(|turn| weather(person, 1000 * person + turn as i64, turn, is_winter))
                .collect();
            for pair in games.windows(2) {
                assert!(pair[0] == Weather::Clear || pair[0] != pair[1], "{pair:?}");
            }
            for game in games {
                *shares.entry(game).or_default() += 1;
            }
        }
        shares
    }

    #[test]
    fn half_of_the_games_are_clear_and_no_other_weather_comes_twice_running() {
        let (summer, winter) = (shares(false), shares(true));
        for (weather, in_summer, in_winter) in [
            (Weather::Clear, 1900..2100, 1900..2100),
            (Weather::Rain, 700..900, 150..250),
            (Weather::Snow, 150..250, 700..900),
            (Weather::Fog, 420..580, 420..580),
            (Weather::Night, 420..580, 420..580),
        ] {
            assert!(in_summer.contains(&summer[&weather]), "{summer:?}");
            assert!(in_winter.contains(&winter[&weather]), "{winter:?}");
        }
        // The last turn there is, too.
        assert_eq!(weather(1, 1, u64::MAX, true), weather(1, 1, u64::MAX, true));
    }

    #[test]
    fn winter_is_told_by_the_month() {
        let winter = ["2026-12-01", "2027-01-31", "2028-02-29"];
        assert!(winter.into_iter().all(is_winter));
        let others = ["2026-11-30", "2027-03-01", "2027-06-12", "", "12"];
        assert!(!others.into_iter().any(is_winter));
    }
}
