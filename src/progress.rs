//! How far a person has come, counted from the calendar and from what earlier runs left. Only whole
//! days count, those before the one of the reading, as that one is not over.

use crate::data::{Day, Usage, civil_date, day_number};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The last whole days, which each run counts again: GitHub adds days that are past, as those of the
/// commits of a branch that is merged late.
const OPEN: i64 = 30;
/// The empty days in a row that put the streak out.
const REST: u32 = 7;
/// The active days it takes to go down a floor.
const FLOOR: u32 = 7;

/// How far a person has come, and what the next run needs to go on from here. A file may lack a number
/// that a later version added: the others are still good.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Progress {
    /// Never less than was shown before, as the levels.
    pub(crate) floor: u32,
    pub(crate) level: u32,
    /// The active days since the last seven empty ones in a row.
    pub(crate) streak: u32,
    /// The level of each agent, by its id.
    pub(crate) agents: BTreeMap<String, u32>,
    /// The last day in `closed`, as `YYYY-MM-DD`.
    until: String,
    closed: Tally,
}

/// What some days add up to.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq)]
#[serde(default)]
struct Tally {
    /// The days with contributions.
    active: u32,
    contributions: u64,
    streak: u32,
    /// The empty days in a row at the end.
    empty: u32,
}

impl Tally {
    /// Adds the contributions of the next day.
    fn add(&mut self, count: u32) {
        if count == 0 {
            self.empty = self.empty.saturating_add(1);
            if self.empty >= REST {
                self.streak = 0;
            }
            return;
        }
        self.empty = 0;
        self.active = self.active.saturating_add(1);
        self.streak = self.streak.saturating_add(1);
        self.contributions = self.contributions.saturating_add(count.into());
    }
}

impl Progress {
    /// Goes on from what an earlier run left, or from the first day of the calendar when there is nothing
    /// or its last day cannot be right. `collected` is the day of the reading.
    pub(crate) fn count(
        kept: Option<Progress>,
        collected: &str,
        days: &[Day],
        agents: &[Usage],
    ) -> Progress {
        let mut come = kept.unwrap_or_default();
        for used in agents {
            let level = come.agents.entry(used.agent.clone()).or_default();
            *level = (*level).max(used.pull_requests.isqrt()).max(1);
        }
        come.floor = come.floor.max(1);
        come.level = come.level.max(1);

        let days = days
            .iter()
            .filter_map(|day| Some((day_number(&day.date)?, day.count)));
        // A file edited by hand may have them twice or in no order.
        let days: BTreeMap<i64, u32> = days.collect();
        // Without a calendar no day is closed: the next run catches them up.
        let Some((&last, _)) = days.last_key_value() else {
            return come;
        };
        let yesterday = day_number(collected).unwrap_or(last) - 1;
        // One after yesterday comes from a clock that was wrong.
        let from = day_number(&come.until).filter(|&until| until <= yesterday);
        let (from, closed) = from.map_or((i64::MIN, Tally::default()), |from| (from, come.closed));

        let until = from.max(yesterday - OPEN);
        // Days that are not in the calendar are neither active nor empty.
        let sum = |mut tally: Tally, after: i64, to: i64| {
            let some = days.iter().filter(|&(&day, _)| after < day && day <= to);
            some.for_each(|(_, &count)| tally.add(count));
            tally
        };
        come.closed = sum(closed, from, until);
        come.until = civil_date(until);
        let now = sum(come.closed, until, yesterday);

        come.floor = come.floor.max(1 + now.active / FLOOR);
        // The root of a u64 is a u32, and that of its quarter leaves room for one more.
        let level = 1 + (now.contributions / 4).isqrt() as u32;
        come.level = come.level.max(level);
        come.streak = now.streak;
        come
    }

    /// The level of an agent, by its id; one that signed nothing is at the first.
    pub(crate) fn agent(&self, id: &str) -> u32 {
        self.agents.get(id).copied().unwrap_or(1)
    }
}

/// Reads what an earlier run left, or nothing if it is damaged: the rest of the file is still good.
pub fn if_whole<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    from: D,
) -> Result<Option<T>, D::Error> {
    Ok(serde_json::from_value(Value::deserialize(from)?).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The day of the first run, long after 1970.
    const START: i64 = 20_000;

    fn calendar(days: impl Iterator<Item = i64>, count: impl Fn(i64) -> u32) -> Vec<Day> {
        let day = |day| Day {
            date: civil_date(day),
            weekday: 0,
            count: count(day),
        };
        days.map(day).collect()
    }

    /// A run on `today`, which GitHub shows with the year before it.
    fn run(kept: Option<&Progress>, today: i64, count: impl Fn(i64) -> u32) -> Progress {
        let days = calendar(today - 365..=today, count);
        Progress::count(kept.cloned(), &civil_date(today), &days, &[])
    }

    /// A run on each of these days, from nothing.
    fn runs(days: impl Iterator<Item = i64>, count: impl Fn(i64) -> u32) -> Progress {
        let run = |kept: Option<Progress>, day| Some(run(kept.as_ref(), day, &count));
        days.fold(None, run).unwrap()
    }

    fn signed(agent: &str, pull_requests: u32) -> Usage {
        Usage {
            agent: agent.to_owned(),
            pull_requests,
            merged: 0,
        }
    }

    fn measures(progress: &Progress) -> (u32, u32, u32) {
        (progress.floor, progress.streak, progress.level)
    }

    #[test]
    fn a_floor_is_seven_active_days_and_a_level_grows_with_the_square_root() {
        for (active, each, expected) in [
            (0, 0, (1, 0, 1)),
            (6, 1, (1, 6, 2)),
            (7, 1, (2, 7, 2)),
            (1, 15, (1, 1, 2)),
            (1, 16, (1, 1, 3)),
            (1, 7902, (1, 1, 45)),
            (365, 9_000, (53, 365, 907)),
        ] {
            let count = |day| if day >= START - active { each } else { 0 };
            let found = run(None, START, count);
            assert_eq!(measures(&found), expected, "{active} days of {each}");
        }
    }

    #[test]
    fn the_day_of_the_reading_does_not_count_yet() {
        let count = |day| u32::from(day >= START);
        assert_eq!(measures(&run(None, START, count)), (1, 0, 1));
        assert_eq!(measures(&run(None, START + 1, count)), (1, 1, 1));
    }

    #[test]
    fn six_empty_days_leave_the_streak_and_the_seventh_puts_it_out() {
        let count = |day| u32::from(day < START);
        for (empty, streak) in [(0, 365), (1, 364), (6, 359), (7, 0), (8, 0)] {
            // The calendar holds a day less of the streak each day.
            assert_eq!(run(None, START + empty, count).streak, streak, "{empty}");
        }
        // Also when the days before them are closed, and a run a day keeps all of it.
        for (empty, streak) in [(6, 365), (7, 0), (40, 0)] {
            assert_eq!(runs(START..=START + empty, count).streak, streak, "{empty}");
        }
        // It starts again from the first day that is not empty.
        let back = |day| u32::from(!(START..START + 10).contains(&day));
        assert_eq!(runs(START..=START + 12, back).streak, 2);
    }

    #[test]
    fn a_branch_merged_after_ten_days_fills_days_that_were_empty() {
        let before = |day| u32::from(day < START - 10);
        let late = |day| u32::from(day < START);
        let kept = runs(START - 60..=START, before);
        assert_eq!(kept.streak, 0);
        let merged = run(Some(&kept), START, late);
        assert_eq!(merged, runs(START - 60..=START, late));
        assert_eq!(merged.streak, 365 + 60);
    }

    #[test]
    fn days_without_a_run_are_caught_up() {
        let count = |day: i64| (day % 5) as u32;
        let daily = runs(START..=START + 300, count);
        for missed in [1, 29, 30, 31, 200, 300] {
            let kept = runs(START..=START + 300 - missed, count);
            assert_eq!(run(Some(&kept), START + 300, count), daily, "{missed}");
        }
    }

    #[test]
    fn a_second_run_in_a_day_changes_nothing() {
        let count = |day: i64| (day % 9) as u32;
        let first = runs(START..=START + 40, count);
        assert_eq!(run(Some(&first), START + 40, count), first);
        // Nor does one of the day before, as with a clock put right, count a day twice.
        let back = run(Some(&first), START + 39, count);
        assert_eq!(run(Some(&back), START + 40, count), first);
    }

    #[test]
    fn after_more_than_a_year_what_is_there_is_counted() {
        let first = run(None, START, |_| 1);
        assert_eq!(first.closed.active, 335);
        // The calendar begins on the day after the last one closed.
        let whole = run(Some(&first), START + 365 - 30, |_| 1);
        assert_eq!(whole.streak, 365 + 335);
        // It begins 465 days later: nobody knows of those, so they are no rest either.
        let later = run(Some(&first), START + 800, |_| 1);
        assert_eq!(measures(&later), (101, 335 + 365, 14));
    }

    #[test]
    fn never_is_less_shown_but_for_the_streak() {
        let days = calendar(START - 365..=START, |_| 40);
        let agents = [signed("claude", 230), signed("pi", 1)];
        let count = |kept, days: &[Day], agents: &[Usage]| {
            Progress::count(kept, &civil_date(START), days, agents)
        };
        let before = count(None, &days, &agents);
        let levels = |progress: &Progress| ["claude", "pi", "codex"].map(|id| progress.agent(id));
        assert_eq!(levels(&before), [15, 1, 1]);
        // A repository of theirs was made private.
        let after = count(
            Some(before.clone()),
            &calendar(START - 365..=START, |_| 0),
            &[signed("claude", 3), signed("codex", 4)],
        );
        assert_eq!((after.floor, after.level), (before.floor, before.level));
        assert_eq!((after.streak, levels(&after)), (0, [15, 1, 2]));
    }

    #[test]
    fn a_new_account_starts_from_the_first_floor() {
        let new = Progress::count(None, &civil_date(START), &[], &[]);
        assert_eq!(measures(&new), (1, 0, 1));
        let day = calendar(START..=START, |_| 5);
        let next = Progress::count(Some(new), &civil_date(START + 1), &day, &[]);
        assert_eq!(measures(&next), (1, 1, 2));
    }

    #[test]
    fn a_last_day_that_cannot_be_right_costs_the_totals_alone() {
        let count = |day: i64| (day % 3) as u32;
        let right = Progress {
            floor: 1_000,
            level: 1_000,
            agents: [("claude".to_owned(), 1_000)].into(),
            ..run(None, START, count)
        };
        for until in ["", "lately", "9999-12-31", &civil_date(START)] {
            let mut wrong = right.clone();
            wrong.until = until.to_owned();
            wrong.closed.active = 5_000;
            assert_eq!(run(Some(&wrong), START, count), right, "{until:?}");
        }
    }

    #[test]
    fn an_empty_calendar_closes_no_day() {
        let count = |day: i64| (day % 5) as u32;
        let daily = runs(START..=START + 41, count);
        let kept = runs(START..=START + 5, count);
        let empty = |kept| Progress::count(kept, &civil_date(START + 40), &[], &[]);
        let nothing = empty(Some(kept.clone()));
        assert_eq!(nothing, kept);
        assert_eq!(run(Some(&nothing), START + 41, count), daily);
        // Also the first time.
        let first = run(Some(&empty(None)), START, count);
        assert_eq!(first, run(None, START, count));
    }

    #[test]
    fn a_file_without_a_newer_number_is_still_good() {
        let whole = Progress {
            floor: 1_000,
            ..run(None, START, |_| 1)
        };
        let whole = serde_json::to_value(whole).unwrap();
        for (table, key) in [("", "streak"), ("", "agents"), ("/closed", "empty")] {
            let mut older = whole.clone();
            let table = older.pointer_mut(table).unwrap().as_object_mut().unwrap();
            table.remove(key).unwrap();
            let older: Option<Progress> = if_whole(older).unwrap();
            let older = older.expect(key);
            assert_eq!((older.floor, older.closed.active), (1_000, 335), "{key}");
        }
    }

    #[test]
    fn no_number_is_too_big() {
        let most = Tally {
            active: u32::MAX,
            contributions: u64::MAX,
            streak: u32::MAX,
            empty: u32::MAX,
        };
        let kept = Progress {
            until: civil_date(START - 100),
            closed: most,
            ..Progress::default()
        };
        let full = run(Some(&kept), START, |_| u32::MAX);
        assert_eq!(full.level, 2_147_483_648);
        assert_eq!((full.floor, full.streak), (1 + u32::MAX / 7, u32::MAX));
        run(Some(&kept), START, |_| 0);
        // Days that are there twice, in no order, or are none.
        let mut days = calendar((START - 9..START).rev().chain(START - 9..START), |_| 1);
        days[3].date = "never".to_owned();
        days[4].date = "9999-12-31".to_owned();
        let found = Progress::count(None, &civil_date(START), &days, &[signed("pi", u32::MAX)]);
        assert_eq!((found.streak, found.agent("pi")), (9, 65_535));
        for collected in ["lately", "0000-01-01", "9999-12-31"] {
            Progress::count(None, collected, &days, &[]);
            Progress::count(Some(kept.clone()), collected, &[], &[]);
        }
    }
}
