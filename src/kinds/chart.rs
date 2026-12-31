//! The last eight weeks as a map on parchment, with a crosshair that goes from day to day.

use super::Scene;
use crate::data::{Day, Snapshot, day_number};
use crate::grid::{Grid, SIDE};
use crate::paint::{self, Cells};
use crate::palette::Ink;
use crate::slots::Scope;
use crate::story;
use std::{iter, slice};

/// How many moments the crosshair stays on a day.
pub const STAY: usize = 16;
/// How many days it visits besides the last and the best.
const OTHERS: usize = 4;
/// The highest number of blows that fits in a row.
const MOST_BLOWS: u32 = 9_999_999;

const WEEKDAYS: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A day and its cell on the map.
type Spot<'a> = ((i32, i32), &'a Day);

/// Draws the map, beside three numbers: the active days of the last seven whole ones, the pull requests
/// merged in them and the open `issues` of the projects shown.
pub fn draw(scope: &Scope, issues: u32) -> Scene {
    let snapshot = scope.snapshot;
    let today = today(snapshot);
    let days = match &snapshot.days[..] {
        [] => slice::from_ref(&today),
        days => days,
    };
    let map = spots(days);
    let shown = &days[days.len() - map.len()..];

    let mut still = Grid::new();
    paint::border(&mut still, (0, 0), (SIDE, SIDE), Ink::KHAKI);
    still.say(1, 0, month(&days[days.len() - 1]), Ink::CREAM, Ink::BLACK);
    tallies(&mut still, snapshot, issues);

    let frames = stops(&map).into_iter().flat_map(|stop| {
        let (cross, day) = map[stop];
        let mut grid = still.clone();
        parchment(&mut grid, cross);
        for &((x, y), day) in &map {
            let (glyph, ink) = growth(tier(shown, day.count), x, y);
            let ink = if (x, y) == cross { Ink::WHITE } else { ink };
            grid.put(x, y, glyph, ink, ground(cross, x, y));
        }
        words(&mut grid, day);
        iter::repeat_n(grid, STAY)
    });
    Scene {
        frames: frames.collect(),
    }
}

/// How much a day counts among the active ones of `days`, by their quartiles: 0 without
/// contributions, then from 1 to 4. The best day is always a 4, even when it is the only one.
pub fn tier(days: &[Day], count: u32) -> u8 {
    let active = || days.iter().map(|day| day.count).filter(|&count| count > 0);
    let Some(best) = active().max() else { return 0 };
    match count {
        0 => 0,
        _ if count >= best => 4,
        // Equal days share the lowest of their places: most days of somebody who contributes
        // little are alike, and would all be towers otherwise.
        _ => 1 + (4 * active().filter(|&other| other < count).count() / active().count()) as u8,
    }
}

/// The day the data was read, for a snapshot without a calendar.
fn today(snapshot: &Snapshot) -> Day {
    // 1970-01-01 was a Thursday.
    let weekday = (day_number(&snapshot.collected).unwrap_or(0) + 4).rem_euclid(7);
    Day {
        date: snapshot.collected.clone(),
        weekday: weekday as u8,
        count: 0,
    }
}

/// The days of the last eight weeks, oldest first. A column is a week from Sunday to Saturday, and
/// in the last one the cells after the last day stay blank.
fn spots(days: &[Day]) -> Vec<Spot<'_>> {
    let last = days.last().map_or(0, |day| 7 * 7 + i32::from(day.weekday));
    let cells = (0..=last).rev().map(|at| (6 + at / 7, 2 + at % 7));
    let mut spots: Vec<Spot> = cells.zip(days.iter().rev()).collect();
    spots.reverse();
    spots
}

/// The days the crosshair visits, as places in `map`: the last active one, the best (of equal ones
/// the latest), then back in time through others, chosen as far from each other as can be. Without
/// active days it stays on the last day.
fn stops(map: &[Spot]) -> Vec<usize> {
    let count = |&at: &usize| map[at].1.count;
    let active: Vec<usize> = (0..map.len()).filter(|at| count(at) > 0).collect();
    let last = active.last().copied().unwrap_or(map.len() - 1);
    let best = active.iter().copied().max_by_key(count);
    let mut stops = vec![last];
    stops.extend(best.filter(|&best| best != last));
    let others = stops.len();
    for _ in 0..OTHERS {
        let nearest = |at: &&usize| stops.iter().map(|stop| stop.abs_diff(**at)).min();
        let left = active.iter().filter(|at| !stops.contains(at));
        let Some(&next) = left.max_by_key(nearest) else {
            break;
        };
        stops.push(next);
    }
    stops[others..].sort_unstable_by(|a, b| b.cmp(a));
    stops
}

/// Draws a box for each number, which stands over its corner and has two digits at most.
fn tallies(grid: &mut Grid, snapshot: &Snapshot, issues: u32) {
    let week = story::fight::week(&snapshot.days, &snapshot.collected);
    let active = week.into_iter().filter(|&count| count > 0).count();
    for (y, sign, ink, number, number_ink) in [
        (1, '†', Ink::GOLD, active as u32, Ink::WHITE),
        (4, '⛨', Ink::BLUE, snapshot.merged_week, Ink::WHITE),
        (7, '🕱', Ink::PINK, issues, Ink::PINK),
    ] {
        paint::border(grid, (1, y), (3, 3), Ink::STONE);
        grid.put(2, y + 1, sign, ink, Ink::BLACK);
        let number = number.min(99).to_string();
        let x = 4 - number.len() as i32;
        grid.say(x, y + 2, &number, number_ink, Ink::BLACK);
    }
}

/// Draws the empty sheet with its lines, its folded corner and the names of the weekdays.
fn parchment(grid: &mut Grid, cross: (i32, i32)) {
    for (x, y) in (5..=14).flat_map(|x| (1..=9).map(move |y| (x, y))) {
        let line = match (x, y) {
            (6.., 1) | (6..=13, 9) => '─',
            (5, 2..=8) => '│',
            (5, 9) => '└',
            _ => ' ',
        };
        grid.put(x, y, line, Ink::NAVY, ground(cross, x, y));
    }
    grid.put(5, 1, '◢', Ink::CREAM, Ink::BLACK);
    for (y, name) in (2..).zip(WEEKDAYS) {
        grid.say(14, y, &name[..1], Ink::NAVY, ground(cross, 14, y));
    }
}

/// The colour of the sheet, lighter in the row and in the column of the crosshair.
fn ground(cross: (i32, i32), x: i32, y: i32) -> Ink {
    if (x == cross.0 && y >= 2) || (y == cross.1 && x >= 6) {
        Ink::KHAKI
    } else {
        Ink::CLAY
    }
}

/// What grows on a day of a tier: from bare ground through grass and trees to a tower.
fn growth(tier: u8, x: i32, y: i32) -> (char, Ink) {
    match tier {
        0 => ('∙', Ink::INDIGO),
        1 if paint::chance(0, 0, x, y) < 0.5 => ('"', Ink::INDIGO),
        1 => ('~', Ink::INDIGO),
        2 => ('♣', Ink::INK),
        3 => ('♠', Ink::NAVY),
        _ => ('♖', Ink::NAVY),
    }
}

/// Says below the map what happened on a day, over a patch of floor.
fn words(grid: &mut Grid, day: &Day) {
    grid.say(1, 10, &"─".repeat(14), Ink::NAVY, Ink::BLACK);
    let mut floor: Cells = (9..=14)
        .flat_map(|x| (11..=13).map(move |y| (x, y)))
        .collect();
    floor.remove(&(9, 11));
    floor.remove(&(9, 13));
    paint::floor(grid, &floor, Ink::NAVY);

    let month = month(day).to_lowercase();
    let month: String = month.chars().take(3).collect();
    let number = day.date.get(8..10).unwrap_or_default();
    let weekday = WEEKDAYS[usize::from(day.weekday % 7)];
    let date = format!("{weekday} {number} {month},");
    grid.say(1, 11, &date, Ink::KHAKI, Ink::BLACK);
    grid.say(1, 12, "you struck", Ink::KHAKI, Ink::BLACK);
    let (blows, ink) = match day.count.min(MOST_BLOWS) {
        0 => ("no blow".to_owned(), Ink::BLUE),
        1 => ("1 blow".to_owned(), Ink::PINK),
        count => (format!("{count} blows"), Ink::PINK),
    };
    grid.say(1, 13, &format!("{blows}."), Ink::KHAKI, Ink::BLACK);
    grid.say(1, 13, &blows, ink, Ink::BLACK);
}

/// The month of a day, or nothing when its date is no date.
fn month(day: &Day) -> &'static str {
    let number = day.date.get(5..7).and_then(|month| month.parse().ok());
    let name = number.and_then(|number: usize| MONTHS.get(number.checked_sub(1)?));
    name.copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::civil_date;
    use crate::kinds::check;
    use crate::kinds::tests::{looks, profile, save, says};
    use crate::paint::tests::cell;
    use std::fs;

    /// The days up to `last` with these contributions, oldest first.
    fn days(last: &str, counts: &[u32]) -> Vec<Day> {
        let first = day_number(last).unwrap() + 1 - counts.len() as i64;
        let day = |(number, &count)| Day {
            date: civil_date(number),
            weekday: (number + 4).rem_euclid(7) as u8,
            count,
        };
        (first..).zip(counts).map(day).collect()
    }

    fn chart(days: Vec<Day>) -> Scene {
        let snapshot = Snapshot {
            days,
            ..Snapshot::example()
        };
        draw(&profile(&snapshot), 31)
    }

    /// Where the crosshair is at each of its stops: the only white cell of the parchment.
    fn crossed(scene: &Scene) -> Vec<(i32, i32)> {
        let stops = scene.frames.chunks(STAY).map(|stop| {
            assert!(stop.len() == STAY && stop.iter().all(|grid| *grid == stop[0]));
            let cells = (6..=13).flat_map(|x| (2..=8).map(move |y| (x, y)));
            let is_white = |&(x, y): &(i32, i32)| stop[0].get(x, y).unwrap().ink == Ink::WHITE;
            let white: Vec<_> = cells.filter(is_white).collect();
            assert_eq!(white.len(), 1);
            white[0]
        });
        stops.collect()
    }

    #[test]
    fn tiers_follow_the_persons_own_days() {
        let tiers = |counts: &[u32], asked: &[u32]| -> Vec<u8> {
            let days = days("2026-12-30", counts);
            asked.iter().map(|&count| tier(&days, count)).collect()
        };
        let eight = [0, 1, 2, 3, 4, 0, 5, 6, 7, 8];
        assert_eq!(tiers(&eight, &[0, 1, 3, 5, 8]), [0, 1, 2, 3, 4]);
        assert_eq!(tiers(&[0, 3, 0], &[0, 3]), [0, 4]);
        assert_eq!(tiers(&[0, 0], &[0]), [0]);
        assert_eq!(tiers(&[], &[0]), [0]);
        // Most days of somebody who contributes little are alike, and only the others stand out.
        let little = [1, 1, 0, 1, 1, 1, 1, 0, 2, 5];
        assert_eq!(tiers(&little, &[1, 2, 5]), [1, 4, 4]);
    }

    #[test]
    fn the_chart_starts_on_sunday_and_ends_today() {
        // Three hundred active days up to a Wednesday.
        let Scene { frames } = chart(days("2026-12-30", &[1; 300]));
        let blank = |x, y| frames[0].get(x, y).unwrap().glyph == 0;
        for x in 6..=13 {
            for y in 2..=8 {
                assert_eq!(blank(x, y), x == 13 && y > 5, "{x}, {y}");
            }
        }
        // On a Sunday a new column begins, on a Saturday it is full.
        for (last, end) in [("2026-12-27", 2), ("2026-12-26", 8)] {
            assert_eq!(crossed(&chart(days(last, &[1; 300])))[0], (13, end));
        }
        // Somebody new has a blank past.
        let Scene { frames } = chart(days("2026-12-30", &[1; 5]));
        let there = |&(x, y): &(i32, i32)| frames[0].get(x, y).unwrap().glyph != 0;
        let cells = (6..=13).flat_map(|x| (2..=8).map(move |y| (x, y)));
        let there: Vec<_> = cells.filter(there).collect();
        assert_eq!(there, [(12, 8), (13, 2), (13, 3), (13, 4), (13, 5)]);
    }

    #[test]
    fn the_crosshair_visits_today_and_the_best_day() {
        let visits = |active: &[(usize, u32)]| {
            let mut counts = [0; 53];
            for &(at, count) in active {
                counts[at] = count;
            }
            crossed(&chart(days("2026-12-30", &counts)))
        };
        // Today first, alone when no day has contributions.
        assert_eq!(visits(&[]), [(13, 5)]);
        assert_eq!(visits(&[(52, 3)]), [(13, 5)]);
        // An empty today leaves its turn to the last active day, and is a dot like the others.
        assert_eq!(visits(&[(9, 3)]), [(7, 4)]);
        let Scene { frames } = chart(days("2026-12-30", &[1, 0]));
        assert!(says(&frames[0], 1, 11, "tue 29 dec,", Ink::KHAKI));
        assert_eq!(frames[0].get(13, 5), cell('∙', Ink::INDIGO, Ink::KHAKI));
        // Then the best day, the latest of two, and the others back in time.
        let four = [(1, 2), (9, 7), (30, 7), (45, 1)];
        assert_eq!(visits(&four), [(12, 5), (10, 4), (7, 4), (6, 3)]);
        assert_eq!(visits(&[(51, 1), (52, 3)]), [(13, 5), (13, 4)]);
        // Of many days, four more, far from each other.
        let mut all = [1; 53];
        all[26] = 2;
        let six = crossed(&chart(days("2026-12-30", &all)));
        assert_eq!(six, [(13, 5), (9, 7), (12, 6), (11, 6), (7, 8), (6, 2)]);
    }

    #[test]
    fn only_the_eight_weeks_shown_count() {
        let shown: Vec<u32> = (0..53).collect();
        let year = [&[1000; 300][..], &shown].concat();
        let [year, shown] = [year, shown].map(|counts| chart(days("2026-12-30", &counts)));
        assert!(year.frames == shown.frames);
    }

    #[test]
    fn a_new_year_keeps_the_days_of_the_old_one() {
        let Scene { frames } = chart(days("2027-01-02", &[5, 0, 1]));
        assert_eq!(frames.len(), 2 * STAY);
        for (t, date) in [(0, "sat 02 jan,"), (STAY, "thu 31 dec,")] {
            assert!(says(&frames[t], 1, 0, "January", Ink::CREAM), "{date}");
            assert!(says(&frames[t], 1, 11, date, Ink::KHAKI), "{date}");
        }
    }

    #[test]
    fn a_hundred_becomes_ninety_nine() {
        let mut snapshot = Snapshot::example();
        for (count, shown, x) in [(0, "0", 3), (9, "9", 3), (99, "99", 2), (100, "99", 2)] {
            snapshot.merged_week = count;
            let grid = &draw(&profile(&snapshot), count).frames[0];
            assert!(says(grid, x, 6, shown, Ink::WHITE), "{count}");
            assert!(says(grid, x, 9, shown, Ink::PINK), "{count}");
        }
    }

    #[test]
    fn today_is_on_the_map_but_not_yet_in_the_week() {
        // The example was read on this day.
        let mut days = days("2026-12-30", &[1, 0, 1, 1, 0, 0, 0, 0, 9]);
        let active = |days: &[Day]| chart(days.to_vec()).frames[0].get(3, 3);
        assert_eq!(active(&days), cell('2', Ink::WHITE, Ink::BLACK));
        days.pop();
        assert_eq!(active(&days), cell('2', Ink::WHITE, Ink::BLACK));
    }

    #[test]
    fn a_day_says_its_blows() {
        for (count, says_so, ink) in [
            (0, "no blow", Ink::BLUE),
            (1, "1 blow", Ink::PINK),
            (59, "59 blows", Ink::PINK),
            (u32::MAX, "9999999 blows", Ink::PINK),
        ] {
            let grid = &chart(days("2026-09-01", &[0, count])).frames[0];
            assert!(says(grid, 1, 0, "September", Ink::CREAM));
            assert!(says(grid, 1, 11, "tue 01 sep,", Ink::KHAKI));
            assert!(says(grid, 1, 12, "you struck", Ink::KHAKI));
            assert!(says(grid, 1, 13, says_so, ink), "{count}");
            let end = 1 + says_so.len() as i32;
            assert!(says(grid, end, 13, ".", Ink::KHAKI), "{count}");
        }
    }

    #[test]
    fn the_chart_has_its_boxes_its_parchment_and_its_words() {
        let Scene { frames } = draw(&profile(&Snapshot::example()), 31);
        assert_eq!(frames.len(), 6 * STAY);
        let grid = &frames[0];
        looks(
            grid,
            [
                "┌December──────┐",
                "│┌─┐ ◢─────────│",
                "││†│ │∙\"♣∙∙∙♣♣s│",
                "│└─6 │∙♣♠∙\"♣♖♖m│",
                "│┌─┐ │♠♖∙\"\"~♖♠t│",
                "││⛨│ │♖♖∙∙∙♣♠♠w│",
                "│└─9 │♠♖♣♣\"\"♠ t│",
                "│┌─┐ │∙♠∙∙∙~∙ f│",
                "││🕱│ │\"∙∙∙∙∙♣ s│",
                "│└31 └──────── │",
                "│──────────────│",
                "│wed 30 dec,🮏🮏▙│",
                "│you struck▒▒▒🮌│",
                "│5 blows. ▜🮎🮎🮎▛│",
                "│              │",
                "└──────────────┘",
            ],
        );
        for (x, y, c, ink, ground) in [
            (1, 0, 'D', Ink::CREAM, Ink::BLACK),
            (1, 1, '┌', Ink::STONE, Ink::BLACK),
            (2, 2, '†', Ink::GOLD, Ink::BLACK),
            (3, 3, '6', Ink::WHITE, Ink::BLACK),
            (2, 5, '⛨', Ink::BLUE, Ink::BLACK),
            (3, 6, '9', Ink::WHITE, Ink::BLACK),
            (2, 8, '🕱', Ink::PINK, Ink::BLACK),
            (2, 9, '3', Ink::PINK, Ink::BLACK),
            (5, 1, '◢', Ink::CREAM, Ink::BLACK),
            (6, 1, '─', Ink::NAVY, Ink::CLAY),
            (6, 2, '∙', Ink::INDIGO, Ink::CLAY),
            (7, 2, '"', Ink::INDIGO, Ink::CLAY),
            (7, 3, '♣', Ink::INK, Ink::CLAY),
            (6, 4, '♠', Ink::NAVY, Ink::CLAY),
            (11, 4, '~', Ink::INDIGO, Ink::CLAY),
            (12, 4, '♖', Ink::NAVY, Ink::CLAY),
            (14, 4, 't', Ink::NAVY, Ink::CLAY),
            // The crosshair lights its row, up to the name, and its column, down to the line.
            (13, 5, '♠', Ink::WHITE, Ink::KHAKI),
            (5, 5, '│', Ink::NAVY, Ink::CLAY),
            (6, 5, '♖', Ink::NAVY, Ink::KHAKI),
            (14, 5, 'w', Ink::NAVY, Ink::KHAKI),
            (13, 1, '─', Ink::NAVY, Ink::CLAY),
            (13, 2, '♣', Ink::INK, Ink::KHAKI),
            (13, 7, ' ', Ink::NAVY, Ink::KHAKI),
            (13, 9, '─', Ink::NAVY, Ink::KHAKI),
            (14, 9, ' ', Ink::NAVY, Ink::CLAY),
            (1, 10, '─', Ink::NAVY, Ink::BLACK),
            (12, 12, '▒', Ink::NAVY, Ink::BLACK),
        ] {
            assert_eq!(grid.get(x, y), cell(c, ink, ground), "{x}, {y}");
        }
    }

    #[test]
    fn the_chart_is_pure_and_fits() {
        for last in ["2026-12-26", "2026-12-27", "2026-12-30", "2028-02-29"] {
            for count in [0, 1, 5, 53, 368] {
                for contributions in [0, 1, u32::MAX] {
                    let scene = chart(days(last, &vec![contributions; count]));
                    check(&scene, &[]);
                }
            }
        }
        // Without a calendar the map is bare, but it still knows what day it is.
        let Scene { frames } = chart(Vec::new());
        assert_eq!(frames.len(), STAY);
        assert!(says(&frames[0], 1, 11, "wed 30 dec,", Ink::KHAKI));
    }

    #[test]
    #[ignore = "draws out/chart/*.ppm and *.gif, to be looked at"]
    fn pictures_of_the_chart() {
        fs::create_dir_all("out/chart").unwrap();
        let Scene { frames } = draw(&profile(&Snapshot::example()), 31);
        for (stop, grid) in frames.iter().step_by(STAY).enumerate() {
            save(&format!("out/chart/chart-{stop}"), grid);
        }
        let gif = crate::encode::encode(&[frames]).unwrap();
        println!("chart: {} KB", gif.len() / 1024);
        fs::write("out/chart/chart.gif", gif).unwrap();
    }
}
