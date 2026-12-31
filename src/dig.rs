//! Rooms that nobody drew: each seed digs one of its own, out of numbers alone.

use crate::encounter::{Encounter, fits, meet};
use crate::noise::noise;
use crate::palette::Ink;
use crate::screen::{Art, Common, Letter, Map, Mark, Place, Room, Thing, Tint};
use crate::story::room::visit;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::iter;
use std::ops::RangeInclusive;

/// A cell of a map, as column and row.
type Cell = (i32, i32);
type Cells = BTreeSet<Cell>;

/// After this many tries without a good room, one drawn by hand does.
const TRIES: usize = 50;

/// So many seeds are tried for a room with space for an encounter.
const SEEDS: i64 = 12;

/// Where the inside of a room may be: the walls take one cell more.
const INSIDE: RangeInclusive<i32> = 2..=13;

/// How many cells the party walks through, about as many as in the rooms drawn by hand: a game stays
/// as long as it was.
const STEPS: RangeInclusive<usize> = 12..=20;

/// How a room is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Hall,
    Cave,
    Pillars,
    Twin,
    Cross,
    Ring,
}

const SHAPES: [Shape; 6] = [
    Shape::Hall,
    Shape::Cave,
    Shape::Pillars,
    Shape::Twin,
    Shape::Cross,
    Shape::Ring,
];

/// What a room was used for, which decides what is left in it.
struct Theme {
    /// What stands in a row along a wall, one and the other in turn.
    row: [(char, Ink); 2],
    /// From one to the next of a row.
    apart: i32,
    /// What lies in the corners.
    corners: [(char, Ink); 2],
    /// How many of ten such rooms have water.
    wet: i32,
}

/// Pink, gold and green are left to the skulls, the chest and the party, which must stand out.
const THEMES: [Theme; 7] = [
    // A crypt, with its graves.
    Theme {
        row: [('⊥', Ink::KHAKI), ('⊥', Ink::STONE)],
        apart: 2,
        corners: [('⟁', Ink::CREAM), ('⊶', Ink::ASH)],
        wet: 2,
    },
    // A pantry, with its jars and sacks.
    Theme {
        row: [('⚱', Ink::CLAY), ('⚱', Ink::WOOD)],
        apart: 1,
        corners: [('⛼', Ink::WOOD), ('⛼', Ink::CLAY)],
        wet: 2,
    },
    // A garden under the ground.
    Theme {
        row: [('♣', Ink::WINE), ('⸙', Ink::MAUVE)],
        apart: 2,
        corners: [('"', Ink::MOSS), ('"', Ink::OLIVE)],
        wet: 8,
    },
    // An armoury.
    Theme {
        row: [('†', Ink::KHAKI), ('⛨', Ink::KHAKI)],
        apart: 1,
        corners: [('╥', Ink::WOOD), ('⟁', Ink::CREAM)],
        wet: 0,
    },
    // A library, with its shelves.
    Theme {
        row: [('⟏', Ink::KHAKI), ('⟏', Ink::CLAY)],
        apart: 1,
        corners: [('╥', Ink::WOOD), ('⟁', Ink::CREAM)],
        wet: 0,
    },
    // A vein of crystals.
    Theme {
        row: [('♦', Ink::INDIGO), ('◇', Ink::VIOLET)],
        apart: 2,
        corners: [('◇', Ink::INDIGO), ('♦', Ink::VIOLET)],
        wet: 5,
    },
    // A camp of somebody who came before.
    Theme {
        row: [('⛼', Ink::CLAY), ('⚱', Ink::WOOD)],
        apart: 1,
        corners: [('⟁', Ink::CREAM), ('"', Ink::OLIVE)],
        wet: 4,
    },
];

/// The numbers of a seed, one after the other.
struct Dice {
    seed: i64,
    thrown: u32,
}

impl Dice {
    /// A number between these two, both included.
    fn throw(&mut self, least: i32, most: i32) -> i32 {
        self.thrown += 1;
        least + (noise(self.seed, self.thrown) * f64::from(most - least + 1)) as i32
    }

    fn pick<T: Copy>(&mut self, of: &[T]) -> Option<T> {
        let last = of.len().checked_sub(1)?;
        Some(of[self.throw(0, last as i32) as usize])
    }
}

/// A room that passes the [`check`], the same for the same seed; `None` if no try made one.
pub fn room(seed: i64) -> Option<Room> {
    tries(seed).take(TRIES).flatten().next()
}

/// A room with an encounter in it, for the same project as the [`room`] of this `seed` and so with as many skulls:
/// each is an issue. `spot` says where in the room it is. `None` if no try has space for that.
pub fn room_with(encounter: Encounter, seed: i64, spot: i64) -> Option<Room> {
    let skulls = room(seed)?.place.map.spots(Letter::Foe).len();
    // Some shapes have never space for a stall: another seed has another shape.
    let rooms = (seed..seed + SEEDS).flat_map(|seed| tries(seed).take(TRIES).flatten());
    let mut met = rooms.filter_map(|room| meet(&room, encounter, spot, Some(skulls)));
    met.next()
}

/// The tries of a seed, each with the room it made if that is a good one. They have the shape and the
/// theme in common, or the shapes that are easy to dig would be seen more than the others.
fn tries(seed: i64) -> impl Iterator<Item = Option<Room>> {
    let mut dice = Dice { seed, thrown: 0 };
    let shape = SHAPES[dice.throw(0, SHAPES.len() as i32 - 1) as usize];
    let theme = &THEMES[dice.throw(0, THEMES.len() as i32 - 1) as usize];
    iter::repeat_with(move || dig(shape, theme, &mut dice).filter(|room| check(room).is_ok()))
}

/// Tries once. Most of what makes a bad room ends the try at once.
fn dig(shape: Shape, theme: &Theme, dice: &mut Dice) -> Option<Room> {
    let (hall, mut water) = lay_out(shape, dice);
    let mut open = hall.clone();
    let sides = [Side::Left, Side::Right, Side::Top, Side::Bottom];
    let from = dice.pick(&sides)?;
    let others: Vec<Side> = sides.into_iter().filter(|&side| side != from).collect();
    let to = dice.pick(&others)?;
    let (from, to) = (door(from, &mut open, dice)?, door(to, &mut open, dice)?);

    let dry = &open - &water;
    // The chest may be wherever the party can walk by it, and neither rush nor wander.
    let visits = chests(&hall, &dry).into_iter().filter_map(|chest| {
        let way = way(from, to, chest, &dry)?;
        STEPS.contains(&way.len()).then_some((chest, way))
    });
    let visits: Vec<(Cell, Vec<Cell>)> = visits.collect();
    let nth = dice.throw(0, visits.len() as i32 - 1) as usize;
    let (chest, way) = visits.into_iter().nth(nth)?;
    let mut free = &hall - &water;
    for (x, y) in way.iter().copied().chain([chest]) {
        for cell in [(x, y), (x, y + 1)] {
            free.remove(&cell);
        }
    }
    free.remove(&(chest.0, chest.1 - 1));

    let mut bridge = Cells::new();
    if water.is_empty() && dice.throw(1, 10) <= theme.wet {
        (water, bridge) = stream(&way, chest, &open, &free, dice);
        if water.is_empty() {
            water = pond(&free, &open, dice);
        }
        free = &(&free - &water) - &bridge;
    }
    let rug = rug(chest, dice);
    let things = furnish(theme, chest, &open, &mut free, dice);
    // Whoever stops by the chest has some room around.
    for cell in &rug {
        free.remove(cell);
    }
    let skulls = skulls(chest, &free, &things, dice);

    let mut rows = vec![vec!['>'; 14]; 14];
    let mut write = |(x, y): Cell, letter| {
        if (1..=14).contains(&x) && (1..=14).contains(&y) {
            rows[(y - 1) as usize][(x - 1) as usize] = letter;
        }
    };
    for &(x, y) in &open {
        for beside in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy))) {
            if !open.contains(&beside) {
                write(beside, '#');
            }
        }
        write((x, y), if rug.contains(&(x, y)) { ',' } else { '.' });
    }
    for &cell in &water {
        write(cell, '~');
    }
    for &cell in &bridge {
        write(cell, '=');
    }
    for (&cell, &letter) in &things.cells {
        write(cell, letter);
    }
    for &cell in &skulls {
        write(cell, '!');
    }
    let common = Common {
        title: "{repo.name}".to_owned(),
        count: Some("{repo.stars}".to_owned()),
        sign: '★',
        art: shores(&(&water | &bridge), &open),
        text: Vec::new(),
    };
    let place = Place {
        common,
        map: Map::new(&rows),
        wall: [Ink::BLACK; 3],
        floor: Ink::NAVY,
        trees: Vec::new(),
        seed: dice.seed,
        things: things.kinds,
    };
    Some(Room {
        place,
        path: way,
        chest,
        meeting: None,
    })
}

/// Whether the inside of a room may be here. The corner at the top left, with the walls around the
/// room, is left to the minimap and to what is written below it.
fn is_inside((x, y): Cell) -> bool {
    let is_corner = (x <= 5 && y <= 4) || (x <= 4 && y == 5);
    INSIDE.contains(&x) && INSIDE.contains(&y) && !is_corner
}

fn block(columns: RangeInclusive<i32>, rows: RangeInclusive<i32>) -> Cells {
    let cells = columns.flat_map(|x| rows.clone().map(move |y| (x, y)));
    cells.filter(|&cell| is_inside(cell)).collect()
}

/// The cells inside an ellipse, given the double of its centre and of its half axes, so that it may
/// also be between two cells.
fn round((x, y): Cell, (a, b): Cell) -> Cells {
    let far = |v: i32, middle: i32, other: i32| ((2 * v - middle) * other).pow(2);
    let cells = INSIDE.flat_map(|x| INSIDE.map(move |y| (x, y)));
    cells
        .filter(|&(cx, cy)| far(cx, x, b) + far(cy, y, a) <= (a * b).pow(2))
        .filter(|&cell| is_inside(cell))
        .collect()
}

/// The inside of a room, and the water that belongs to its shape.
fn lay_out(shape: Shape, dice: &mut Dice) -> (Cells, Cells) {
    let mut water = Cells::new();
    let mut hall = match shape {
        Shape::Hall => {
            let (left, top) = (dice.throw(3, 6), dice.throw(2, 6));
            let (wide, high) = (dice.throw(7, 9), dice.throw(6, 9));
            let mut hall = block(left..=left + wide - 1, top..=top + high - 1);
            // Its corners may be cut.
            let cut = dice.throw(0, 2);
            let far = |v: i32, from: i32, long: i32| (v - from).min(from + long - 1 - v);
            hall.retain(|&(x, y)| far(x, left, wide) + far(y, top, high) >= cut);
            hall
        }
        Shape::Cave => {
            let mut cave = Cells::new();
            let (mut x, mut y) = (dice.throw(12, 20), dice.throw(14, 18));
            for _ in 0..dice.throw(3, 4) {
                cave.extend(round((x, y), (dice.throw(5, 9), dice.throw(4, 7))));
                (x, y) = (x + dice.throw(-5, 5), y + dice.throw(-5, 5));
            }
            cave
        }
        Shape::Pillars => {
            // Two or four of them, with an aisle around each.
            let (left, top) = (dice.throw(3, 4), dice.throw(4, 5));
            let high = dice.throw(7, 10).min(14 - top);
            let mut hall = block(left..=left + 9, top..=top + high - 1);
            let rows = if high > 9 {
                vec![2, 6]
            } else {
                vec![dice.throw(2, high - 4)]
            };
            hall.retain(|&(x, y)| {
                let is_beside = [2, 3, 6, 7].contains(&(x - left));
                !(is_beside && rows.iter().any(|row| [0, 1].contains(&(y - top - row))))
            });
            hall
        }
        Shape::Twin if dice.throw(0, 1) == 0 => {
            // One above the other.
            let (left, split) = (dice.throw(6, 7), dice.throw(5, 6));
            let mut twin = block(left..=left + dice.throw(4, 6), 2..=split);
            let low = dice.throw(2, 5);
            twin.extend(block(low..=low + dice.throw(6, 8), split + 4..=13));
            let door = left + dice.throw(1, 2);
            twin.extend(block(door..=door + 1, split..=split + 4));
            twin
        }
        Shape::Twin => {
            // Side by side.
            let split = dice.throw(5, 6);
            let (first, second) = (dice.throw(6, 7), dice.throw(3, 7));
            let mut twin = block(2..=split, first..=first + dice.throw(4, 5));
            twin.extend(block(split + 4..=13, second..=second + dice.throw(5, 6)));
            let door = first + dice.throw(1, 2);
            twin.extend(block(split..=split + 4, door..=door + 1));
            twin
        }
        Shape::Cross => {
            let (left, top) = (dice.throw(6, 7), dice.throw(6, 7));
            let mut cross = block(left..=left + dice.throw(3, 4), 2..=13);
            cross.retain(|&(_, y)| (top - 3..=top + 5).contains(&y));
            cross.extend(block(3..=13, top..=top + dice.throw(2, 3)));
            cross
        }
        Shape::Ring => {
            let (wide, high) = (dice.throw(8, 10), dice.throw(8, 9));
            let (left, top) = (dice.throw(3, 14 - wide), dice.throw(4, 14 - high));
            let hall = block(left..=left + wide - 1, top..=top + high - 1);
            let core = block(left + 3..=left + wide - 4, top + 3..=top + high - 4);
            // A smaller pool would be a puddle.
            if wide > 8 && dice.throw(0, 1) == 0 {
                water = core;
                hall
            } else {
                &hall - &core
            }
        }
    };
    smooth(&mut hall);
    water.retain(|cell| hall.contains(cell));
    (hall, water)
}

/// Takes away the cells that are in no square of four.
fn thin(cells: &mut Cells) {
    let before = cells.clone();
    let is_square = |(x, y): Cell| {
        let four = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
        four.iter().all(|cell| before.contains(cell))
    };
    cells.retain(|&(x, y)| {
        let squares = [(x, y), (x - 1, y), (x, y - 1), (x - 1, y - 1)];
        squares.into_iter().any(is_square)
    });
}

/// Leaves nothing one cell wide, neither inside a room nor in the rock around it.
fn smooth(hall: &mut Cells) {
    thin(hall);
    loop {
        let before = hall.clone();
        let mut notches = block(INSIDE, INSIDE);
        notches.retain(|&(x, y)| {
            let around = [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)];
            around.iter().filter(|cell| before.contains(cell)).count() > 2
        });
        hall.extend(notches);
        thin(hall);
        // It never gets smaller, as each cell keeps its square, and so this comes to an end.
        if *hall == before {
            return;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// Digs a passage from a side of the screen to the hall, and gives the cell where one comes in.
fn door(side: Side, open: &mut Cells, dice: &mut Dice) -> Option<Cell> {
    // The feet take a row more, and a passage is two cells wide either way.
    let cells = |along: i32, deep: i32| match side {
        Side::Left => [(deep, along), (deep, along + 1)],
        Side::Right => [(15 - deep, along), (15 - deep, along + 1)],
        Side::Top => [(along, deep), (along + 1, deep)],
        Side::Bottom => [(along, 15 - deep), (along + 1, 15 - deep)],
    };
    // Away from the corner of the minimap.
    let least = match side {
        Side::Left | Side::Top => 6,
        Side::Right | Side::Bottom => 3,
    };
    let is_open = |cell: &Cell| open.contains(cell);
    let reach = |along: i32| {
        let deep = (1..=9).find(|&deep| cells(along, deep).iter().all(is_open))?;
        // Beside a passage there is rock until it opens.
        let beside = (1..deep).flat_map(|deep| {
            let [first, _] = cells(along - 1, deep);
            let [_, last] = cells(along + 1, deep);
            [first, last]
        });
        (!beside.into_iter().any(|cell| is_open(&cell))).then_some((along, deep))
    };
    let doors: Vec<(i32, i32)> = (least..=12).filter_map(reach).collect();
    let (along, deep) = dice.pick(&doors)?;
    open.extend((1..deep).flat_map(|deep| cells(along, deep)));
    Some(cells(along, 1)[0])
}

/// Where the chest may be: against a wall if it can, with the star above it, and with the party
/// below.
fn chests(hall: &Cells, dry: &Cells) -> Vec<Cell> {
    let is_free = |&&(x, y): &&Cell| (-1..=3).all(|dy| dry.contains(&(x, y + dy)));
    let all: Vec<Cell> = hall.iter().filter(is_free).copied().collect();
    let is_by_the_wall = |&(x, y): &Cell| {
        let beside = [-1, 0, 1].map(|dx| hall.contains(&(x + dx, y - 1)));
        !hall.contains(&(x, y - 2)) && beside == [true; 3]
    };
    let best: Vec<Cell> = all.iter().copied().filter(is_by_the_wall).collect();
    if best.is_empty() { all } else { best }
}

/// The way from a door to the chest and out of the other one, with as few turns as can be.
fn way(from: Cell, to: Cell, chest: Cell, dry: &Cells) -> Option<Vec<Cell>> {
    let stop = (chest.0, chest.1 + 2);
    // The feet of whoever is on the last row are behind the frame. Nobody passes by the chest before
    // the stop, or the party would stop there.
    let is_free = |&(x, y): &Cell| {
        let far = (x - chest.0).abs() + (y - chest.1).abs();
        dry.contains(&(x, y))
            && (y == 14 || dry.contains(&(x, y + 1)))
            && (far > 2 || (x, y) == stop)
    };
    let mut free: Cells = dry.iter().copied().filter(is_free).collect();
    let mut way = walk(from, stop, &free)?;
    // It goes on without treading its own steps again.
    for cell in &way {
        free.remove(cell);
    }
    free.insert(stop);
    way.extend(walk(stop, to, &free)?.into_iter().skip(1));
    Some(way)
}

/// The shortest walk through the `free` cells; a turn costs as much as three more steps.
fn walk(from: Cell, to: Cell, free: &Cells) -> Option<Vec<Cell>> {
    // A cell and the step that led there.
    type State = (Cell, Cell);
    const START: Cell = (0, 0);
    let mut next = BinaryHeap::from([Reverse((0, (from, START), (from, START)))]);
    let mut before: BTreeMap<State, State> = BTreeMap::new();
    while let Some(Reverse((cost, state, origin))) = next.pop() {
        if before.contains_key(&state) {
            continue;
        }
        before.insert(state, origin);
        let ((x, y), step) = state;
        if (x, y) == to {
            let mut way = vec![to];
            let mut at = state;
            while at.0 != from {
                at = before[&at];
                way.push(at.0);
            }
            way.reverse();
            return Some(way);
        }
        for turn in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let beside = (x + turn.0, y + turn.1);
            if free.contains(&beside) {
                let turns = step != START && step != turn;
                let price = if turns { 4 } else { 1 };
                next.push(Reverse((cost + price, (beside, turn), state)));
            }
        }
    }
    None
}

/// A pond, round on the side of the room and straight along its walls; none if there is no space.
fn pond(free: &Cells, open: &Cells, dice: &mut Dice) -> Cells {
    let is_by_a_wall = |&&(x, y): &&Cell| {
        let beside = [(x - 1, y), (x + 1, y), (x, y + 1)];
        beside.iter().any(|cell| !open.contains(cell))
    };
    let shores: Vec<Cell> = free.iter().filter(is_by_a_wall).copied().collect();
    for _ in 0..8 {
        let Some((x, y)) = dice.pick(&shores) else {
            break;
        };
        let half = (dice.throw(5, 8), dice.throw(4, 6));
        let mut pond = &round((2 * x, 2 * y), half) & free;
        thin(&mut pond);
        if (8..=18).contains(&pond.len()) {
            return pond;
        }
    }
    Cells::new()
}

/// A stream that crosses the room from wall to wall, and the bridge where the way goes over it; none
/// where the way does not run across the room, away from the chest.
fn stream(
    way: &[Cell],
    chest: Cell,
    open: &Cells,
    free: &Cells,
    dice: &mut Dice,
) -> (Cells, Cells) {
    let mut found = Vec::new();
    for pair in way.windows(2) {
        let (left, y) = pair[0].min(pair[1]);
        let is_level = pair[0].1 == pair[1].1;
        if !is_level || (-3..=2).contains(&(chest.0 - left - 1)) {
            continue;
        }
        let bridge: Cells = [(0, 0), (1, 0), (0, 1), (1, 1)]
            .map(|(dx, dy)| (left + dx, y + dy))
            .into();
        // Above and below the bridge it may bend.
        let mut stream = Cells::new();
        for (from, down) in [(y - 1, -1), (y + 2, 1)] {
            let mut bed = left;
            for y in (0..14).map(|far| from + far * down) {
                let bend = bed + dice.throw(-1, 1);
                let bent = [
                    (bend, y),
                    (bend + 1, y),
                    (bend, y + down),
                    (bend + 1, y + down),
                ];
                if y != from && dice.throw(0, 2) == 0 && bent.iter().all(|cell| open.contains(cell))
                {
                    bed = bend;
                }
                let row = [(bed, y), (bed + 1, y)];
                if !row.iter().any(|cell| open.contains(cell)) {
                    break;
                }
                // Where it would run into a passage there is no hall, and so it is not free.
                stream.extend(row.into_iter().filter(|cell| open.contains(cell)));
            }
        }
        if stream.len() > 5 && stream.is_subset(free) && bridge.is_subset(open) {
            found.push((stream, bridge));
        }
    }
    let nth = dice.throw(0, found.len() as i32 - 1) as usize;
    found.into_iter().nth(nth).unwrap_or_default()
}

/// The pictures that round the corners of the water where no wall is near.
fn shores(water: &Cells, open: &Cells) -> Vec<Art> {
    let is_shore = |cell: Cell| open.contains(&cell) && !water.contains(&cell);
    let mut round = Cells::new();
    let corner = |&(x, y): &Cell| {
        let [above, below] = [is_shore((x, y - 1)), is_shore((x, y + 1))];
        let [left, right] = [is_shore((x - 1, y)), is_shore((x + 1, y))];
        // The first row of the water is dark, the others are light.
        let (glyph, ink) = match (above, below, left, right) {
            (true, false, true, false) => ('🭈', Ink::INDIGO),
            (true, false, false, true) => ('🬽', Ink::INDIGO),
            (false, true, true, false) => ('◥', Ink::BLUE),
            (false, true, false, true) => ('◤', Ink::BLUE),
            _ => return None,
        };
        // Two corners that touch would make a tip.
        if round.contains(&(x, y - 1)) || round.contains(&(x - 1, y)) {
            return None;
        }
        round.insert((x, y));
        let mark = Mark {
            glyph,
            ink: Tint::Ink(ink),
            ground: Ink::BLACK,
            is_steady: false,
        };
        Some(Art {
            at: (x, y),
            rows: vec![vec![mark]],
            flicker: Vec::new(),
            every: 1,
            beat: (1, 1),
        })
    };
    water.iter().filter_map(corner).collect()
}

/// What stands in a room, and what each letter means.
#[derive(Default)]
struct Things {
    cells: BTreeMap<Cell, char>,
    kinds: BTreeMap<char, Thing>,
}

impl Things {
    /// Puts a thing in a cell, which is free no more.
    fn put(&mut self, cell: Cell, (glyph, ink): (char, Ink), free: &mut Cells) {
        let is_same = |(_, thing): &(&char, &Thing)| (thing.glyph, thing.ink) == (glyph, ink);
        let known = self.kinds.iter().find(is_same).map(|(&letter, _)| letter);
        // A theme has fewer things than there are digits.
        let letter = known.unwrap_or((b'0' + self.kinds.len() as u8) as char);
        let flicker = Vec::new();
        let thing = Thing {
            glyph,
            ink,
            flicker,
        };
        self.kinds.entry(letter).or_insert(thing);
        self.cells.insert(cell, letter);
        free.remove(&cell);
    }
}

/// Puts the things of a theme where somebody would: a row along a wall, on both sides of the chest if
/// it can, and something in the corners.
fn furnish(theme: &Theme, chest: Cell, open: &Cells, free: &mut Cells, dice: &mut Dice) -> Things {
    let mut things = Things::default();
    let is_wall = |cell: Cell| !open.contains(&cell);
    // Nothing beside the chest and its star.
    let is_apart = |(x, y): Cell| (x - chest.0).abs() > 1 || y > chest.1 || y < chest.1 - 1;
    let is_back =
        |free: &Cells, at: Cell| free.contains(&at) && is_wall((at.0, at.1 - 1)) && is_apart(at);

    let most = if theme.apart == 1 { 3 } else { 2 };
    let mut pairs = Vec::new();
    for nth in 0..dice.throw(most - 1, most) {
        let far = 2 + nth * theme.apart;
        let pair = [chest.0 - far, chest.0 + far].map(|x| (x, chest.1 - 1));
        if pair.iter().any(|&cell| !is_back(free, cell)) {
            break;
        }
        pairs.push(pair);
    }
    if pairs.is_empty() {
        // A row on its own, by any wall it has behind.
        let starts: Vec<Cell> = free
            .iter()
            .copied()
            .filter(|&at| is_back(free, at))
            .collect();
        let row = |&(x, y): &Cell| {
            let cells = (0..most).map(|nth| (x + nth * theme.apart, y));
            cells
                .take_while(|&at| is_back(free, at))
                .collect::<Vec<_>>()
        };
        let mut rows: Vec<Vec<Cell>> = starts.iter().map(row).collect();
        let longest = rows.iter().map(Vec::len).max().unwrap_or(0);
        rows.retain(|row| row.len() == longest);
        let row = (!rows.is_empty())
            .then(|| rows.swap_remove(dice.throw(0, rows.len() as i32 - 1) as usize));
        for (nth, cell) in row.into_iter().flatten().enumerate() {
            things.put(cell, theme.row[nth % 2], free);
        }
    }
    for (nth, pair) in pairs.into_iter().enumerate() {
        for cell in pair {
            things.put(cell, theme.row[nth % 2], free);
        }
    }

    for nth in 0..dice.throw(2, 3) as usize {
        let is_corner = |&&(x, y): &&Cell| {
            let is_alone = |dx: i32| !things.cells.contains_key(&(x + dx, y));
            is_wall((x - 1, y)) != is_wall((x + 1, y))
                && is_wall((x, y - 1)) != is_wall((x, y + 1))
                && [-1, 1].into_iter().all(is_alone)
                && is_apart((x, y))
        };
        let corners: Vec<Cell> = free.iter().filter(is_corner).copied().collect();
        let Some((x, y)) = dice.pick(&corners) else {
            break;
        };
        let (glyph, ink) = theme.corners[nth % 2];
        things.put((x, y), (glyph, ink), free);
        // A fire burns on its embers.
        if glyph == '⟁' && free.contains(&(x, y + 1)) {
            things.put((x, y + 1), ('∵', Ink::WOOD), free);
        }
    }
    things
}

/// The spots for the skulls, apart from the chest and from each other: more in a larger room.
fn skulls(chest: Cell, free: &Cells, things: &Things, dice: &mut Dice) -> Vec<Cell> {
    let fits = |&&(x, y): &&Cell| {
        let far = (x - chest.0).abs().max((y - chest.1).abs());
        let beside = [(x, y - 1), (x - 1, y), (x + 1, y), (x, y + 2)];
        far > 1
            && [(x, y + 1), (x + 1, y + 1)]
                .iter()
                .all(|cell| free.contains(cell))
            && !beside.iter().any(|cell| things.cells.contains_key(cell))
    };
    let mut spots: Vec<Cell> = free.iter().filter(fits).copied().collect();
    let mut skulls = Vec::new();
    while skulls.len() < (free.len() / 9).clamp(2, 4)
        && let Some((x, y)) = dice.pick(&spots)
    {
        skulls.push((x, y));
        spots.retain(|&(left, top)| (left - x).abs().max((top - y).abs()) > 2);
    }
    skulls
}

/// The rug where the party stands by the chest.
fn rug((x, y): Cell, dice: &mut Dice) -> Cells {
    // How far it goes to each side in the rows from the one of the chest down.
    const RUGS: [[i32; 4]; 4] = [[1, 2, 2, 1], [0, 1, 2, 2], [-1, 1, 2, 1], [-1, -1, 3, 3]];
    let sides = RUGS[dice.throw(0, RUGS.len() as i32 - 1) as usize];
    let row = |(y, side): (i32, i32)| (-side..=side).map(move |dx| (x + dx, y));
    (y..).zip(sides).flat_map(row).collect()
}

/// Whether a room shows all there is to see: the whole way is open, feet included, from a door to the
/// chest, where the party stops below it, and out of the other; nothing stands on something else; there are two skulls at least; and
/// the corner of the minimap is rock. Or else what is wrong.
pub fn check(room: &Room) -> Result<(), String> {
    let map = &room.place.map;
    // With the three cells below the minimap.
    let corner = (1..=3).flat_map(|y| (1..=4).map(move |x| (x, y)));
    for (x, y) in corner.chain((1..=3).map(|x| (x, 4))) {
        if map.at(x, y) != Letter::Rock {
            return Err(format!("no rock in the corner at {x}, {y}"));
        }
    }
    let must_be_open = |what: &str, (x, y): Cell| {
        let open = [Letter::Ground, Letter::Floor, Letter::Path, Letter::Plank];
        let is_open = open.contains(&map.at(x, y));
        is_open
            .then_some(())
            .ok_or_else(|| format!("{what} at {x}, {y}"))
    };
    let visit = visit(room, 0);
    let is_door = |&(x, y): &Cell| [1, 14].contains(&x) || [1, 14].contains(&y);
    if !visit.way.first().is_some_and(is_door) {
        return Err("no door to come in".to_owned());
    }
    if !visit.leaves || !visit.way.last().is_some_and(is_door) {
        return Err("no door to go out".to_owned());
    }
    let mut taken = Cells::new();
    for &(x, y) in &visit.way {
        // Below the last row there is the frame, and the map says that it is open.
        for cell in [(x, y), (x, y + 1)] {
            must_be_open("the way is blocked", cell)?;
            taken.insert(cell);
        }
    }
    let mut take = |what: &str, (x, y): Cell| {
        let is_free = taken.insert((x, y));
        is_free
            .then_some(())
            .ok_or_else(|| format!("{what} in the way at {x}, {y}"))
    };
    // The star comes out above it, and its shadow is below.
    let (x, y) = room.chest;
    for cell in [(x, y - 1), (x, y), (x, y + 1)] {
        must_be_open("the chest is blocked", cell)?;
        take("the chest is", cell)?;
    }
    if visit.way[visit.stop] != (x, y + 2) {
        return Err("the way does not stop below the chest".to_owned());
    }
    let skulls = map.spots(Letter::Foe);
    if skulls.len() < 2 {
        return Err("fewer than two skulls".to_owned());
    }
    for (x, y) in skulls {
        must_be_open("a skull has no feet", (x, y + 1))?;
        take("a skull is", (x, y))?;
        take("a skull is", (x, y + 1))?;
    }
    fits(room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::kinds::check as whole;
    use crate::kinds::room::draw;
    use crate::kinds::tests::{HERO, on_floor, pals, repo, scope};
    use crate::phosphor::{PICTURE, Screen};
    use std::fs;

    /// A room that passes, by a way along rows 6 and 7 and a chest at (11, 4).
    const GOOD: [&str; 14] = [
        ">>>>>>>>>>>>>>",
        ">>>>>########>",
        ">>>>>#......#>",
        ">>>>>#.!....#>",
        "######......##",
        "..............",
        "..............",
        "######....!.##",
        ">>>>>#......#>",
        ">>>>>#..!..m#>",
        ">>>>>#....~~#>",
        ">>>>>########>",
        ">>>>>>>>>>>>>>",
        ">>>>>>>>>>>>>>",
    ];

    /// The good room with another letter in one cell.
    fn with((x, y): Cell, letter: char) -> Room {
        let mut rows = GOOD.map(|row| row.chars().collect::<Vec<char>>());
        rows[y as usize - 1][x as usize - 1] = letter;
        let mut good = room(0).unwrap();
        good.place.map = Map::new(&rows);
        (good.path, good.chest) = (vec![(1, 6), (14, 6)], (11, 4));
        good
    }

    #[test]
    fn a_room_with_something_wrong_does_not_pass() {
        assert_eq!(check(&with((1, 1), '>')), Ok(()));
        let good = || with((1, 1), '>');
        let path = |path: &[Cell]| Room {
            path: path.to_vec(),
            ..good()
        };
        let chest = |chest| Room { chest, ..good() };
        for (room, wrong) in [
            (with((4, 3), '.'), "no rock in the corner at 4, 3"),
            (with((3, 4), '#'), "no rock in the corner at 3, 4"),
            (path(&[(2, 6), (14, 6)]), "no door to come in"),
            (path(&[(1, 6), (13, 6)]), "no door to go out"),
            (path(&[(1, 6), (11, 6)]), "no door to go out"),
            (with((5, 6), '#'), "the way is blocked at 5, 6"),
            (with((5, 7), '~'), "the way is blocked at 5, 7"),
            (with((8, 7), 'm'), "the way is blocked at 8, 7"),
            (with((9, 6), '!'), "the way is blocked at 9, 6"),
            (with((11, 3), 'm'), "the chest is blocked at 11, 3"),
            (with((11, 5), '~'), "the chest is blocked at 11, 5"),
            (chest((11, 5)), "the chest is in the way at 11, 6"),
            (chest((8, 9)), "the way does not stop below the chest"),
            (with((8, 5), 'm'), "a skull has no feet at 8, 5"),
            (with((9, 5), '!'), "a skull is in the way at 9, 6"),
        ] {
            assert_eq!(check(&room), Err(wrong.to_owned()));
        }
        let mut rows = GOOD.map(|row| row.replace('!', ".").chars().collect::<Vec<char>>());
        rows[8][9] = '!';
        let mut lonely = good();
        lonely.place.map = Map::new(&rows);
        assert_eq!(check(&lonely), Err("fewer than two skulls".to_owned()));
        // A bridge is as good as the ground.
        assert_eq!(check(&with((5, 7), '=')), Ok(()));
    }

    /// What one sees of a room, whatever its seed.
    fn seen(room: &Room) -> String {
        let letter = |(x, y)| match room.place.map.at(x, y) {
            Letter::Rock => '>',
            Letter::Wall => '#',
            Letter::Foe => '!',
            Letter::Water => '~',
            Letter::Plank => '=',
            Letter::Floor => ',',
            Letter::Thing(letter) => room.place.things[&letter].glyph,
            _ => '.',
        };
        let cells = (1..=14).flat_map(|y| (1..=14).map(move |x| (x, y)));
        let map: String = cells.map(letter).collect();
        format!("{map} {:?} {:?}", room.path, room.chest)
    }

    /// Digs the rooms of many seeds, each of which must be good. Gives how many are different, the
    /// most tries one took, and a number that is another if any of them changes.
    fn dig_all(seeds: i64) -> (usize, usize, i64) {
        let (mut rooms, mut most, mut sum) = (BTreeSet::new(), 0, 0);
        for seed in 0..seeds {
            let took = tries(seed).take(TRIES).position(|room| room.is_some());
            most = most.max(took.unwrap_or_else(|| panic!("{seed}: no room")) + 1);
            let room = room(seed).unwrap();
            assert_eq!(check(&room), Ok(()), "{seed}");
            let visit = visit(&room, 0);
            assert!(STEPS.contains(&visit.way.len()), "{seed}");
            let seen = seen(&room);
            for letter in seen.chars() {
                sum = (sum * 31 + i64::from(u32::from(letter))) % 1_000_000_007;
            }
            rooms.insert(seen);
        }
        (rooms.len(), most, sum)
    }

    #[test]
    fn every_seed_digs_a_good_room_and_the_same_on_every_system() {
        let (different, _, sum) = dig_all(400);
        assert_eq!((different, sum), (400, 504_041_586));
    }

    #[test]
    #[ignore = "digs 10,000 rooms and tells how many tries they took"]
    fn ten_thousand_seeds_dig_good_rooms() {
        let (different, most, _) = dig_all(10_000);
        println!("{different} different rooms, {most} tries at most");
        assert!(different > 9_990, "{different}");
    }

    #[test]
    fn rooms_have_every_shape_and_every_theme_and_are_drawn_whole() {
        let (snapshot, repo) = (Snapshot::example(), repo("lantern", 3, 4));
        let (mut shapes, mut glyphs, mut wet, mut bridges) = (Vec::new(), BTreeSet::new(), 0, 0);
        for seed in 0..200 {
            let shape = SHAPES[Dice { seed, thrown: 0 }.throw(0, 5) as usize];
            shapes.push(shape);
            let room = room(seed).unwrap();
            let visit = visit(&room, 3);
            let scope = scope(&snapshot, &repo);
            whole(&draw(&room, &visit, &scope, &pals(2), &HERO, 0, 6), &[]);
            glyphs.extend(room.place.things.values().map(|thing| thing.glyph));
            wet += usize::from(!room.place.map.cells(Letter::Water).is_empty());
            bridges += usize::from(!room.place.map.cells(Letter::Plank).is_empty());
        }
        for shape in SHAPES {
            let count = shapes.iter().filter(|&&one| one == shape).count();
            assert!(count > 15, "{shape:?}: {count} of 200");
        }
        for (glyph, _) in THEMES.iter().flat_map(|theme| theme.row) {
            assert!(glyphs.contains(&glyph), "{glyph}");
        }
        assert!(
            (40..120).contains(&wet) && bridges > 5,
            "{wet} wet, {bridges} bridges"
        );
    }

    #[test]
    #[ignore = "draws out/rooms/dug.ppm, four rooms in each zone, to be looked at"]
    fn pictures_of_dug_rooms() {
        const SIDE: usize = 4;
        let first = std::env::var("SEED").map_or(0, |seed| seed.parse().unwrap());
        let (screen, repo) = (Screen::new(), repo("lantern", 3, 4));
        let mut dots = vec![[0; 3]; (PICTURE * SIDE).pow(2)];
        for nth in 0..SIDE * SIDE {
            let snapshot = on_floor([6, 16, 26, 36][nth / SIDE]);
            let scope = scope(&snapshot, &repo);
            let room = room(first + nth as i64).unwrap();
            let visit = visit(&room, 3);
            let scene = draw(&room, &visit, &scope, &pals(2), &HERO, 0, 6);
            let shone = screen.shine(&scene.frames[visit.stop * 2 + 5]);
            let (left, top) = (nth % SIDE * PICTURE, nth / SIDE * PICTURE);
            for (y, row) in shone.chunks(PICTURE).enumerate() {
                let at = (top + y) * PICTURE * SIDE + left;
                dots[at..at + PICTURE].copy_from_slice(row);
            }
        }
        let head = format!("P6 {0} {0} 255\n", PICTURE * SIDE);
        fs::create_dir_all("out/rooms").unwrap();
        let ppm = [head.as_bytes(), dots.as_flattened()].concat();
        fs::write("out/rooms/dug.ppm", ppm).unwrap();
    }
}
