//! What the last seven whole days were like, and so what happens in them: a fight with the foe of the
//! week, which each day strikes or leaves in peace, or a rest.

use super::look::Look;
use crate::data::{Day, day_number};
use crate::noise::noise;
use std::cmp::Reverse;

/// How many weeks before this one say what a week of this person is like.
const WEEKS: usize = 8;

/// How the week ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Chapter {
    /// Nobody fights.
    Rest,
    /// The foe stands, and the party leaves in one piece.
    Retreat,
    Triumph,
    Victory,
}

/// One day of the fight. The party is told by position: the hero is 0, then come the agents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    /// How much life the blow takes; 0 on a day of rest.
    pub blow: u32,
    /// The life the foe has left after it.
    pub life: u64,
    /// Who strikes, if anybody does.
    pub striker: Option<usize>,
    /// Whether it is the blow of the best day.
    pub is_critical: bool,
    /// Whom the foe makes stagger, on a day when it can answer. It costs nothing.
    pub staggers: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    pub chapter: Chapter,
    /// The life the foe begins with.
    pub life: u64,
    pub turns: [Turn; 7],
    /// Whether the last day is the best of eight weeks, to be told as news.
    pub is_best: bool,
    /// How it looks this time, which changes nothing of the above.
    pub look: Look,
}

/// Which of `foes` has the week of the last whole day before a date, given as `YYYY-MM-DD`. A week
/// begins on Monday.
pub fn foe_of(foes: &[&str], collected: &str) -> usize {
    // 1970 began on a Thursday.
    let week = (today(collected) - 1 + 3).div_euclid(7);
    week.rem_euclid(foes.len() as i64) as usize
}

/// The contributions of the seven days before `collected`, oldest first. That day is not over yet. A
/// profile younger than a week rested before.
pub fn week(days: &[Day], collected: &str) -> [u32; 7] {
    let mut week = [0; 7];
    for (ago, count) in past(days, collected) {
        if let Some(day) = 7_usize.checked_sub(ago).and_then(|day| week.get_mut(day)) {
            *day = count;
        }
    }
    week
}

pub fn chapter(days: &[Day], collected: &str) -> Chapter {
    let week = total(&week(days, collected));
    // Everything is compared as whole numbers, with the double of the typical week.
    let typical = double_typical(days, collected);
    match () {
        () if week == 0 || week * 10 < typical => Chapter::Rest,
        () if week * 5 < typical => Chapter::Retreat,
        () if typical > 0 && week * 4 >= typical * 3 => Chapter::Triumph,
        () => Chapter::Victory,
    }
}

/// The fight of the week, made by the hero and as many agents as there are in `merged`, which has the
/// merged pull requests of each. What the days do not decide is by chance, the same for the same day.
pub fn fight(days: &[Day], collected: &str, merged: &[u32]) -> Fight {
    let (week, typical) = (week(days, collected), double_typical(days, collected));
    // A won week ends with its last active day, and in a retreat the foe keeps something.
    let life = total(&week).max(typical.div_ceil(5)).max(1);
    let best = (0..week.len()).max_by_key(|&day| (week[day], Reverse(day)));
    let champion = (0..merged.len()).max_by_key(|&agent| (merged[agent], Reverse(agent)));
    let first = today(collected) - 7;

    let mut left = life;
    let turns = std::array::from_fn(|day| {
        let blow = week[day];
        left -= u64::from(blow);
        let someone = |draw| {
            let chance = noise(first + day as i64, draw);
            (chance * (merged.len() + 1) as f64) as usize
        };
        let is_critical = blow > 0 && best == Some(day);
        let striker = match champion {
            _ if blow == 0 => None,
            _ if !is_critical => Some(someone(3)),
            champion => Some(champion.map_or(0, |agent| agent + 1)),
        };
        // An empty day is a rest, and nothing bad happens; nor can a foe that has fallen answer.
        let is_weak = blow > 0 && left > 0 && u64::from(blow) * 14 < typical;
        Turn {
            blow,
            life: left,
            striker,
            is_critical,
            staggers: is_weak.then(|| someone(4)),
        }
    });
    Fight {
        chapter: chapter(days, collected),
        life,
        turns,
        is_best: false,
        look: Look::default(),
    }
}

/// The double of the median of the weeks before this one, or of the whole ones there are: with an even
/// number of them the median may be half a contribution. 0 without any.
fn double_typical(days: &[Day], collected: &str) -> u64 {
    let (mut weeks, mut oldest) = ([0; WEEKS], 0);
    for (ago, count) in past(days, collected) {
        oldest = oldest.max(ago);
        if let Some(week) = (ago - 1).checked_sub(7)
            && let Some(week) = weeks.get_mut(week / 7)
        {
            *week += u64::from(count);
        }
    }
    let whole = &mut weeks[..(oldest / 7).saturating_sub(1).min(WEEKS)];
    whole.sort_unstable();
    match whole.len() {
        0 => 0,
        count => whole[(count - 1) / 2] + whole[count / 2],
    }
}

/// The days that are over, each by how many days ago it was, from 1 on.
fn past(days: &[Day], collected: &str) -> impl Iterator<Item = (usize, u32)> {
    let today = today(collected);
    days.iter().filter_map(move |day| {
        let ago = usize::try_from(today - day_number(&day.date)?).ok()?;
        (ago > 0).then_some((ago, day.count))
    })
}

fn today(collected: &str) -> i64 {
    day_number(collected).unwrap_or_default()
}

fn total(week: &[u32]) -> u64 {
    week.iter().copied().map(u64::from).sum()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::data::civil_date;

    pub const TODAY: &str = "2026-12-30";

    /// The days up to the one before `TODAY`, with these contributions, oldest first.
    pub fn days(counts: &[u32]) -> Vec<Day> {
        let first = today(TODAY) - counts.len() as i64;
        let day = |(number, &count): (i64, &u32)| Day {
            date: civil_date(number),
            weekday: (number + 4).rem_euclid(7) as u8,
            count,
        };
        (first..).zip(counts).map(day).collect()
    }

    /// Eight weeks of so many contributions each, then these days.
    pub fn after(typical: u32, week: [u32; 7]) -> Vec<Day> {
        let before = [0, 0, 0, typical, 0, 0, 0].repeat(WEEKS);
        days(&[&before[..], &week].concat())
    }

    fn told(days: &[Day]) -> Fight {
        fight(days, TODAY, &[4, 9])
    }

    #[test]
    fn a_foe_stays_for_the_seven_days_from_a_monday() {
        let foes = ["bug", "clash", "leak"];
        // The game of a Tuesday is the first after a Monday is over.
        let tuesday = foe_of(&foes, "2026-12-29");
        assert_eq!(foe_of(&foes, "2026-12-28"), (tuesday + 2) % 3);
        assert_eq!(foe_of(&foes, "2027-01-04"), tuesday);
        assert_eq!(foe_of(&foes, "2027-01-05"), (tuesday + 1) % 3);
        // The first Monday after 1970 began has the second foe, as the days before it had the first.
        assert_eq!(foe_of(&foes, "1970-01-02"), 0);
        assert_eq!(foe_of(&foes, "1970-01-06"), 1);
        // Everybody has a turn before the first comes back.
        let weeks = (0..6).map(|week| foe_of(&foes, &civil_date(5 + week * 7)));
        assert_eq!(weeks.collect::<Vec<_>>(), [1, 2, 0, 1, 2, 0]);
    }

    #[test]
    fn the_week_is_the_seven_days_that_are_over() {
        let mut days = days(&[9, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(week(&days, TODAY), [1, 2, 3, 4, 5, 6, 7]);
        // What was done today, or tomorrow for who lives east of here, waits for its turn.
        for date in [TODAY, "2026-12-31"] {
            days.push(Day {
                date: date.to_owned(),
                weekday: 0,
                count: 1_000,
            });
        }
        assert_eq!(week(&days, TODAY), [1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(week(&days[5..], TODAY), [0, 0, 0, 0, 5, 6, 7]);
        assert_eq!(week(&days, "no date"), [0; 7]);
    }

    #[test]
    fn each_chapter_begins_at_its_border() {
        use Chapter::*;
        for (typical, week, expected) in [
            (100, 19, Rest),
            (100, 20, Retreat),
            (100, 39, Retreat),
            (100, 40, Victory),
            (100, 149, Victory),
            (100, 150, Triumph),
            // The border may be between two whole numbers.
            (7, 1, Rest),
            (7, 2, Retreat),
            (7, 3, Victory),
            (7, 10, Victory),
            (7, 11, Triumph),
            (1, 1, Victory),
            (1, 2, Triumph),
            // Without a typical week, or back from a pause.
            (0, 0, Rest),
            (0, 1, Victory),
            (0, 5_000, Victory),
            (50, 0, Rest),
        ] {
            let days = after(typical, [0, week, 0, 0, 0, 0, 0]);
            assert_eq!(chapter(&days, TODAY), expected, "{week} of {typical}");
        }
    }

    #[test]
    fn the_typical_week_is_the_middle_one_of_the_whole_weeks_there_are() {
        let of = |weeks: &[u32]| {
            let before = weeks.iter().flat_map(|&week| [week, 0, 0, 0, 0, 0, 0]);
            let counts: Vec<u32> = before.chain([0; 7]).collect();
            double_typical(&days(&counts), TODAY)
        };
        // One huge week changes nothing, and what is older than eight is forgotten.
        assert_eq!(of(&[900, 3, 3, 3, 3, 3, 3, 3, 9_000]), 6);
        assert_eq!(of(&[1, 2, 3, 4, 5, 6, 7, 8]), 9);
        assert_eq!(of(&[7]), 14);
        assert_eq!(of(&[]), 0);
        // Six days are no week.
        let days = days(&[50; 7 + 6]);
        assert_eq!(double_typical(&days, TODAY), 0);
        assert_eq!(chapter(&days, TODAY), Chapter::Victory);
        assert_eq!(double_typical(&[], TODAY), 0);
    }

    #[test]
    fn a_won_week_ends_with_its_last_active_day() {
        let fight = told(&after(140, [23, 0, 0, 0, 71, 40, 0]));
        assert_eq!((fight.chapter, fight.life), (Chapter::Victory, 134));
        let lives = fight.turns.map(|turn| (turn.blow, turn.life));
        let expected = [
            (23, 111),
            (0, 111),
            (0, 111),
            (0, 111),
            (71, 40),
            (40, 0),
            (0, 0),
        ];
        assert_eq!(lives, expected);
    }

    #[test]
    fn in_a_retreat_the_foe_keeps_some_life() {
        for typical in 1..200 {
            for week in 1..=typical {
                let fight = told(&after(typical, [0, 0, 0, 0, 0, 0, week]));
                let left = fight.turns[6].life;
                match fight.chapter {
                    Chapter::Retreat | Chapter::Rest => assert!(left > 0, "{week} of {typical}"),
                    _ => assert_eq!(left, 0, "{week} of {typical}"),
                }
            }
        }
    }

    #[test]
    fn the_first_of_the_best_days_is_the_critical_blow() {
        let critical = |week: [u32; 7], merged: &[u32]| {
            let turns = fight(&after(0, week), TODAY, merged).turns;
            let critical: Vec<_> = (0..7).filter(|&day| turns[day].is_critical).collect();
            critical
                .first()
                .map(|&day| (critical.len(), day, turns[day].striker.unwrap()))
        };
        let week = [1, 8, 0, 8, 2, 0, 8];
        // The agent with most pull requests strikes it, the first of equals, or else the hero.
        assert_eq!(critical(week, &[4, 9]), Some((1, 1, 2)));
        assert_eq!(critical(week, &[9, 9]), Some((1, 1, 1)));
        assert_eq!(critical(week, &[0]), Some((1, 1, 1)));
        assert_eq!(critical(week, &[]), Some((1, 1, 0)));
        assert_eq!(critical([0; 7], &[4, 9]), None);
    }

    #[test]
    fn the_foe_answers_on_a_weak_day_and_never_on_an_empty_one() {
        // A seventh of a week of 70 is ten.
        let turns = told(&after(70, [0, 1, 9, 10, 11, 0, 30])).turns;
        let answers = turns.map(|turn| turn.staggers.is_some());
        assert_eq!(answers, [false, true, true, false, false, false, false]);
        let strikes = turns.map(|turn| turn.striker.is_some());
        assert_eq!(strikes, [false, true, true, true, true, false, true]);
        // The blow that ends the fight has no answer, however weak.
        let turns = told(&after(70, [60, 0, 0, 0, 0, 0, 1])).turns;
        assert_eq!((turns[6].blow, turns[6].life), (1, 0));
        assert!(turns.iter().all(|turn| turn.staggers.is_none()));
        // Without a typical week no day is weak.
        let turns = told(&after(0, [1; 7])).turns;
        assert!(turns.iter().all(|turn| turn.staggers.is_none()));
    }

    #[test]
    fn a_day_has_the_same_people_in_every_game() {
        let days = after(700, [90, 1, 2, 3, 4, 5, 6]);
        let tomorrow = civil_date(today(TODAY) + 1);
        for merged in [&[4, 9][..], &[4], &[]] {
            let [now, then] = [TODAY, &tomorrow].map(|date| fight(&days, date, merged).turns);
            let who = |turn: &Turn| (turn.striker, turn.staggers);
            // All but the best day of each week: that blow is not by chance.
            for day in 0..5 {
                assert_eq!(who(&now[day + 1]), who(&then[day]), "{merged:?}, {day}");
            }
            let party = 0..=merged.len();
            let people = now.iter().flat_map(|turn| [turn.striker, turn.staggers]);
            assert!(people.flatten().all(|one| party.contains(&one)));
        }
        // Everybody has a part, sooner or later.
        let mut seen = [[false; 3]; 2];
        for day in 0..60 {
            let days = after(700, [90, 1, 1, 1, 1, 1, 1]);
            let date = civil_date(today(TODAY) + day);
            let days: Vec<Day> = days
                .into_iter()
                .map(|one| Day {
                    date: civil_date(today(&one.date) + day),
                    ..one
                })
                .collect();
            let turn = fight(&days, &date, &[4, 9]).turns[6];
            seen[0][turn.striker.unwrap()] = true;
            seen[1][turn.staggers.unwrap()] = true;
        }
        assert_eq!(seen, [[true; 3]; 2]);
    }

    #[test]
    fn no_number_is_too_large() {
        let huge = [u32::MAX; 7 * (WEEKS + 1)];
        let fight = told(&days(&huge));
        assert_eq!(fight.chapter, Chapter::Victory);
        assert_eq!(fight.turns[6].life, 0);
        // A day that alone is more than the rest of the year.
        let fight = told(&after(9, [0, 0, u32::MAX, 0, 0, 0, 0]));
        assert_eq!((fight.chapter, fight.turns[2].life), (Chapter::Triumph, 0));
    }
}
