//! The kinds of screens, each drawn as a loop of moments.

pub mod chart;
mod common;
mod encounter;
pub mod fight;
pub mod list;
pub mod place;
pub mod rest;
pub mod room;
pub mod stairs;
pub mod title;

pub use common::common;

use crate::grid::Grid;
use crate::paint::{self, Cells};
use crate::palette::Ink;
use crate::screen::{Letter, Map, Place, Thing};
use crate::slots::Scope;

/// A screen, moment by moment. After the last one the first comes again.
pub struct Scene {
    pub frames: Vec<Grid>,
}

/// The person, as a creature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hero {
    pub glyph: char,
    pub ink: Ink,
}

/// Draws what places and rooms have in common: ground, wood, floor and things. There is no floor in
/// the `shaded` cells nor under a thing. In a zone with a `soil` of its own, ground and floor have that
/// ink, and a thing that has it too takes another, to be seen.
fn land(grid: &mut Grid, place: &Place, shaded: &Cells, soil: Option<Ink>, t: usize) {
    let map = &place.map;
    paint::ground(grid, map, soil.unwrap_or(Ink::NAVY), place.seed);
    paint::wood(grid, &cells(map, Letter::Wood), place.seed, &place.trees);

    let things = place.things.iter().flat_map(|(&letter, thing)| {
        let spots = map.spots(Letter::Thing(letter));
        spots.into_iter().map(move |spot| (spot, thing))
    });
    let things: Vec<((i32, i32), &Thing)> = things.collect();
    let mut floor = &cells(map, Letter::Floor) - shaded;
    for (spot, _) in &things {
        floor.remove(spot);
    }
    paint::floor(grid, &floor, soil.unwrap_or(place.floor));
    let apart = |ink| if Some(ink) == soil { Ink::KHAKI } else { ink };
    for ((x, y), thing) in things {
        let thing = Thing {
            glyph: thing.glyph,
            ink: apart(thing.ink),
            flicker: thing.flicker.iter().copied().map(apart).collect(),
        };
        paint::thing(grid, x, y, &thing, t);
    }
}

fn cells(map: &Map, letter: Letter) -> Cells {
    map.cells(letter).into_iter().collect()
}

/// A skull for each open issue of the project, as long as the map has spots.
fn skulls(map: &Map, scope: &Scope) -> Vec<((i32, i32), char)> {
    let issues = scope.repo.map_or(0, |repo| repo.issues as usize);
    let spots = map.spots(Letter::Foe).into_iter().take(issues);
    let skulls = std::iter::once('🕱').chain(std::iter::repeat('☠'));
    spots.zip(skulls).collect()
}

/// Whether somebody who stands still lifts a foot. That happens now and then: each `turn` of
/// `turns` has its own part of the loop, and `late` keeps two of them from stepping together.
fn steps(t: usize, turn: usize, turns: usize, late: usize) -> bool {
    t / 24 % turns == turn % turns && (t + late) / 6 % 2 == 0
}

/// Fails unless every cell is a glyph of the font and the frame is whole, but for the cells in
/// `over` that something may cover. That a cell is one glyph in two colours needs no check: a `Grid`
/// holds nothing else.
#[cfg(test)]
pub fn check(scene: &Scene, over: &[(i32, i32)]) {
    use crate::font::shape;
    use crate::grid::SIDE;

    let mut empty = Grid::new();
    paint::border(&mut empty, (0, 0), (SIDE, SIDE), Ink::KHAKI);
    // What `put` draws for a character the font lacks.
    let missing = shape('?').unwrap().index;
    assert!(!scene.frames.is_empty());
    for (t, grid) in scene.frames.iter().enumerate() {
        for (x, y) in (0..SIDE * SIDE).map(|at| (at % SIDE, at / SIDE)) {
            let cell = grid.get(x, y).unwrap();
            assert_ne!(cell.glyph, missing, "moment {t}, cell {x}, {y}");
            // The title may cover the top of the frame, but not its corners.
            let is_frame = x == 0 || x == SIDE - 1 || y == SIDE - 1;
            if is_frame && !over.contains(&(x, y)) {
                assert_eq!(Some(cell), empty.get(x, y), "moment {t}, cell {x}, {y}");
            }
        }
    }
}

/// What the tests of the kinds draw with.
#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::data::{Repo, Snapshot};
    use crate::font::shape;
    use crate::grid::letters;
    use crate::paint::tests::cell;
    use crate::phosphor::{PICTURE, Screen};
    use crate::screen::{Library, Of};
    use crate::slots::{Pal, Tongue};
    use crate::story;
    use crate::weather::Weather;
    use std::fs;

    pub const HERO: Hero = Hero {
        glyph: '⚇',
        ink: Ink::GREEN,
    };

    pub fn repo(name: &str, stars: u32, issues: u32) -> Repo {
        Repo {
            name: format!("octo-hero/{name}"),
            language: None,
            stars,
            issues,
            commits: 1,
        }
    }

    /// The first agents of the approved screens, up to three.
    pub fn pals(count: usize) -> Vec<Pal> {
        let looks = [('⌤', Ink::GOLD), ('🕱', Ink::BLUE), ('☠', Ink::VIOLET)];
        let pal = |(glyph, ink)| Pal {
            id: "",
            name: String::new(),
            glyph,
            ink,
            hearts: 1,
            merged: 1,
        };
        looks.map(pal).into_iter().take(count).collect()
    }

    /// The hero and so many agents, as a fight and a rest take them.
    pub fn party(agents: usize) -> Vec<(char, Ink)> {
        let friends = pals(agents).into_iter().map(|pal| (pal.glyph, pal.ink));
        [(HERO.glyph, HERO.ink)]
            .into_iter()
            .chain(friends)
            .collect()
    }

    /// The scope of a screen that shows no project.
    pub fn profile(snapshot: &Snapshot) -> Scope<'_> {
        Scope {
            snapshot,
            level: 79,
            repo: None,
            agent: None,
            language: None,
            page: (1, 1),
        }
    }

    pub fn scope<'a>(snapshot: &'a Snapshot, repo: &'a Repo) -> Scope<'a> {
        Scope {
            repo: Some(repo),
            ..profile(snapshot)
        }
    }

    /// The invented profile on another floor.
    pub fn on_floor(floor: u32) -> Snapshot {
        let mut snapshot = Snapshot::example();
        let mut come = snapshot.come();
        come.floor = floor;
        snapshot.progress = Some(come);
        snapshot
    }

    /// GitHub shows only the first picture to whoever turns animations off.
    #[test]
    fn every_shipped_screen_begins_with_a_telling_picture() {
        let (library, snapshot) = (Library::load(None).unwrap(), Snapshot::example());
        let repo = repo("atlas", 3, 9);
        let (project, person) = (scope(&snapshot, &repo), profile(&snapshot));
        let mut scenes: Vec<(String, Scene)> = Vec::new();
        for (name, title) in &library.titles {
            let scene = title::draw(title, &person, &pals(3), &HERO);
            scenes.push((format!("titles/{name}"), scene));
        }
        for (name, place) in &library.places {
            let scene = place::draw(place, Weather::Clear, &project, &pals(3), &HERO);
            scenes.push((format!("places/{name}"), scene));
        }
        for (name, room) in &library.rooms {
            let visit = story::room::visit(room, repo.stars);
            let scene = room::draw(room, &visit, &project, &pals(3), &HERO, 2, 6);
            scenes.push((format!("rooms/{name}"), room::alone(room, &visit, scene)));
        }
        for (name, list) in &library.lists {
            let tongue = Tongue {
                name: "Rust".to_owned(),
                glyph: '⊡',
                ink: Ink::GOLD,
                percent: 9,
            };
            let items = match list.of {
                Of::Agents => list::Items::Agents(pals(3)),
                Of::Languages => list::Items::Languages(vec![tongue; 4]),
            };
            let scene = list::draw(list, &person, &items).unwrap();
            scenes.push((format!("lists/{name}"), scene));
        }
        scenes.push(("chart".to_owned(), chart::draw(&person, 9)));
        let week = story::fight::fight(&snapshot.days, &snapshot.collected, &[1, 1]);
        for (name, foe) in &library.foes {
            let arena = &library.fights[&foe.arena];
            let scene = fight::draw(arena, foe, &week, &party(2), &person);
            scenes.push((format!("foes/{name}"), scene));
        }
        for rest in rest::Rest::ALL {
            let (stage, foe) = (&library.rests[rest.name()], &library.foes["bug"]);
            let scene = rest::draw(rest, stage, foe, &party(2), &person);
            scenes.push((format!("rests/{}", rest.name()), scene));
        }

        let count = |grid: &Grid, c: char| {
            let glyph = shape(c).unwrap().index;
            let cells = (0..16).flat_map(|x| (0..16).map(move |y| (x, y)));
            let cells = cells.filter(|&(x, y)| grid.get(x, y).unwrap().glyph == glyph);
            cells.count()
        };
        let mut blinking = 0;
        for (name, Scene { frames }) in &scenes {
            // No cell is in the dark that is not in the fullest picture, but for a few that change.
            let fewest = frames.iter().map(|grid| count(grid, ' ')).min().unwrap();
            assert!(count(&frames[0], ' ') <= fewest + 10, "{name}");
            // Whoever blinks does it later.
            let open = frames.iter().map(|grid| count(grid, '◉')).max().unwrap();
            assert_eq!(count(&frames[0], '◉'), open, "{name}");
            blinking += usize::from(frames.iter().any(|grid| count(grid, '◉') < open));
        }
        assert!(blinking > 0);
    }

    /// Fails unless the glyphs of a screen are those of `rows`.
    pub fn looks(grid: &Grid, rows: [&str; 16]) {
        for (y, row) in (0..).zip(rows) {
            assert_eq!(letters(row).count(), 16, "{row}");
            for (x, c) in (0..).zip(letters(row)) {
                let glyph = grid.get(x, y).unwrap().glyph;
                assert_eq!(glyph, shape(c).unwrap().index, "{x}, {y} is no {c:?}");
            }
        }
    }

    /// Whether `text` is written from a cell on, in one ink.
    pub fn says(grid: &Grid, x: i32, y: i32, text: &str, ink: Ink) -> bool {
        let there = |(x, c)| grid.get(x, y) == cell(c, ink, Ink::BLACK);
        (x..).zip(text.chars()).all(there)
    }

    /// Writes a grid as two pictures, bare and on the phosphor screen.
    pub fn save(path: &str, grid: &Grid) {
        let bare = grid.pixels().into_iter().map(Ink::rgb).collect();
        let shone = Screen::new().shine(grid);
        for (kind, side, dots) in [("", 128, bare), ("-phosphor", PICTURE, shone)] {
            let head = format!("P6 {side} {side} 255\n");
            let ppm = [head.as_bytes(), dots.as_flattened()].concat();
            fs::write(format!("{path}{kind}.ppm"), ppm).unwrap();
        }
    }
}
