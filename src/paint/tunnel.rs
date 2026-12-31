use super::{chance, pick};
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::{Letter, Map};

const ROCK: char = '▒';

/// The colours of the tunnels on some floors.
#[derive(Debug, PartialEq)]
pub struct Zone {
    rock: Ink,
    /// Those of the walls: one that comes twice is seen more.
    stones: [Ink; 5],
    /// What one walks on; none where the file of a room says it.
    pub soil: Option<Ink>,
}

/// From the first floor down: caves, roots, ice and embers. No agent has the ink of a soil.
const ZONES: [Zone; 4] = [
    Zone {
        rock: Ink::ASH,
        stones: [Ink::STONE, Ink::STONE, Ink::KHAKI, Ink::CLAY, Ink::ASH],
        soil: None,
    },
    Zone {
        rock: Ink::PINE,
        stones: [Ink::MOSS, Ink::MOSS, Ink::OLIVE, Ink::MOSS, Ink::TEAL],
        soil: Some(Ink::TEAL),
    },
    Zone {
        rock: Ink::INK,
        stones: [Ink::BLUE, Ink::BLUE, Ink::ICE, Ink::INDIGO, Ink::INDIGO],
        soil: Some(Ink::INDIGO),
    },
    Zone {
        rock: Ink::DUSK,
        stones: [Ink::WINE, Ink::WINE, Ink::WOOD, Ink::WOOD, Ink::CLAY],
        soil: Some(Ink::CLAY),
    },
];

/// How many floors a zone has.
const FLOORS: u32 = 10;

/// The zone of a floor, counted from 1. After the last one the first comes again.
pub fn zone(floor: u32) -> &'static Zone {
    let nth = floor.saturating_sub(1) / FLOORS;
    &ZONES[nth as usize % ZONES.len()]
}

/// Digs the tunnels: the rock, and walls of double lines that join where they meet. Their stone
/// changes every few cells.
pub fn tunnel(grid: &mut Grid, map: &Map, zone: &Zone, seed: i64) {
    for (x, y) in map.cells(Letter::Rock) {
        grid.put(x, y, ROCK, zone.rock, Ink::BLACK);
    }
    let is_wall = |x, y| map.at(x, y) == Letter::Wall;
    for (x, y) in map.cells(Letter::Wall) {
        let (above, below) = (is_wall(x, y - 1), is_wall(x, y + 1));
        let glyph = match (above, below, is_wall(x - 1, y), is_wall(x + 1, y)) {
            (false, true, false, true) => '╔',
            (false, true, true, false) => '╗',
            (true, false, false, true) => '╚',
            (true, false, true, false) => '╝',
            (true, true, false, true) => '╠',
            (true, true, true, false) => '╣',
            (false, true, true, true) => '╦',
            (true, false, true, true) => '╩',
            (true, true, true, true) => '╬',
            (false, false, ..) => '═',
            (.., false, false) => '║',
        };
        let stone = pick(&zone.stones, chance(seed, 1, x / 3, y / 3));
        grid.put(x, y, glyph, stone, Ink::BLACK);
    }
}

/// Whether a cell shows the rock of the zone, and nothing over it. A floor may look the same: whoever asks
/// looks at the map too.
pub fn is_rock(grid: &Grid, x: i32, y: i32, zone: &Zone) -> bool {
    let mut rock = Grid::new();
    rock.put(x, y, ROCK, zone.rock, Ink::BLACK);
    grid.get(x, y) == rock.get(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;

    #[test]
    fn a_zone_has_ten_floors_and_after_the_last_the_first_comes_again() {
        for (floor, nth) in [
            (1, 0),
            (10, 0),
            (11, 1),
            (20, 1),
            (21, 2),
            (31, 3),
            (40, 3),
            (41, 0),
            (1_011, 1),
            (u32::MAX, 1),
        ] {
            assert_eq!(zone(floor), &ZONES[nth], "{floor}");
        }
    }

    #[test]
    fn tunnel_walls_join() {
        let walls = [
            "╔═╦═╗",
            "║∙║∙║",
            "╠═╬═╣",
            "║∙║∙║",
            "╚═╩═╝",
            "∙∙∙∙∙",
            "═∙∙∙║",
            "∙∙∙∙║",
        ];
        let letter = |c| if c == '∙' { '.' } else { '#' };
        let rows = walls.map(|row| row.chars().map(letter).collect());
        let mut grid = Grid::new();
        tunnel(&mut grid, &Map::new(&rows), zone(1), 1);
        for (y, row) in (1..).zip(walls) {
            for (x, glyph) in (1..).zip(row.chars()).filter(|&(_, glyph)| glyph != '∙') {
                let ink = grid.get(x, y).unwrap().ink;
                assert_eq!(grid.get(x, y), cell(glyph, ink, Ink::BLACK), "{x}, {y}");
            }
        }
        // A map has rock where its rows say nothing.
        assert_eq!(grid.get(6, 1), cell('▒', Ink::ASH, Ink::BLACK));
        assert_eq!(grid.get(2, 2), Grid::new().get(2, 2));
    }

    #[test]
    fn the_stone_of_a_tunnel_changes_every_few_cells() {
        let map = Map::new(&vec![vec!['#'; 14]; 14]);
        let mut inks = Vec::new();
        for seed in 0..100 {
            let mut grid = Grid::new();
            tunnel(&mut grid, &map, zone(1), seed);
            let ink = |x, y| grid.get(x, y).unwrap().ink;
            assert!((3..=5).all(|x| (6..=8).all(|y| ink(x, y) == ink(3, 6))));
            inks.push(ink(3, 6));
        }
        for (stone, share) in [
            (Ink::STONE, 25..=55),
            (Ink::KHAKI, 8..=32),
            (Ink::CLAY, 8..=32),
            (Ink::ASH, 8..=32),
        ] {
            let count = inks.iter().filter(|&&ink| ink == stone).count();
            assert!(share.contains(&count), "{count} of 100 are {stone:?}");
        }
    }
}
