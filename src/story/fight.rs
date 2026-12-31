//! The last seven days as a fight with the foe of the week: each day is a blow, or a rest.

use crate::data::{Day, day_number};

/// One day of the fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    /// How much life the blow takes; 0 on a day of rest.
    pub blow: u32,
    /// The life the foe has left after it.
    pub life: u32,
}

/// Which of `foes` has the week of a date, given as `YYYY-MM-DD`. A week begins on Monday.
pub fn foe_of(foes: &[&str], collected: &str) -> usize {
    // 1970 began on a Thursday.
    let week = (day_number(collected).unwrap_or_default() + 3).div_euclid(7);
    week.rem_euclid(foes.len() as i64) as usize
}

/// The fight of a week, whose last day is today: each contribution takes a life, and the foe has as
/// many.
pub fn turns(week: &[Day]) -> [Turn; 7] {
    // A profile younger than a week rested before.
    let mut blows = [0; 7];
    for (blow, day) in blows.iter_mut().rev().zip(week.iter().rev()) {
        *blow = day.count;
    }
    // Even after a week of rest the foe has some life.
    let mut life = blows.iter().sum::<u32>().max(1);
    blows.map(|blow| {
        life -= blow;
        Turn { blow, life }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::civil_date;

    /// The blow and the life left of each day, after these counts.
    fn told(counts: &[u32]) -> [(u32, u32); 7] {
        let day = |&count: &u32| Day {
            date: String::new(),
            weekday: 0,
            count,
        };
        let week: Vec<Day> = counts.iter().map(day).collect();
        turns(&week).map(|turn| (turn.blow, turn.life))
    }

    #[test]
    fn a_foe_stays_for_a_week_from_monday() {
        let foes = ["bug", "clash", "leak"];
        let monday = foe_of(&foes, "2026-12-28");
        assert_eq!(foe_of(&foes, "2026-12-27"), (monday + 2) % 3);
        assert_eq!(foe_of(&foes, "2027-01-03"), monday);
        assert_eq!(foe_of(&foes, "2027-01-04"), (monday + 1) % 3);
        // The first Monday after 1970 began has the second foe, as the days before it had the first.
        assert_eq!(foe_of(&foes, "1970-01-01"), 0);
        assert_eq!(foe_of(&foes, "1970-01-05"), 1);
        // Everybody has a turn before the first comes back.
        let weeks = (0..6).map(|week| foe_of(&foes, &civil_date(4 + week * 7)));
        assert_eq!(weeks.collect::<Vec<_>>(), [1, 2, 0, 1, 2, 0]);
    }

    #[test]
    fn the_blows_of_a_week_take_the_whole_life() {
        let expected = [
            (23, 114),
            (0, 114),
            (0, 114),
            (0, 114),
            (71, 43),
            (40, 3),
            (3, 0),
        ];
        assert_eq!(told(&[23, 0, 0, 0, 71, 40, 3]), expected);
    }

    #[test]
    fn an_idle_week_leaves_the_foe_alive() {
        assert_eq!(told(&[0; 7]), [(0, 1); 7]);
        assert_eq!(told(&[]), [(0, 1); 7]);
    }

    #[test]
    fn with_fewer_days_than_a_week_the_last_is_still_today() {
        let rest = (0, 7);
        let expected = [rest, rest, rest, rest, rest, (5, 2), (2, 0)];
        assert_eq!(told(&[5, 2]), expected);
    }
}
