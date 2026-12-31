//! A year of games, a day at a time, on invented calendars. git-dungeon runs once a day in the
//! profiles of people who do not look after it, and must go on whatever they do.

use crate::config::Config;
use crate::data::{Day, Repo, Snapshot, civil_date, day_number};
use crate::encode::MOMENT;
use crate::grid::Grid;
use crate::kinds::{Scene, check};
use crate::news::{News, stars_before, told};
use crate::noise::noise;
use crate::progress::Progress;
use crate::screen::Library;
use crate::show::{play, slides};
use crate::story::fight::chapter;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::time::Instant;

/// The first day of the year, which has a New Year and a leap day.
const FIRST: &str = "2027-07-01";
const DAYS: i64 = 366;
/// The days that `cargo test` plays: the first ones, a month later, when a new account has a project,
/// the New Year, the leap day, and the last ones, in a long pause.
const SOME: [Range<i64>; 5] = [0..3, 29..32, 183..186, 242..245, 363..366];
/// Where the cursor of the party stands on the frame.
const CURSOR: [(i32, i32); 3] = [(0, 4), (0, 8), (0, 12)];

/// Somebody with an account. Only the calendar changes from one day to the next, so whatever else
/// makes two games different is the program's doing.
struct Person {
    name: &'static str,
    projects: usize,
    agents: usize,
    /// The contributions of a day, counted from the first of the year.
    count: fn(i64) -> u32,
}

fn active() -> Person {
    Person {
        name: "active",
        projects: 6,
        agents: 9,
        count: |day| some(day, 0, 40),
    }
}

fn steady() -> Person {
    Person {
        name: "steady",
        projects: 4,
        agents: 3,
        count: |day| match weekday(day) {
            0 | 6 => 0,
            _ => some(day, 1, 12),
        },
    }
}

fn weekends() -> Person {
    Person {
        name: "weekends",
        projects: 3,
        agents: 1,
        count: |day| match weekday(day) {
            0 | 6 => some(day, 1, 8),
            _ => 0,
        },
    }
}

/// One day in eight.
fn rare() -> Person {
    Person {
        name: "rare",
        projects: 2,
        agents: 1,
        count: |day| match noise(day, 2) {
            ..0.125 => some(day, 1, 5),
            _ => 0,
        },
    }
}

/// Three weeks on and three off.
fn pauses() -> Person {
    Person {
        name: "pauses",
        projects: 3,
        agents: 2,
        count: |day| match day.rem_euclid(42) {
            ..21 => some(day, 0, 15),
            _ => 0,
        },
    }
}

/// The account is made on the first day of the year.
fn new() -> Person {
    Person {
        name: "new",
        projects: 3,
        agents: 1,
        count: |day| match day {
            0.. => some(day, 0, 6),
            _ => 0,
        },
    }
}

fn huge() -> Person {
    Person {
        name: "huge",
        projects: 6,
        agents: 9,
        count: |day| some(day, 2_000, 9_000),
    }
}

/// Nothing at all: only the rest of the day changes, and the foe of the week.
fn empty() -> Person {
    Person {
        name: "empty",
        projects: 0,
        agents: 0,
        count: |_| 0,
    }
}

/// A number from `from` up to `to`, which a day always has.
fn some(day: i64, from: u32, to: u32) -> u32 {
    from + (noise(day, 1) * f64::from(to - from)) as u32
}

/// 0 is Sunday. 1970 began on a Thursday.
fn weekday(day: i64) -> i64 {
    (first() + day + 4).rem_euclid(7)
}

/// The first day of the year, counted from 1970-01-01.
fn first() -> i64 {
    day_number(FIRST).unwrap()
}

/// A game without its chart, which is another one every day.
struct Game {
    date: String,
    names: Vec<String>,
    screens: Vec<Vec<Grid>>,
}

impl Person {
    /// What GitHub shows on a day just after midnight, when the workflow runs: nothing of today yet.
    fn snapshot(&self, day: i64) -> Snapshot {
        let example = Snapshot::example();
        let (is_huge, is_new) = (self.name == "huge", self.name == "new");
        // The calendar begins on the Sunday before the same day of last year.
        let from = day - 365 - weekday(day - 365);
        let days = (from..=day).map(|at| Day {
            date: civil_date(first() + at),
            weekday: weekday(at) as u8,
            count: if at < day { (self.count)(at) } else { 0 },
        });
        // A new account has another project each month.
        let projects = if is_new { day as usize / 30 } else { 6 };
        let mut repos = example.repos;
        repos.truncate(projects.min(self.projects));
        if is_huge {
            for Repo {
                name,
                stars,
                issues,
                ..
            } in &mut repos
            {
                // The longest name there may be.
                *name = format!("{name:-<100}");
                (*stars, *issues) = (11_000, 999);
            }
        }
        let (mut languages, mut agents) = (example.languages, example.agents);
        agents.truncate(self.agents);
        if repos.is_empty() {
            languages.clear();
            agents.clear();
        }
        Snapshot {
            login: format!("octo-{}", self.name),
            collected: civil_date(first() + day),
            created: if is_new { 2027 } else { 2019 },
            stars: repos.iter().map(|repo| repo.stars).sum(),
            days: days.collect(),
            repos,
            languages,
            agents,
            merged_week: (day - 7..day).map(self.count).sum::<u32>() / 5,
            places: BTreeMap::new(),
            progress: None,
            seen: None,
            unsure: None,
        }
    }

    /// Plays the default game on these days, each the next turn, and sees that every one is sound.
    fn play(&self, days: Range<i64>) -> Vec<Game> {
        let (config, library) = (Config::default(), Library::load(None).unwrap());
        let show = &config.pictures[0].show;
        let games = days.map(|day| {
            let mut snapshot = self.snapshot(day);
            config.settle(&library, &mut snapshot);
            let what = format!("{}, {}", self.name, snapshot.collected);
            let game = play(show, day as u64, &config, &library, &snapshot);
            let (mut names, screens, _) = game.unwrap_or_else(|| panic!("{what}: no game"));
            let time = screens.iter().flatten().count() * usize::from(MOMENT);
            assert!(time < 6_000, "{what}: it lasts {time} hundredths");
            let screens = names.iter().zip(screens).map(|(name, frames)| {
                let scene = Scene { frames };
                check(&scene, if name == "party" { &CURSOR } else { &[] });
                scene.frames
            });
            let mut screens: Vec<_> = screens.collect();
            screens.pop();
            assert_eq!(names.pop().as_deref(), Some("chart"), "{what}");
            Game {
                date: snapshot.collected,
                names,
                screens,
            }
        });
        games.collect()
    }

    /// Fails if one of these games is that of the day before, but for the chart.
    fn repeats(&self, games: &[Game]) {
        let pairs = games.windows(2);
        let same = pairs.filter(|pair| pair[0].screens == pair[1].screens);
        let same: Vec<&str> = same.map(|pair| pair[1].date.as_str()).collect();
        assert!(
            same.is_empty(),
            "{} sees the game of the day before on {same:?}",
            self.name
        );
    }

    fn some_days(&self) {
        self.climb();
        for days in SOME {
            self.repeats(&self.play(days));
        }
    }

    /// Prints how many different games each month has, of how many, and how many different lists of
    /// screens.
    fn whole_year(&self) {
        self.climb();
        let start = Instant::now();
        let month = |day: &i64| civil_date(first() + day)[..7].to_owned();
        let days: Vec<i64> = (0..DAYS).collect();
        let mut told = Vec::new();
        for days in days.chunk_by(|a, b| month(a) == month(b)) {
            // From the day before, to compare the first one too.
            let games = self.play((days[0] - 1).max(0)..days[0] + days.len() as i64);
            self.repeats(&games);
            let games = &games[games.len() - days.len()..];
            let mut different: Vec<&Game> = Vec::new();
            for game in games {
                if !different.iter().any(|other| other.screens == game.screens) {
                    different.push(game);
                }
            }
            let lists: BTreeSet<_> = games.iter().map(|game| &game.names).collect();
            let (games, of, lists) = (different.len(), days.len(), lists.len());
            told.push(format!("{games}/{of} ({lists})"));
        }
        let (name, told, time) = (self.name, told.join(" | "), start.elapsed().as_secs());
        println!("| {name} | {told} | {time} s |");
    }
}

impl Person {
    /// A run on each day of the year, without drawing: each goes on from what the one before left, by way
    /// of a file. Sees that nobody loses what they earned, and prints where the person ends.
    fn climb(&self) {
        let mut left: Option<Progress> = None;
        for day in 0..DAYS {
            let mut snapshot = self.snapshot(day);
            let what = format!("{}, {}", self.name, snapshot.collected);
            let text = serde_json::to_string(&left).unwrap();
            snapshot.progress = serde_json::from_str(&text).unwrap();
            snapshot.advance();
            let now = snapshot.come();
            snapshot.advance();
            assert_eq!(snapshot.come(), now, "{what}: a second run");

            let rested = (day - 7..day).all(|at| (self.count)(at) == 0);
            assert!(!rested || now.streak == 0, "{what}: a rest");
            if let Some(before) = left {
                assert!(now.floor >= before.floor, "{what}: the floor");
                assert!(now.level >= before.level, "{what}: the level");
                assert!(now.streak >= before.streak || rested, "{what}: the streak");
            }
            left = Some(now);
        }
        let end = left.unwrap();
        let (floor, streak, level) = (end.floor, end.streak, end.level);
        println!(
            "{} ends at floor {floor}, streak {streak}, level {level}",
            self.name
        );
    }
}

impl Person {
    /// A run on each day of the year, without drawing: each goes on from the file of the one before, and
    /// every tenth is made twice. Each project gets a star and has an issue closed now and then, and the
    /// agents sign more: sees that no star is lost, and prints how many news of each kind there are.
    fn hear(&self) {
        let (config, library) = (Config::default(), Library::load(None).unwrap());
        let show = &config.pictures[0].show;
        let (mut file, mut met) = (None::<String>, BTreeMap::new());
        // The stars that each project had when a game last told of them.
        let mut heard: BTreeMap<usize, u32> = BTreeMap::new();
        for day in 0..DAYS {
            for is_again in [false, true]
                .into_iter()
                .take(1 + usize::from(day % 10 == 0))
            {
                let mut snapshot = self.snapshot(day);
                for (at, repo) in (0..).zip(&mut snapshot.repos) {
                    repo.stars += ((day + at) / 20) as u32;
                    repo.issues = 100 - ((day + at) / 30) as u32;
                }
                for used in &mut snapshot.agents {
                    used.pull_requests += day as u32 / 4;
                    used.merged += day as u32 / 5;
                }
                if let Some(text) = &file {
                    let last: Snapshot = serde_json::from_str(text).unwrap();
                    (snapshot.places, snapshot.progress) = (last.places, last.progress);
                    snapshot.seen = last.seen;
                }
                let names = snapshot.repos.iter().map(|repo| repo.name.clone());
                let new = names.filter(|name| !snapshot.places.contains_key(name));
                let new = new.collect();
                config.settle(&library, &mut snapshot);
                snapshot.advance();
                snapshot.compare(new);
                // To draw all of them takes long.
                let turn = day as u64;
                let told = if day % 10 == 0 {
                    let (names, screens, told) =
                        play(show, turn, &config, &library, &snapshot).unwrap();
                    let time = screens.iter().flatten().count() * usize::from(MOMENT);
                    assert!(time < 6_000, "{}, {day}: {time} hundredths", self.name);
                    assert!(names.len() <= show.len() + 3);
                    told
                } else {
                    told(
                        &slides(show, turn, &library, &snapshot),
                        turn,
                        &config,
                        &library,
                        &snapshot,
                    )
                };
                let what = format!("{}, {}", self.name, snapshot.collected);
                let most = if day == 0 { 0 } else { 2 };
                assert!(told.news.len() <= most, "{what}");
                for one in told.news.iter().filter(|_| !is_again) {
                    let kind = format!("{one:?}");
                    let kind = kind.split(['(', ' ']).next().unwrap();
                    *met.entry(kind.to_owned()).or_insert(0) += 1;
                    if let News::Star(at) = one {
                        // It goes on from there: whatever has come meanwhile is told, together if need be.
                        let from = stars_before(&snapshot, *at).unwrap();
                        let last = heard.insert(*at, snapshot.repos[*at].stars);
                        assert_eq!(last.unwrap_or(from), from, "{what}: a star is lost");
                    }
                }
                for (&at, &stars) in &heard {
                    // One comes every twenty days.
                    let waiting = snapshot.repos[at].stars - stars;
                    assert!(waiting <= 2, "{what}: {waiting} stars wait");
                }
                snapshot.remember(&[told]);
                let text = Some(serde_json::to_string(&snapshot).unwrap());
                assert!(!is_again || file == text, "{what}: a second run");
                file = text;
            }
        }
        println!("{}: {met:?}", self.name);
        assert_eq!(heard.len(), self.projects);
        // Those of the new account came later, and each of them was new once.
        let new = if self.name == "new" { self.projects } else { 0 };
        assert_eq!(met.get("Project").copied().unwrap_or(0), new);
    }
}

/// Nothing is drawn, so all of them take a moment.
#[test]
fn every_chapter_is_met_in_the_year() {
    let people = [
        active(),
        steady(),
        weekends(),
        rare(),
        pauses(),
        new(),
        huge(),
        empty(),
    ];
    let mut met = BTreeMap::new();
    for person in people {
        for day in (0..DAYS).step_by(3) {
            let Snapshot {
                days, collected, ..
            } = person.snapshot(day);
            *met.entry(chapter(&days, &collected)).or_insert(0) += 1;
        }
    }
    println!("{met:?}");
    assert_eq!(met.len(), 4);
}

/// Each person has tests of their own, so that cargo plays them side by side.
macro_rules! tests {
    ($($name:ident)*) => {
        mod some_days {
            $(#[test]
            fn $name() {
                super::$name().some_days();
            })*
        }

        mod news {
            $(#[test]
            fn $name() {
                super::$name().hear();
            })*
        }

        /// With `--nocapture` they print how much the games of a month vary.
        mod whole {
            $(#[test]
            #[ignore = "plays a year of games, best in release"]
            fn $name() {
                super::$name().whole_year();
            })*
        }
    };
}

tests!(active steady weekends rare pauses new huge empty);
