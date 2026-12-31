//! What the party may meet in a room on its way, one thing at most: which one, and where it fits.

use crate::grid::{SIDE, letters};
use crate::noise::noise;
use crate::screen::{Letter, Map, Room};
use crate::story::room::{Visit, visit};
use std::collections::BTreeSet;

/// A cell of a map, as column and row.
type Cell = (i32, i32);

/// The row of the words, the last one inside the frame.
pub const WORDS_ROW: i32 = 14;

/// How many steps the party still walks after it: the words are there to be read.
const AFTER: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Encounter {
    /// Sells a gem from a stall.
    Merchant,
    /// Spikes come out of the ground, and whoever passes jumps.
    Trap,
    /// A wall opens on a hidden gem.
    Secret,
    Fountain,
    /// The chest bites the air before it gives what it has.
    Mimic,
    /// It wakes up and comes along.
    Animal,
}

impl Encounter {
    #[cfg(test)]
    pub const ALL: [Encounter; 6] = [
        Encounter::Merchant,
        Encounter::Trap,
        Encounter::Secret,
        Encounter::Fountain,
        Encounter::Mimic,
        Encounter::Animal,
    ];

    /// What it is, for whoever looks for two seconds.
    pub fn words(self) -> &'static str {
        match self {
            Encounter::Merchant => "A merchant",
            Encounter::Trap => "A trap!",
            Encounter::Secret => "A secret!",
            Encounter::Fountain => "A fountain",
            Encounter::Mimic => "A mimic!",
            Encounter::Animal => "A friend",
        }
    }
}

/// What the party may meet in the game of a turn, what it should be first and then instead of it where that has
/// no space; nothing in half of the games. `person` and `game` are the seeds of who looks and of this one
/// game. Half of the encounters are for every second game, the others for those between: none comes twice running.
pub fn encounters(person: i64, game: i64, turn: u64) -> Vec<Encounter> {
    use Encounter::{Animal, Fountain, Merchant, Mimic, Secret, Trap};
    if noise(game, 0) < 0.5 {
        return Vec::new();
    }
    let is_even = (turn % 2 == 0) == (person % 2 == 0);
    let mut left = if is_even {
        vec![Merchant, Secret, Animal]
    } else {
        vec![Fountain, Trap, Mimic]
    };
    let nth = |chance: u32, of: usize| (noise(game, chance) * of as f64) as usize;
    let first = left.remove(nth(1, 3));
    let second = left.remove(nth(2, 2));
    vec![first, second, left[0]]
}

/// An encounter in its place in a room.
#[derive(Clone, Debug, PartialEq)]
pub struct Meeting {
    pub encounter: Encounter,
    /// The cells it takes besides those of the way. The first one of a stall and of a
    /// fountain is the top left of nine; those of a trap are where one jumps to; an animal goes through its
    /// own to the way; behind a wall they go from the wall inwards;
    /// for a mimic they are above and below the chest.
    pub cells: Vec<Cell>,
    /// The step of the way where the party meets it.
    pub step: usize,
    /// The column where its words begin.
    pub words: i32,
    /// The map once a wall has opened.
    pub opened: Option<Map>,
}

/// Puts an encounter in a room where it fits, the same for the same `seed`. If it `clears`, what stands
/// around it is taken away, so that one sees it well; else it goes where nothing is. None if no place does.
pub fn meet(room: &Room, encounter: Encounter, seed: i64, clears: bool) -> Option<Room> {
    // Most rooms have no space for the words, which is soon known.
    words(room, None, encounter)?;
    let visit = visit(room, 0);
    let spots = spots(room, &visit, encounter).into_iter().zip(0..);
    let mut spots: Vec<_> = spots.map(|(spot, nth)| (noise(seed, nth), spot)).collect();
    // The nearest ones are the easiest to see together with the party.
    spots.sort_by(|(chance, spot), (other_chance, other)| {
        let near = spot.0.max(2).cmp(&other.0.max(2));
        near.then(chance.total_cmp(other_chance))
    });
    spots.into_iter().find_map(|(_, (_, cells, step))| {
        let mut met = room.clone();
        if clears && encounter != Encounter::Mimic {
            clear(&mut met.place.map, &cells);
        }
        // A mimic is the chest, and a secret is behind a wall: anything else is apart from the chest and the skulls.
        let is_apart = !matches!(encounter, Encounter::Mimic | Encounter::Secret);
        let is_by_the_chest = cells.iter().flat_map(around).any(|cell| cell == room.chest);
        if is_apart && (is_by_the_chest || !skulls_by(&met.place.map, &cells).is_empty()) {
            return None;
        }
        let opened = (encounter == Encounter::Secret).then(|| open(&met.place.map, &cells));
        let words = words(room, opened.as_ref(), encounter)?;
        met.meeting = Some(Meeting {
            encounter,
            cells,
            step,
            words,
            opened,
        });
        fits(&met).is_ok().then_some(met)
    })
}

/// Where an encounter may be: how far from the way, the cells it takes and the step where it is met. Whether
/// they are free is for the check to say.
fn spots(room: &Room, visit: &Visit, encounter: Encounter) -> Vec<(i32, Vec<Cell>, usize)> {
    let (way, stop) = (&visit.way, visit.stop);
    let last = if visit.leaves {
        way.len() - 1
    } else {
        stop + AFTER
    };
    // Not as soon as the party comes in, nor when it is about to leave.
    let steps = 2..=last.saturating_sub(AFTER).min(way.len() - 1);
    let everywhere = || (1..=14).flat_map(|y| (1..=14).map(move |x| (x, y)));
    // How far some cells are from the way, and where it is nearest to them.
    let nearest = |cells: &[Cell]| {
        let far = |step: usize| {
            let (x, y) = way[step];
            let far = |&(cx, cy): &Cell| (cx - x).abs() + (cy - y).abs().min((cy - y - 1).abs());
            cells.iter().map(far).min().unwrap_or(i32::MAX)
        };
        steps.clone().map(|step| (far(step), step)).min()
    };
    let is_open = |cell: Cell| is_open(&room.place.map, cell);
    match encounter {
        Encounter::Merchant | Encounter::Fountain => {
            let block = |(left, top): Cell| {
                let cells = (top..top + 3).flat_map(|y| (left..left + 3).map(move |x| (x, y)));
                let cells: Vec<Cell> = cells.collect();
                let (far, step) = nearest(&cells)?;
                Some((far, cells, step)).filter(|_| far <= 3)
            };
            everywhere()
                .filter(|&cell| is_open(cell))
                .filter_map(block)
                .collect()
        }
        Encounter::Trap => {
            let jump = |step: usize| {
                let four = way.get(step - 1..step + 3)?;
                let y = four[0].1;
                // Who follows does not stop over the spikes, and nobody comes back on them.
                let is_clear = step > stop || step + 5 <= stop;
                let columns = [four[1].0, four[2].0];
                let is_trodden = columns.iter().any(|&x| way.contains(&(x, y + 1)));
                (is_clear && !is_trodden && four.iter().all(|cell| cell.1 == y))
                    .then(|| (0, columns.map(|x| (x, y - 1)).to_vec(), step))
            };
            steps.clone().filter_map(jump).collect()
        }
        Encounter::Secret => {
            let niche = |(x, y): Cell| {
                let to = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                let behind =
                    move |(dx, dy): Cell| [0, 1, 2].map(|deep| (x + dx * deep, y + dy * deep));
                let from = to
                    .into_iter()
                    .filter(move |&(dx, dy)| is_open((x - dx, y - dy)));
                from.map(behind)
            };
            let near = |cells: [Cell; 3]| {
                let (far, step) = nearest(&cells[..1])?;
                Some((far, cells.to_vec(), step)).filter(|_| far <= 4)
            };
            let walls = room.place.map.spots(Letter::Wall).into_iter();
            walls.flat_map(niche).filter_map(near).collect()
        }
        // Its eye is where the star comes out.
        Encounter::Mimic => {
            let (x, y) = room.chest;
            vec![(0, vec![(x, y - 1), (x, y + 1)], stop)]
        }
        Encounter::Animal => {
            // Straight to the feet of whoever is at a step, from the left, the right, below or above.
            let paths = |step: usize| {
                let (x, y) = way[step];
                let from = [(-1, 0, y + 1), (1, 0, y + 1), (0, 1, y + 1), (0, -1, y)];
                let path = move |far: i32, (dx, dy, y): (i32, i32, i32)| {
                    let cells = (1..=far).rev().map(|far| (x + dx * far, y + dy * far));
                    (far, cells.collect(), step)
                };
                [1, 2]
                    .into_iter()
                    .flat_map(move |far| from.map(|to| path(far, to)))
            };
            let paths = steps.clone().flat_map(paths);
            // A heart comes out above it.
            let has_room =
                |(_, cells, _): &(i32, Vec<Cell>, usize)| is_open((cells[0].0, cells[0].1 - 1));
            paths.filter(has_room).collect()
        }
    }
}

/// Whether the encounter of a room, if it has one, has all the space it needs: the way, the chest and the
/// skulls are not in it nor on each other, and its words are over rock. Or else what is wrong.
pub fn fits(room: &Room) -> Result<(), String> {
    let Some(meeting) = &room.meeting else {
        return Ok(());
    };
    let map = &room.place.map;
    let long = letters(meeting.encounter.words()).count() as i32;
    for x in meeting.words..meeting.words + long {
        let maps = [Some(map), meeting.opened.as_ref()];
        let mut maps = maps.into_iter().flatten();
        if maps.any(|map| map.at(x, WORDS_ROW) != Letter::Rock) {
            return Err(format!("no rock under the words at {x}, {WORDS_ROW}"));
        }
    }
    let Some(opened) = &meeting.opened else {
        let is_bare = |&(x, y): &Cell| {
            let letter = map.at(x, y);
            [Letter::Ground, Letter::Floor, Letter::Path].contains(&letter)
        };
        // The spikes come out below the feet of whoever jumps.
        let is_trap = meeting.encounter == Encounter::Trap;
        let spikes = meeting.cells.iter().filter(|_| is_trap);
        if let Some((x, y)) = spikes.map(|(x, y)| (*x, y + 2)).find(|cell| !is_bare(cell)) {
            return Err(format!("no ground for the spikes at {x}, {y}"));
        }
        let taken = taken(room, meeting.encounter);
        let blocked = |cell: &&Cell| !is_bare(cell) || taken.contains(cell);
        return match meeting.cells.iter().find(blocked) {
            Some((x, y)) => Err(format!("the encounter is blocked at {x}, {y}")),
            None => Ok(()),
        };
    };
    // Behind the wall that opens there was only rock, with rock or wall around it.
    let is_closed = |x: i32, y: i32| [Letter::Rock, Letter::Wall].contains(&map.at(x, y));
    let covered = covered(room);
    let (wall, niche) = meeting.cells.split_first().ok_or("a secret is nowhere")?;
    for (x, y) in niche.iter().flat_map(around) {
        let is_inside = (1..=14).contains(&x) && (1..=14).contains(&y);
        // The corner is of the minimap and of the floor below it.
        if !is_inside || (x <= 4 && y <= 4) || !is_closed(x, y) || covered.contains(&(x, y)) {
            return Err(format!("no rock around the secret at {x}, {y}"));
        }
    }
    let is_dug = |&(x, y): &Cell| opened.at(x, y) == Letter::Ground;
    let opens = map.at(wall.0, wall.1) == Letter::Wall && meeting.cells.iter().all(is_dug);
    opens
        .then_some(())
        .ok_or_else(|| "the wall does not open".to_owned())
}

/// The cells of whoever is in a room, feet included, and of the chest, with its star and its shadow but for a
/// mimic, which uses them; and those that its file covers with something.
fn taken(room: &Room, encounter: Encounter) -> BTreeSet<Cell> {
    let two = |(x, y): Cell| [(x, y), (x, y + 1)];
    let way = visit(room, 0).way.into_iter().flat_map(two);
    let skulls = room.place.map.spots(Letter::Foe).into_iter().flat_map(two);
    let (x, y) = room.chest;
    let chest = (y - 1..=y + 1).map(|y| (x, y));
    let chest = chest.filter(|&cell| encounter != Encounter::Mimic || cell == room.chest);
    let taken = way.chain(skulls).chain(chest);
    taken.chain(covered(room)).collect()
}

/// The cells where the file of a room puts a picture or a text. How long a text is depends on the data, so it
/// has its whole row.
fn covered(room: &Room) -> BTreeSet<Cell> {
    let common = &room.place.common;
    let rows = common.text.iter().map(|text| text.at.1);
    let mut covered: BTreeSet<Cell> = rows.flat_map(|y| (0..SIDE).map(move |x| (x, y))).collect();
    for art in &common.art {
        for (y, row) in (art.at.1..).zip(&art.rows) {
            let marks = (art.at.0..).zip(row).filter(|(_, mark)| mark.glyph != ' ');
            covered.extend(marks.map(|(x, _)| (x, y)));
        }
    }
    covered
}

/// A cell and those around it.
fn around(&(x, y): &Cell) -> impl Iterator<Item = Cell> + use<> {
    (x - 1..=x + 1).flat_map(move |x| (y - 1..=y + 1).map(move |y| (x, y)))
}

fn is_open(map: &Map, (x, y): Cell) -> bool {
    let is_thing = matches!(map.at(x, y), Letter::Thing(_));
    is_thing || [Letter::Ground, Letter::Floor, Letter::Path].contains(&map.at(x, y))
}

/// Takes away what stands in these cells and around them: things, and skulls as long as two are left.
fn clear(map: &mut Map, cells: &[Cell]) {
    for (x, y) in cells.iter().flat_map(around) {
        if matches!(map.at(x, y), Letter::Thing(_)) {
            map.bare(x, y);
        }
    }
    for (x, y) in skulls_by(map, cells) {
        if map.spots(Letter::Foe).len() > 2 {
            map.bare(x, y);
        }
    }
}

/// The skulls that touch these cells, feet included.
fn skulls_by(map: &Map, cells: &[Cell]) -> Vec<Cell> {
    let near: BTreeSet<Cell> = cells.iter().flat_map(around).collect();
    let mut skulls = map.spots(Letter::Foe);
    skulls.retain(|&(x, y)| near.contains(&(x, y)) || near.contains(&(x, y + 1)));
    skulls
}

/// The map with these cells dug in it, and walls around them.
fn open(map: &Map, cells: &[Cell]) -> Map {
    let mut opened = map.clone();
    for (x, y) in cells.iter().flat_map(around) {
        if opened.at(x, y) == Letter::Rock {
            opened.put(x, y, Letter::Wall);
        }
    }
    for &(x, y) in cells {
        opened.put(x, y, Letter::Ground);
    }
    opened
}

/// The column where the words may begin, as near to the middle as can be: only over rock, where the file
/// of the room puts nothing.
fn words(room: &Room, opened: Option<&Map>, encounter: Encounter) -> Option<i32> {
    let covered = covered(room);
    let is_rock = |x: i32| {
        let maps = [Some(&room.place.map), opened];
        let is_rock = |map: &Map| map.at(x, WORDS_ROW) == Letter::Rock;
        maps.into_iter().flatten().all(is_rock) && !covered.contains(&(x, WORDS_ROW))
    };
    let long = letters(encounter.words()).count() as i32;
    let fits = |&left: &i32| (left..left + long).all(is_rock);
    let starts = (1..SIDE - long).filter(fits);
    starts.min_by_key(|left| (2 * left + long - SIDE).abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::encode::encode;
    use crate::kinds::check as whole;
    use crate::kinds::room::draw;
    use crate::kinds::tests::{HERO, on_floor, pals, repo, says, scope};
    use crate::palette::Ink;
    use crate::screen::Library;
    use crate::{dig, dig::check};
    use std::collections::BTreeMap;
    use std::fs;

    #[test]
    fn half_of_the_games_have_an_encounter_and_none_comes_twice_running() {
        let mut shares: BTreeMap<Encounter, usize> = BTreeMap::new();
        for person in [7, 8] {
            let games = (0..2000).map(|turn| encounters(person, 1000 * person + turn as i64, turn));
            let games: Vec<Vec<Encounter>> = games.collect();
            for pair in games.windows(2) {
                // Not even the ones that would take its place.
                assert!(!pair[0].iter().any(|one| pair[1].contains(one)), "{pair:?}");
            }
            for game in games.iter().filter(|game| !game.is_empty()) {
                assert_eq!(game.iter().collect::<BTreeSet<_>>().len(), 3);
                *shares.entry(game[0]).or_default() += 1;
            }
        }
        assert_eq!(shares.len(), 6);
        let all: usize = shares.values().sum();
        assert!((1900..2100).contains(&all), "{shares:?}");
        assert!(
            shares.values().all(|share| (270..400).contains(share)),
            "{shares:?}"
        );
    }

    #[test]
    fn every_encounter_has_its_space_in_a_room_dug_for_it_in_every_zone() {
        let repo = repo("lantern", 3, 9);
        for encounter in Encounter::ALL {
            let mut dug = 0;
            for seed in 0..16 {
                let Some(room) = dig::room_with(encounter, seed) else {
                    continue;
                };
                dug += 1;
                let what = format!("{encounter:?}, {seed}");
                assert_eq!(check(&room), Ok(()), "{what}");
                assert_eq!(
                    dig::room_with(encounter, seed).as_ref(),
                    Some(&room),
                    "{what}"
                );
                let meeting = room.meeting.as_ref().unwrap();
                assert_eq!(meeting.encounter, encounter);

                // The visit is what it would be without it.
                let plain = Room {
                    meeting: None,
                    ..room.clone()
                };
                assert_eq!(visit(&room, 3), visit(&plain, 3));
                let snapshot = on_floor([6, 16, 26, 100][seed as usize % 4]);
                let scope = scope(&snapshot, &repo);
                let visit = visit(&room, 3);
                let [met, plain] =
                    [&room, &plain].map(|room| draw(room, &visit, &scope, &pals(2), &HERO, 0, 6));
                assert_eq!(met.frames.len(), plain.frames.len(), "{what}");
                whole(&met, &[]);
                let words = |grid| {
                    says(
                        grid,
                        meeting.words,
                        WORDS_ROW,
                        encounter.words(),
                        Ink::CREAM,
                    )
                };
                let said = met.frames.iter().filter(|grid| words(grid)).count();
                assert!(
                    said >= 10 && words(met.frames.last().unwrap()),
                    "{what}: {said}"
                );
                let is_labelled = |scene: &crate::kinds::Scene| {
                    says(
                        &scene.frames[0],
                        1,
                        4,
                        ["↓6", "↓16", "↓26", "100"][seed as usize % 4],
                        Ink::CREAM,
                    )
                };
                assert!(
                    is_labelled(&met) && is_labelled(&plain),
                    "{what}: the floor"
                );
                let stars = |scene: &crate::kinds::Scene| {
                    let (x, y) = room.chest;
                    let star = |grid: &&crate::grid::Grid| says(grid, x, y - 1, "★", Ink::GOLD);
                    scene.frames.iter().filter(star).count()
                };
                assert!(stars(&met) > 3 && stars(&plain) > 3, "{what}: the star");
            }
            assert!(dug >= 9, "{encounter:?}: {dug} of 16");
        }
    }

    #[test]
    fn a_room_of_a_file_has_an_encounter_only_where_nothing_is() {
        let rooms = Library::load(None).unwrap().rooms;
        for (name, room) in &rooms {
            let met = Encounter::ALL.map(|encounter| meet(room, encounter, 5, false));
            let fit: Vec<&Room> = met.iter().flatten().collect();
            assert!(!fit.is_empty(), "{name}");
            for met in fit {
                assert_eq!(fits(met), Ok(()), "{name}");
                assert_eq!(met.place, room.place, "{name}");
            }
        }
        let hold = &rooms["hold"];
        let is_met =
            |room: &Room| Encounter::ALL.map(|encounter| meet(room, encounter, 5, false).is_some());
        // Nothing is said where the file has something, and nothing fits without its words.
        let mut full = hold.clone();
        for x in 1..=14 {
            full.place.map.put(x, WORDS_ROW, Letter::Wall);
        }
        assert_eq!(is_met(&full), [false; 6]);
        let mut signed = hold.clone();
        signed.place.common.text.push(crate::screen::Text {
            at: (2, WORDS_ROW),
            ink: crate::screen::Tint::Ink(Ink::GOLD),
            say: "{repo.name}".to_owned(),
            center: false,
            blink: None,
            shine: false,
            zero: None,
        });
        assert_eq!(is_met(&signed), [false; 6]);
        // Where a hall is empty there is space for a stall too.
        let mut empty = hold.clone();
        for (x, y) in (2..=13).flat_map(|x| (5..=11).map(move |y| (x, y))) {
            empty.place.map.put(x, y, Letter::Ground);
        }
        assert_eq!(is_met(&empty)[0..2], [true; 2]);
    }

    #[test]
    fn a_wall_opens_on_the_same_room_that_was_there() {
        let mut opened = 0;
        for seed in 0..12 {
            let Some(room) = dig::room_with(Encounter::Secret, seed) else {
                continue;
            };
            let meeting = room.meeting.as_ref().unwrap();
            let after = meeting.opened.as_ref().unwrap();
            let near: BTreeSet<Cell> = meeting.cells.iter().flat_map(around).collect();
            for (x, y) in (1..=14).flat_map(|y| (1..=14).map(move |x| (x, y))) {
                let (before, after) = (room.place.map.at(x, y), after.at(x, y));
                let is_new =
                    near.contains(&(x, y)) && [Letter::Rock, Letter::Wall].contains(&before);
                assert!(before == after || is_new, "{seed}: {x}, {y}");
            }
            opened += 1;
        }
        assert!(opened > 6, "{opened}");
    }

    #[test]
    fn an_encounter_without_its_space_does_not_pass() {
        let met = |encounter| {
            let room = (0..).find_map(|seed| dig::room_with(encounter, seed));
            room.unwrap()
        };
        let wrong = |mut room: Room, (x, y): Cell, letter| {
            room.place.map.put(x, y, letter);
            fits(&room).unwrap_err()
        };
        let trap = met(Encounter::Trap);
        let (x, y) = trap.meeting.as_ref().unwrap().cells[0];
        for (cell, what) in [
            ((x, y), format!("the encounter is blocked at {x}, {y}")),
            (
                (x, y + 2),
                format!("no ground for the spikes at {x}, {}", y + 2),
            ),
        ] {
            assert_eq!(wrong(trap.clone(), cell, Letter::Wall), what);
        }
        let words = trap.meeting.as_ref().unwrap().words;
        let what = format!("no rock under the words at {words}, {WORDS_ROW}");
        assert_eq!(wrong(trap, (words, WORDS_ROW), Letter::Wall), what);
        let mimic = met(Encounter::Mimic);
        let (x, y) = mimic.chest;
        let what = format!("the encounter is blocked at {x}, {}", y + 1);
        assert_eq!(wrong(mimic, (x, y + 1), Letter::Water), what);
        let secret = met(Encounter::Secret);
        let (x, y) = secret.meeting.as_ref().unwrap().cells[2];
        let what = wrong(secret, (x, y), Letter::Ground);
        assert!(what.starts_with("no rock around the secret"), "{what}");
    }

    #[test]
    fn whoever_passes_a_trap_jumps_and_lands() {
        let room = (0..)
            .find_map(|seed| dig::room_with(Encounter::Trap, seed))
            .unwrap();
        let (snapshot, repo) = (Snapshot::example(), repo("lantern", 3, 0));
        let visit = visit(&room, 3);
        let scene = draw(
            &room,
            &visit,
            &scope(&snapshot, &repo),
            &pals(2),
            &HERO,
            0,
            6,
        );
        let step = room.meeting.as_ref().unwrap().step;
        let rest = if step > visit.stop { 20 } else { 0 };
        let mut looks = vec![(HERO.glyph, HERO.ink)];
        looks.extend(pals(2).iter().map(|pal| (pal.glyph, pal.ink)));
        for (nth, (glyph, ink)) in looks.into_iter().enumerate() {
            for (after, up) in [(-1, 0), (0, 1), (1, 1), (2, 0)] {
                let (x, y) = visit.way[(step as i32 + after) as usize];
                let t = (step + nth * 2) * 2 + rest;
                let grid = &scene.frames[(t as i32 + after * 2) as usize];
                assert!(
                    says(grid, x, y - up, &glyph.to_string(), ink),
                    "{nth}, {after}"
                );
            }
        }
    }

    /// `SEED` gives other rooms.
    #[test]
    #[ignore = "draws out/encounters/*.gif, to be looked at"]
    fn pictures_of_every_encounter() {
        let first = std::env::var("SEED").map_or(0, |seed| seed.parse().unwrap());
        fs::create_dir_all("out/encounters").unwrap();
        let repo = repo("lantern", 3, 2);
        for (encounter, nth) in Encounter::ALL.into_iter().zip(0..) {
            let mut seeds = first + nth * 100..;
            let room = seeds
                .find_map(|seed| dig::room_with(encounter, seed))
                .unwrap();
            let snapshot = on_floor([6, 16, 26, 36][nth as usize % 4]);
            let scope = scope(&snapshot, &repo);
            let scene = draw(&room, &visit(&room, 3), &scope, &pals(2), &HERO, 0, 6);
            let gif = encode(&[scene.frames]).unwrap();
            fs::write(format!("out/encounters/{encounter:?}.gif"), gif).unwrap();
        }
    }
}
