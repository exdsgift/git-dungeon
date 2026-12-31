//! The snapshot of a profile's data that every drawing starts from.

use crate::news::Seen;
use crate::progress::{Progress, if_whole};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 86_400;
const DAYS_FROM_YEAR_ZERO_TO_EPOCH: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;

/// Everything read about a profile on one day. Kept between runs, so that each project keeps its
/// place.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub login: String,
    /// The day the data was read, as `YYYY-MM-DD`.
    pub collected: String,
    /// The year the account was created.
    pub(crate) created: u16,
    pub(crate) stars: u32,
    /// The contribution calendar of the last year, oldest first.
    pub(crate) days: Vec<Day>,
    /// The projects shown, in the order they are shown.
    pub repos: Vec<Repo>,
    pub(crate) languages: Vec<Language>,
    pub(crate) agents: Vec<Usage>,
    /// Pull requests merged in the seven days before `collected`.
    pub(crate) merged_week: u32,
    /// The place of each project, by its name. Projects no longer shown stay for some time, to get theirs
    /// back, as long as a reading finds them public. A name
    /// that was found but has no place yet has an empty one.
    #[serde(default)]
    pub places: BTreeMap<String, String>,
    /// How far the person has come. Until [`advance`](Self::advance) it is what an earlier run left.
    #[serde(default, deserialize_with = "if_whole")]
    pub progress: Option<Progress>,
    /// What the last games showed, to know what is new. Until [`compare`](Self::compare) it is what an
    /// earlier run left.
    #[serde(default, deserialize_with = "if_whole")]
    pub seen: Option<Seen>,
    /// The projects that may have had another name, as GitHub did not say. It is asked again, and the
    /// place they have now gives way to that of the old name.
    #[serde(
        default,
        deserialize_with = "if_whole",
        skip_serializing_if = "Option::is_none"
    )]
    pub unsure: Option<BTreeSet<String>>,
}

/// One day of the contribution calendar.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Day {
    pub date: String,
    /// 0 is Sunday.
    pub weekday: u8,
    pub count: u32,
}

/// A project the person contributes to.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Repo {
    /// As `owner/name`.
    pub name: String,
    pub(crate) language: Option<String>,
    pub stars: u32,
    /// Open issues.
    pub issues: u32,
    /// The person's recent commits.
    pub(crate) commits: u32,
}

/// How much code the person's repositories hold in one language.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Language {
    pub name: String,
    pub bytes: u64,
}

/// One agent's part in the pull requests.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Usage {
    /// The agent's id.
    pub agent: String,
    /// The pull requests it signed, or whose commits or reviews it signed.
    pub pull_requests: u32,
    /// How many of those were merged.
    pub merged: u32,
}

impl Snapshot {
    /// Counts how far the person has come, going on from `progress`. Twice is the same as once.
    pub fn advance(&mut self) {
        self.progress = Some(self.count());
    }

    fn count(&self) -> Progress {
        let kept = self.progress.clone();
        Progress::count(kept, &self.collected, &self.days, &self.agents)
    }

    /// How far the person has come, also before it was counted.
    pub(crate) fn come(&self) -> Progress {
        self.progress.clone().unwrap_or_else(|| self.count())
    }

    /// The person's level, which grows with all the contributions.
    pub(crate) fn level(&self) -> u32 {
        self.come().level
    }

    /// How many days ago the data was read, in UTC, or `None` when `collected` is no date.
    pub fn age(&self) -> Option<i64> {
        Some(today() - day_number(&self.collected)?)
    }

    /// An invented profile, to draw without reading GitHub.
    pub fn example() -> Snapshot {
        serde_json::from_str(include_str!("../assets/example.json"))
            .expect("assets/example.json is a snapshot")
    }

    /// Gives every project shown a place: the one `fixed` for it, else the one it had if it is
    /// still in `places`, else the one fewest projects shown have, the first by name on a tie.
    pub(crate) fn assign(&mut self, places: &[&str], fixed: &BTreeMap<String, String>) {
        // The settled projects come first, so that a new one sees all the places taken.
        let mut used = Vec::new();
        let mut unsettled = Vec::new();
        for repo in &self.repos {
            let kept = self.places.get(&repo.name);
            let kept = kept.filter(|kept| places.contains(&kept.as_str()));
            match fixed.get(&repo.name).or(kept).cloned() {
                Some(place) => {
                    used.push(place.clone());
                    self.places.insert(repo.name.clone(), place);
                }
                None => unsettled.push(&repo.name),
            }
        }
        for name in unsettled {
            let uses = |place: &str| used.iter().filter(|used| *used == place).count();
            let least = places.iter().min_by_key(|&&place| (uses(place), place));
            if let Some(&place) = least {
                used.push(place.to_owned());
                self.places.insert(name.clone(), place.to_owned());
            }
        }
    }
}

/// Whole days from 1970-01-01 to now, in UTC.
pub fn today() -> i64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    elapsed.map_or(0, |elapsed| (elapsed.as_secs() / SECONDS_PER_DAY) as i64)
}

/// The days from 1970-01-01 to a `YYYY-MM-DD` date, or `None` when it is no date.
pub fn day_number(date: &str) -> Option<i64> {
    // The length keeps the numbers small enough not to overflow.
    if date.len() != 10 {
        return None;
    }
    let mut parts = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let year = year - i64::from(month <= 2);
    let yoe = year.rem_euclid(400);
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let doe = 365 * yoe + yoe / 4 - yoe / 100 + doy;
    let days = year.div_euclid(400) * DAYS_PER_ERA + doe - DAYS_FROM_YEAR_ZERO_TO_EPOCH;
    // An impossible date, such as 30 February, comes back as another one.
    (civil_date(days) == date).then_some(days)
}

/// The Gregorian date `days` after 1970-01-01, as `YYYY-MM-DD`. Years are counted from March, so
/// that a leap day comes last.
pub fn civil_date(days: i64) -> String {
    let z = days + DAYS_FROM_YEAR_ZERO_TO_EPOCH;
    let era = z.div_euclid(DAYS_PER_ERA);
    let doe = z.rem_euclid(DAYS_PER_ERA);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = era * 400 + yoe + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|&(a, b)| (a.to_owned(), b.to_owned()))
            .collect()
    }

    fn repo(name: &str) -> Repo {
        Repo {
            name: name.to_owned(),
            language: None,
            stars: 0,
            issues: 0,
            commits: 0,
        }
    }

    fn showing(names: &[&str]) -> Snapshot {
        Snapshot {
            repos: names.iter().copied().map(repo).collect(),
            places: BTreeMap::new(),
            ..Snapshot::example()
        }
    }

    const PLACES: [&str; 3] = ["arena", "hold", "tower"];

    #[test]
    fn progress_is_counted_from_the_calendar_until_there_is_some() {
        let mut snapshot = Snapshot::example();
        // 1936 contributions in the whole days of the calendar.
        assert_eq!((snapshot.progress.clone(), snapshot.level()), (None, 23));
        let counted = snapshot.come();
        snapshot.advance();
        assert_eq!(snapshot.progress.as_ref(), Some(&counted));
        snapshot.days.clear();
        snapshot.advance();
        assert_eq!(snapshot.level(), 23);
    }

    #[test]
    fn damaged_progress_does_not_cost_the_snapshot() {
        let mut snapshot = Snapshot::example();
        let bare = serde_json::to_value(&snapshot).unwrap();
        snapshot.advance();
        let whole = serde_json::to_value(&snapshot).unwrap();
        let read = |value: &Value| serde_json::from_value::<Snapshot>(value.clone()).unwrap();
        assert_eq!(read(&whole), snapshot);
        for (key, wrong) in [
            ("/progress", json!("far")),
            ("/progress/floor", json!(-1)),
            ("/progress/agents", json!([])),
            ("/progress/closed/active", json!(1e30)),
            ("/progress/until", Value::Null),
        ] {
            let mut damaged = whole.clone();
            *damaged.pointer_mut(key).unwrap() = wrong;
            assert_eq!(read(&damaged), read(&bare), "{key}");
        }
    }

    #[test]
    fn a_project_keeps_its_place_and_a_new_one_takes_the_least_used() {
        let none = BTreeMap::new();
        let mut snapshot = showing(&["a", "b", "c"]);
        snapshot.places = map(&[("a", "hold")]);
        snapshot.assign(&PLACES, &none);
        let mut expected = map(&[("a", "hold"), ("b", "arena"), ("c", "tower")]);
        assert_eq!(snapshot.places, expected);

        snapshot.repos.push(repo("d"));
        snapshot.assign(&PLACES, &none);
        expected.insert("d".to_owned(), "arena".to_owned());
        assert_eq!(snapshot.places, expected);

        snapshot.assign(&PLACES, &none);
        assert_eq!(snapshot.places, expected);

        snapshot.assign(&PLACES, &map(&[("a", "tower")]));
        expected.insert("a".to_owned(), "tower".to_owned());
        assert_eq!(snapshot.places, expected);

        snapshot.assign(&PLACES, &none);
        assert_eq!(snapshot.places, expected);
    }

    #[test]
    fn a_kept_place_counts_even_when_its_project_comes_later() {
        let mut snapshot = showing(&["new", "old"]);
        snapshot.places = map(&[("old", "arena"), ("gone", "hold")]);
        snapshot.assign(&["tower", "hold", "arena"], &BTreeMap::new());
        let expected = map(&[("new", "hold"), ("old", "arena"), ("gone", "hold")]);
        assert_eq!(snapshot.places, expected);
    }

    #[test]
    fn a_place_that_no_longer_exists_is_assigned_again() {
        let mut snapshot = showing(&["a"]);
        snapshot.places = map(&[("a", "swamp")]);
        snapshot.assign(&PLACES, &BTreeMap::new());
        assert_eq!(snapshot.places, map(&[("a", "arena")]));
        snapshot.assign(&[], &BTreeMap::new());
    }

    #[test]
    fn days_and_dates_agree() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2026-12-30"), Some(20_817));
        assert_eq!(civil_date(20_817), "2026-12-30");
        assert_eq!(civil_date(day_number("2028-02-29").unwrap()), "2028-02-29");
        for wrong in [
            "boh",
            "2026-02-30",
            "2026-13-01",
            "2026-1-5",
            "1-1-99999999",
        ] {
            assert_eq!(day_number(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_snapshot_knows_how_old_it_is() {
        let mut snapshot = Snapshot::example();
        // The day may change while this runs.
        let around = |age: i64| age..=age + 1;
        for age in [0, 7, 400] {
            snapshot.collected = civil_date(today() - age);
            assert!(around(age).contains(&snapshot.age().unwrap()), "{age}");
        }
        snapshot.collected = "yesterday".to_owned();
        assert_eq!(snapshot.age(), None);
    }

    #[test]
    fn the_example_is_complete() {
        let snapshot = Snapshot::example();
        assert_eq!(snapshot.repos.len(), 6);
        assert!(snapshot.languages.len() >= 4);
        assert!(snapshot.agents.len() >= 8);
        assert!(snapshot.days.len() >= 365);
        assert!(snapshot.days.iter().rev().take(8).any(|day| day.count == 0));
        assert_eq!(snapshot.days.last().unwrap().date, snapshot.collected);
        let first = day_number(&snapshot.days[0].date).unwrap();
        for (number, day) in (first..).zip(&snapshot.days) {
            assert_eq!(day.date, civil_date(number));
            // 1970-01-01 was a Thursday.
            assert_eq!(i64::from(day.weekday), (number + 4) % 7, "{}", day.date);
        }
    }
}
