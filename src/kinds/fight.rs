//! The last seven days as a fight with the foe of the week: each day is a blow, or a rest.

use super::Scene;
use super::common::art;
use crate::data::day_number;
use crate::grid::{Grid, letters};
use crate::paint;
use crate::palette::Ink;
use crate::screen::{Fight, Foe};
use crate::slots::Scope;
use std::cmp::Ordering;

/// How many moments a day lasts.
const DAY: usize = 10;

/// The largest number there is room for.
const MOST: u32 = 999;

/// Which of `foes` has the week of a date, given as `YYYY-MM-DD`. A week begins on Monday.
pub fn foe_of(foes: &[&str], collected: &str) -> usize {
    // 1970 began on a Thursday.
    let week = (day_number(collected).unwrap_or_default() + 3).div_euclid(7);
    week.rem_euclid(foes.len() as i64) as usize
}

/// Draws the fight, day by day.
pub fn draw(fight: &Fight, foe: &Foe, scope: &Scope) -> Scene {
    let frames = (0..7 * DAY).map(|t| moment(fight, foe, scope, t));
    Scene {
        frames: frames.collect(),
    }
}

fn moment(fight: &Fight, foe: &Foe, scope: &Scope, t: usize) -> Grid {
    // The last is today; a profile younger than a week rested before.
    let mut blows = [0; 7];
    for (blow, day) in blows
        .iter_mut()
        .rev()
        .zip(scope.snapshot.week().iter().rev())
    {
        *blow = day.count;
    }
    let (today, hour) = (t / DAY, t % DAY);
    let blow = blows[today];
    // A blow lands in the middle of its day.
    let dealt: u32 = blows[..today + usize::from(hour >= DAY / 2)].iter().sum();
    // Even after a week of rest the foe has some life.
    let life = blows.iter().sum::<u32>().max(1) - dealt;

    let mut grid = Grid::new();
    super::common(&mut grid, &fight.common, scope, t);
    days(&mut grid, &blows, today);
    paint::border(&mut grid, (6, 1), (9, 3), Ink::STONE);
    let width = letters(&foe.name).count() as i32;
    grid.say(6 + (9 - width) / 2, 2, &foe.name, foe.ink, Ink::BLACK);

    let pose = &foe.poses[t / foe.every % foe.poses.len()];
    let (columns, rows) = pose.size();
    let corner = (8 - columns as i32 / 2, 10 - rows as i32);
    art(&mut grid, pose, corner, scope, t);
    for one in &foe.art {
        art(&mut grid, one, (0, 0), scope, t);
    }
    if blow > 0 && (DAY / 2 - 1..=DAY / 2).contains(&hour) {
        grid.put(8, 7, '✕', Ink::WHITE, Ink::BLACK);
        let number = format!("-{}", blow.min(MOST));
        grid.say(10, 6, &number, Ink::GOLD, Ink::BLACK);
    }

    for (y, word, is_chosen) in [(12, "Merge", blow > 0), (13, "Rest", blow == 0)] {
        let ink = if is_chosen { Ink::GOLD } else { Ink::ASH };
        grid.say(3, y, word, ink, Ink::BLACK);
        if is_chosen {
            grid.put(2, y, '►', ink, Ink::BLACK);
        }
    }
    for (y, sign, number, ink) in [(12, '♡', life, Ink::WINE), (13, '₲', dealt, Ink::BLUE)] {
        let number = format!("{sign}{:>3}", number.min(MOST));
        grid.say(10, y, &number, ink, Ink::BLACK);
    }
    grid
}

/// Draws the days as the seven rooms of a map, with a light in the one of today and a trace in
/// those where a blow was struck.
fn days(grid: &mut Grid, blows: &[u32; 7], today: usize) {
    for (day, &blow) in blows.iter().enumerate() {
        let ground = match day.cmp(&today) {
            Ordering::Equal => Ink::TEAL,
            Ordering::Less if blow > 0 => Ink::ASH,
            _ => Ink::BLACK,
        };
        let (x, y) = (1 + day as i32 % 4, 1 + day as i32 / 4);
        grid.put(x, y, '🭽', Ink::KHAKI, ground);
    }
    // Each room has a line above and one on its left; these are the last on the right and below.
    grid.put(5, 1, '▏', Ink::KHAKI, Ink::BLACK);
    grid.put(4, 2, '🭽', Ink::KHAKI, Ink::BLACK);
    grid.say(1, 3, "▔▔▔", Ink::KHAKI, Ink::BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Day, Snapshot, civil_date};
    use crate::encode::encode;
    use crate::kinds::check;
    use crate::kinds::tests::{looks, profile, save, says};
    use crate::paint::tests::cell;
    use crate::screen::Library;
    use std::fs;

    const WEEK: [u32; 7] = [23, 0, 0, 0, 71, 40, 3];

    /// The fight with a foe after these days, the last of them today.
    fn scene(foe: &str, counts: &[u32]) -> Scene {
        let library = Library::load(None).unwrap();
        let day = |&count: &u32| Day {
            date: String::new(),
            weekday: 0,
            count,
        };
        let snapshot = Snapshot {
            days: counts.iter().map(day).collect(),
            ..Snapshot::example()
        };
        let (fight, foe) = (&library.fights["altar"], &library.foes[foe]);
        draw(fight, foe, &profile(&snapshot))
    }

    /// Whether the numbers beside the menu are these.
    fn counts(grid: &Grid, life: u32, dealt: u32) -> bool {
        says(grid, 10, 12, &format!("♡{life:>3}"), Ink::WINE)
            && says(grid, 10, 13, &format!("₲{dealt:>3}"), Ink::BLUE)
    }

    fn rests(grid: &Grid) -> bool {
        says(grid, 2, 12, " ", Ink::BLACK)
            && says(grid, 3, 12, "Merge", Ink::ASH)
            && says(grid, 2, 13, "►Rest", Ink::GOLD)
    }

    fn strikes(grid: &Grid) -> bool {
        says(grid, 2, 12, "►Merge", Ink::GOLD)
            && says(grid, 2, 13, " ", Ink::BLACK)
            && says(grid, 3, 13, "Rest", Ink::ASH)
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
    fn hits_take_the_whole_life() {
        let Scene { frames } = scene("bug", &WEEK);
        assert_eq!(frames.len(), 70);
        let mut dealt = 0;
        for (t, grid) in frames.iter().enumerate() {
            let (blow, hour) = (WEEK[t / 10], t % 10);
            if hour == 5 {
                dealt += blow;
            }
            assert!(counts(grid, 137 - dealt, dealt), "{t}");
            assert!(
                if blow == 0 {
                    rests(grid)
                } else {
                    strikes(grid)
                },
                "{t}"
            );
            // The blow is seen as it lands.
            let lands = blow > 0 && (hour == 4 || hour == 5);
            assert_eq!(says(grid, 8, 7, "✕", Ink::WHITE), lands, "{t}");
            let number = format!("-{blow}");
            assert_eq!(says(grid, 10, 6, &number, Ink::GOLD), lands, "{t}");
        }
        assert!(counts(&frames[0], 137, 0) && counts(&frames[69], 0, 137));
    }

    #[test]
    fn an_idle_week_leaves_the_foe_standing() {
        for days in [&[0; 7][..], &[]] {
            let Scene { frames } = scene("bug", days);
            for (t, grid) in frames.iter().enumerate() {
                assert!(counts(grid, 1, 0) && rests(grid), "{t}");
            }
        }
    }

    #[test]
    fn the_days_light_up_one_by_one() {
        let Scene { frames } = scene("bug", &WEEK);
        for (t, grid) in frames.iter().enumerate() {
            for (day, blow) in WEEK.into_iter().enumerate() {
                let ground = match () {
                    _ if day == t / 10 => Ink::TEAL,
                    _ if day < t / 10 && blow > 0 => Ink::ASH,
                    _ => Ink::BLACK,
                };
                let (x, y) = [(1, 1), (2, 1), (3, 1), (4, 1), (1, 2), (2, 2), (3, 2)][day];
                assert_eq!(grid.get(x, y), cell('🭽', Ink::KHAKI, ground), "{t}, {day}");
            }
        }
        // With fewer days than a week, the last is still today.
        let Scene { frames } = scene("bug", &[5]);
        assert!(rests(&frames[59]) && strikes(&frames[60]));
        assert!(counts(&frames[60], 5, 0) && counts(&frames[69], 0, 5));
    }

    #[test]
    fn every_foe_stands_in_its_room() {
        // The row of the name and those of the foe, in the middle of a day of rest.
        let expected = [
            (
                "backlog",
                [
                    "│🭽🭽🭽🭽 │Backlog││",
                    "││ │▥▥    ▥▥│ ││",
                    "││🮏│  ◢▤█▤◣ │ ││",
                    "││🮎 ▥ ▼▼▼▼▼  🝚││",
                    "││🮎 ∙• ◉ ◉ •▥ ││",
                    "│ 🮎   █▤█▤█    │",
                ],
            ),
            (
                "bug",
                [
                    "│🭽🭽🭽🭽 │  Bug  ││",
                    "││ │        │ ││",
                    "││🮏│   \\ /  │ ││",
                    "││🮎    ◢◉◣   🝚││",
                    "││🮎 ∙• ─█─ •  ││",
                    "│ 🮎    ◥▓◤     │",
                ],
            ),
            (
                "clash",
                [
                    "│🭽🭽🭽🭽 │ Clash ││",
                    "││ │∘       │ ││",
                    "││🮏│  ◢◣ ◢◣ │ ││",
                    "││🮎   ◉█ █◉  🝚││",
                    "││🮎\"∙• █ █ •\" ││",
                    "│ 🮎    ╚✕╝     │",
                ],
            ),
            (
                "depends",
                [
                    "│🭽🭽🭽🭽 │Depends││",
                    "││ │╲   │ ╱ │ ││",
                    "││🮏│    │   │ ││",
                    "││🮎   ┌◢█◣┐  🝚││",
                    "││🮎♣∙•│◉█◉│•♣ ││",
                    "│ 🮎   ∙▼ ▼∙    │",
                ],
            ),
            (
                "flaky",
                [
                    "│🭽🭽🭽🭽 │ Flaky ││",
                    "││ │        │ ││",
                    "││🮏│   ◢█◣  │ ││",
                    "││🮎    •█•   🝚││",
                    "││🮎 ∙• ▓██ •  ││",
                    "│ 🮎    ▼ ▼     │",
                ],
            ),
            (
                "leak",
                [
                    "│🭽🭽🭽🭽 │ Leak  ││",
                    "││ │╗       │ ││",
                    "││🮏│║ ∘██🬽  │ ││",
                    "││🮎 ∙ █••█   🝚││",
                    "││🮎 ∙•████ •⟎ ││",
                    "│ 🮎   ⬓█⬓█     │",
                ],
            ),
            (
                "legacy",
                [
                    "│🭽🭽🭽🭽 │Legacy ││",
                    "││ │        │ ││",
                    "││🮏│    ♖  ⟁│ ││",
                    "││🮎    🭋☠🭀   🝚││",
                    "││🮎 ∙• ╚═╝ •  ││",
                    "│ 🮎    🭅✕🭐     │",
                ],
            ),
            (
                "overdue",
                [
                    "│🭽🭽🭽🭽 │Overdue││",
                    "││ │        ││││",
                    "││🮏│   ▲ ⋱  │ ││",
                    "││🮎   🭋☠🭀│   🝚││",
                    "││🮎⌂∙•◢▓◣│ •† ││",
                    "│ 🮎   ▼ ▼│     │",
                ],
            ),
            (
                "relapse",
                [
                    "│🭽🭽🭽🭽 │Relapse││",
                    "││ │        │ ││",
                    "││🮏│  ◣▲ ▲◢ │ ││",
                    "││🮎   ▓◉█◉▓  🝚││",
                    "││🮎 ⟁• ◥▼◤ •⟁ ││",
                    "│ 🮎    ◢▤◣     │",
                ],
            ),
            (
                "tangle",
                [
                    "│🭽🭽🭽🭽 │Tangle ││",
                    "││ │⚱     ⚱⊶│ ││",
                    "││🮏│   ◉ ◉  │ ││",
                    "││🮎    ║╔╝   🝚││",
                    "││🮎 ∙• ╠╬╣ •  ││",
                    "│ 🮎    ╚╬╗     │",
                ],
            ),
        ];
        for (foe, [name, a, b, c, d, e]) in expected {
            println!("{foe}");
            let rows = [
                "┌──────────────┐",
                "│🭽🭽🭽🭽▏┌───────┐│",
                name,
                "│▔▔▔  └───────┘│",
                "│⋱╲ ──    ── ╱⋰│",
                a,
                b,
                c,
                d,
                e,
                "│  🭈🭆🮎▔▔🮎▔▔🭑🬽  │",
                "│🭈🭆██▒▒▒▒▒▒██🭑🬽│",
                "││ Merge │♡114││",
                "││►Rest  │₲ 23││",
                "││       │    ││",
                "└──────────────┘",
            ];
            looks(&scene(foe, &WEEK).frames[15], rows);
        }
    }

    #[test]
    fn foes_and_their_room_have_their_inks() {
        for (foe, t, x, y, glyph, ink, ground) in [
            ("bug", 15, 6, 1, '┌', Ink::STONE, Ink::BLACK),
            ("bug", 15, 9, 2, 'B', Ink::WINE, Ink::BLACK),
            ("bug", 15, 1, 4, '⋱', Ink::NAVY, Ink::BLACK),
            ("bug", 15, 2, 7, '🮎', Ink::NAVY, Ink::BLACK),
            ("bug", 15, 5, 8, '•', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 5, 10, '🮎', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 4, 11, '█', Ink::ASH, Ink::BLACK),
            ("bug", 15, 5, 11, '▒', Ink::DUSK, Ink::ASH),
            ("bug", 15, 9, 14, '│', Ink::ASH, Ink::BLACK),
            ("bug", 15, 8, 7, '◉', Ink::GOLD, Ink::BLACK),
            // A pebble grows every other day.
            ("bug", 5, 11, 8, '∙', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 11, 8, '•', Ink::DUSK, Ink::BLACK),
            // The light of Flaky goes out.
            ("flaky", 3, 9, 7, '•', Ink::BLACK, Ink::ICE),
            ("flaky", 15, 9, 7, '•', Ink::PINK, Ink::DUSK),
            ("flaky", 30, 9, 7, '•', Ink::BLACK, Ink::ICE),
            // The flame of Legacy jumps.
            ("legacy", 3, 11, 7, '⟁', Ink::PINK, Ink::INK),
            ("legacy", 3, 11, 6, ' ', Ink::BLACK, Ink::BLACK),
            ("legacy", 13, 11, 6, '⟁', Ink::WINE, Ink::INK),
            ("legacy", 13, 11, 7, ' ', Ink::BLACK, Ink::BLACK),
            // The bubble of Leak is above its head, then bites it.
            ("leak", 0, 7, 5, '∘', Ink::MOSS, Ink::BLACK),
            ("leak", 0, 7, 6, '█', Ink::GREEN, Ink::BLACK),
            ("leak", 3, 7, 5, ' ', Ink::BLACK, Ink::BLACK),
            ("leak", 3, 7, 6, '∘', Ink::MOSS, Ink::BLACK),
            ("leak", 0, 7, 7, '•', Ink::BLACK, Ink::GREEN),
            ("depends", 15, 8, 6, '│', Ink::ASH, Ink::BLACK),
        ] {
            let grid = &scene(foe, &WEEK).frames[t];
            assert_eq!(
                grid.get(x, y),
                cell(glyph, ink, ground),
                "{foe}, {t}: {x}, {y}"
            );
        }
    }

    #[test]
    fn every_foe_has_its_inks_and_its_name_too() {
        // One row of each foe, as the approved screens have it: its place, glyphs and inks.
        for (foe, name, ink, (x, y), glyphs, inks) in [
            ("backlog", "Backlog", Ink::GOLD, (6, 6), "◢▤█▤◣", "wwgww"),
            ("bug", "Bug", Ink::WINE, (7, 7), "◢◉◣", "rgP"),
            ("clash", "Clash", Ink::GREEN, (6, 7), "◉█ █◉", "gv Gg"),
            ("depends", "Depends", Ink::VIOLET, (6, 7), "┌◢█◣┐", "uvvIu"),
            ("flaky", "Flaky", Ink::ICE, (7, 8), "▓██", "bee"),
            ("leak", "Leak", Ink::GREEN, (6, 8), "████", "GGmm"),
            ("legacy", "Legacy", Ink::VIOLET, (7, 7), "🭋☠🭀", "Iyv"),
            (
                "overdue",
                "Overdue",
                Ink::letter('u').unwrap(),
                (6, 8),
                "◢▓◣│",
                "uduw",
            ),
            ("relapse", "Relapse", Ink::WINE, (6, 7), "▓◉█◉▓", "rgPgr"),
            ("tangle", "Tangle", Ink::CREAM, (7, 7), "║╔╝", "ygg"),
        ] {
            let grid = &scene(foe, &WEEK).frames[3];
            let start = 6 + (9 - name.len() as i32) / 2;
            assert!(says(grid, start, 2, name, ink), "{foe}");
            for ((x, glyph), ink) in (x..).zip(glyphs.chars()).zip(inks.chars()) {
                let ink = Ink::letter(ink).unwrap_or(Ink::BLACK);
                assert_eq!(grid.get(x, y), cell(glyph, ink, Ink::BLACK), "{foe}, {x}");
            }
        }
    }

    #[test]
    fn a_blow_is_drawn_over_what_the_foe_brings() {
        // On even days the flame of Legacy is where the number of the blow goes.
        let Scene { frames } = scene("legacy", &WEEK);
        let flame = cell('⟁', Ink::PINK, Ink::INK);
        assert_eq!(frames[53].get(11, 6), flame);
        assert!(says(&frames[54], 10, 6, "-40", Ink::GOLD));
        assert!(says(&frames[55], 10, 6, "-40", Ink::GOLD));
        assert_eq!(frames[57].get(11, 6), flame);
    }

    #[test]
    fn a_flame_has_the_inks_it_was_approved_in() {
        let (legacy, relapse) = (scene("legacy", &WEEK), scene("relapse", &WEEK));
        for t in 0..70 {
            let ink = [Ink::WINE, Ink::PINK][t / 3 % 2];
            let y = [7, 6][t / 10 % 2];
            // There the number of a blow goes over it.
            if ![54, 55].contains(&t) {
                let shown = legacy.frames[t].get(11, y);
                assert_eq!(shown, cell('⟁', ink, Ink::INK), "{t}");
            }
            for x in [4, 12] {
                let shown = relapse.frames[t].get(x, 8);
                assert_eq!(shown, cell('⟁', Ink::WINE, Ink::BLACK), "{t}");
            }
        }
    }

    #[test]
    fn a_fight_begins_with_the_foe_whole() {
        let library = Library::load(None).unwrap();
        for (name, foe) in &library.foes {
            let first = &scene(name, &WEEK).frames[0];
            assert_eq!(first.get(1, 1), cell('🭽', Ink::KHAKI, Ink::TEAL));
            assert!(counts(first, 137, 0) && strikes(first));
            // All of its first pose is there, with its eyes open.
            let rows = &foe.poses[0].rows;
            for (y, row) in (10 - rows.len() as i32..).zip(rows) {
                let marks = (8 - row.len() as i32 / 2..).zip(row);
                for (x, mark) in marks.filter(|(_, mark)| mark.glyph != ' ') {
                    let ink = profile(&Snapshot::example()).tint(&mark.ink);
                    let expected = cell(mark.glyph, ink, mark.ground);
                    assert_eq!(first.get(x, y), expected, "{name}: {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn every_fight_is_pure_and_fits() {
        let foes = Library::load(None).unwrap().foes;
        for foe in foes.keys() {
            for week in [WEEK, [0; 7], [100, 0, 200, 0, 300, 0, 399]] {
                let scene = scene(foe, &week);
                assert_eq!(scene.frames.len(), 70);
                check(&scene, &[]);
            }
        }
        // Over 999 there is no room for more, neither for the numbers nor for a blow.
        let scene = scene("bug", &[1_200, 0, 0, 0, 0, 0, 34]);
        check(&scene, &[]);
        let first = &scene.frames;
        assert!(counts(&first[0], 999, 0) && counts(&first[5], 34, 999));
        assert!(says(&first[4], 10, 6, "-999", Ink::GOLD));
        assert!(counts(&first[69], 0, 999));
    }

    /// The days are the invented ones of the tests; the numbers on the approved screens are others.
    #[test]
    #[ignore = "draws out/fight/*.ppm and *.gif, to be looked at"]
    fn pictures_of_every_fight() {
        fs::create_dir_all("out/fight").unwrap();
        for foe in Library::load(None).unwrap().foes.keys() {
            let Scene { frames } = scene(foe, &WEEK);
            for t in [0, 5, 13, 20, 31, 69] {
                save(&format!("out/fight/{foe}-{t}"), &frames[t]);
            }
            let gif = encode(&[frames]).unwrap();
            println!("{foe}: {} KB", gif.len() / 1024);
            fs::write(format!("out/fight/{foe}.gif"), gif).unwrap();
        }
    }
}
