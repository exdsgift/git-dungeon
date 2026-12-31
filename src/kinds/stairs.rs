//! A new floor: the party comes down the stairs to it, and in a new zone the rock takes its colours.

use super::room::hero_ink;
use super::{Hero, Scene};
use crate::grid::{Grid, SIDE, letters};
use crate::paint;
use crate::palette::Ink;
use crate::screen::Map;
use crate::slots::{Pal, Scope};

/// How many moments a step takes, and how many the party stays at the foot of the stairs.
const STEP: usize = 4;
const REST: usize = 12;

/// The moment when all that is new is there, for whoever turns animations off.
pub const STILL: usize = STEP * STEPS as usize + 4;

/// How many moments the number gleams once it has changed.
const GLEAM: usize = 10;

/// The rock around the stairs. The party comes down from the top left, one cell across for each one down.
const CAVE: [&str; 14] = [
    ">>>>>>>>>>>>>>",
    ">>>>>>>>>>>>>>",
    ">.........>>>>",
    ">..........>>>",
    ">>..........>>",
    ">>>.........>>",
    ">>>>........>>",
    ">>>>>.......>>",
    ">>>>>>.......>",
    ">>>>>>>......>",
    ">>>>>>>>>>>>>>",
    ">>>>>>>>>>>>>>",
    ">>>>>>>>>>>>>>",
    ">>>>>>>>>>>>>>",
];
const FIRST: (i32, i32) = (2, 3);
const STEPS: i32 = 7;
const WORDS_ROW: i32 = 13;

/// Draws the way down to the floor of the snapshot from the one before the news.
pub fn draw(from: u32, scope: &Scope, pals: &[Pal], hero: &Hero) -> Scene {
    let to = scope.snapshot.come().floor;
    let down = STEP * STEPS as usize;
    let frames = (0..down + REST).map(|t| {
        let mut grid = Grid::new();
        // The new colours come up from below as soon as the number changes, some rows at a time: all that
        // changes on the screen weighs.
        let changed = t.checked_sub(down - STEP);
        let is_new = |y: i32| changed.is_some_and(|after| after as i32 / 3 >= (SIDE - 2 - y) / 5);
        for (floor, wanted) in [(from, false), (to, true)] {
            let rows = (1..).zip(CAVE).map(|(y, row)| {
                let row = row.chars();
                let other = |c| if is_new(y) == wanted { c } else { '.' };
                row.map(other).collect()
            });
            let map = Map::new(&rows.collect::<Vec<Vec<char>>>());
            let zone = paint::zone(floor);
            paint::tunnel(&mut grid, &map, zone, 0);
            let (y, soil) = (FIRST.1 + STEPS + 1, zone.soil.unwrap_or(Ink::NAVY));
            for x in (FIRST.0 + STEPS..SIDE - 2).filter(|_| is_new(y) == wanted) {
                grid.put(x, y, '▒', soil, Ink::BLACK);
            }
        }
        for step in 0..STEPS {
            grid.put(
                FIRST.0 + step,
                FIRST.1 + step + 2,
                '▤',
                Ink::WOOD,
                Ink::BLACK,
            );
        }
        let ink = hero_ink(hero, [paint::zone(from), paint::zone(to)]);
        let mut party = vec![(hero.glyph, ink)];
        party.extend(pals.iter().take(2).map(|pal| (pal.glyph, pal.ink)));
        for (behind, (glyph, ink)) in party.into_iter().enumerate().rev() {
            let behind = behind as i32;
            // Whoever is at the foot goes on along the floor, so that all of them get there.
            let (step, last) = ((t / STEP) as i32 - behind, STEPS + 2 - behind);
            if step >= 0 {
                let (x, y) = (FIRST.0 + step.min(last), FIRST.1 + step.min(STEPS - 1));
                // Nothing else moves meanwhile: moments that are equal weigh nothing.
                let walks = step < last && step % 2 == 0;
                paint::creature(&mut grid, x, y, glyph, ink, walks);
            }
        }
        let gleams = changed.is_some_and(|after| after < GLEAM);
        let words = format!("Floor {}", if changed.is_some() { to } else { from });
        let long = letters(&words).count() as i32;
        let ink = if gleams { Ink::GOLD } else { Ink::CREAM };
        let left = (SIDE - long) / 2;
        grid.say(left - 1, WORDS_ROW, &format!(" {words} "), ink, Ink::BLACK);
        paint::border(&mut grid, (0, 0), (SIDE, SIDE), Ink::KHAKI);
        let title = |width| scope.fill_within("{repo.name}", width);
        paint::header(&mut grid, title, ' ', None);
        grid
    });
    Scene {
        frames: frames.collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::check;
    use crate::kinds::tests::{HERO, on_floor, pals, repo, says, scope};
    use crate::paint::is_rock;
    use crate::screen::Letter;

    #[test]
    fn the_party_comes_down_and_the_rock_changes_with_the_zone_alone() {
        for (from, to) in [(46, 47), (50, 51), (39, 42), (1, 1_000_000)] {
            let (snapshot, repo) = (on_floor(to), repo("atlas", 3, 0));
            let scene = draw(from, &scope(&snapshot, &repo), &pals(2), &HERO);
            check(&scene, &[]);
            let (first, last) = (&scene.frames[0], scene.frames.last().unwrap());
            assert_eq!(scene.frames.len(), 40);
            for (grid, floor) in [(first, from), (last, to), (&scene.frames[STILL], to)] {
                let words = format!("Floor {floor}");
                let left = (16 - words.len() as i32) / 2;
                let inks = [Ink::CREAM, Ink::GOLD];
                assert!(
                    inks.iter().any(|&ink| says(grid, left, 13, &words, ink)),
                    "{floor}"
                );
                let corners = [(1, 1), (14, 1), (1, 14), (14, 14)];
                let zone = paint::zone(floor);
                assert!(corners.iter().all(|&(x, y)| is_rock(grid, x, y, zone)));
            }
        }
    }

    #[test]
    fn everybody_gets_to_the_foot_of_the_stairs() {
        let (snapshot, repo) = (on_floor(47), repo("atlas", 3, 0));
        for count in 0..=2 {
            let scene = draw(46, &scope(&snapshot, &repo), &pals(count), &HERO);
            let feet = |grid: &Grid| {
                let row = (1..15).filter(|&x| paint::feet(grid, x, FIRST.1 + STEPS));
                row.count()
            };
            assert_eq!(feet(scene.frames.last().unwrap()), count + 1);
            assert_eq!(feet(&scene.frames[0]), 0);
        }
    }

    #[test]
    fn the_cave_is_empty_where_the_party_walks() {
        let map = Map::new(&CAVE.map(|row| row.chars().collect::<Vec<char>>()));
        for step in 0..STEPS {
            for y in FIRST.1 + step..=FIRST.1 + step + 1 {
                assert_eq!(map.at(FIRST.0 + step, y), Letter::Ground, "{step}, {y}");
            }
        }
    }

    #[test]
    fn a_hero_with_the_colour_of_either_ground_is_khaki() {
        // Floor 11 is on teal ground, and floor 10 on navy.
        let (snapshot, repo) = (on_floor(11), repo("atlas", 3, 0));
        for (ink, expected) in [
            (Ink::NAVY, Ink::KHAKI),
            (Ink::TEAL, Ink::KHAKI),
            (Ink::GREEN, Ink::GREEN),
        ] {
            let hero = Hero { ink, ..HERO };
            let scene = draw(10, &scope(&snapshot, &repo), &[], &hero);
            let shown = scene.frames[0].get(FIRST.0, FIRST.1).unwrap();
            assert_eq!(shown.ink, expected);
        }
    }
}
