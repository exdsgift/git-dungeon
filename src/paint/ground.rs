use super::chance;
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::{Letter, Map};

/// Draws what one walks on outside: sparse dots, a stone here and there but not on a path, and the
/// boards of bridges and doors.
pub fn ground(grid: &mut Grid, map: &Map, ink: Ink, seed: i64) {
    let outside = [(Letter::Ground, '🝚'), (Letter::Path, ' ')];
    for (letter, stone) in outside {
        for (x, y) in map.cells(letter) {
            let glyph = match chance(seed, 0, x, y) {
                ..0.60 => '∙',
                ..0.66 => '∘',
                ..0.70 => stone,
                _ => ' ',
            };
            grid.put(x, y, glyph, ink, Ink::BLACK);
        }
    }
    for letter in [Letter::Plank, Letter::Door] {
        for (x, y) in map.cells(letter) {
            grid.put(x, y, '▤', Ink::WOOD, Ink::BLACK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::{cell, shipped};

    #[test]
    fn a_path_has_no_stones() {
        let map = shipped("tower").map;
        let stone = cell('🝚', Ink::NAVY, Ink::BLACK);
        let mut stones = 0;
        for seed in 0..100 {
            let mut grid = Grid::new();
            ground(&mut grid, &map, Ink::NAVY, seed);
            let is_stone = |&(x, y): &(i32, i32)| grid.get(x, y) == stone;
            assert!(!map.cells(Letter::Path).iter().any(is_stone));
            stones += map
                .cells(Letter::Ground)
                .iter()
                .filter(|c| is_stone(c))
                .count();
        }
        assert!(stones > 0);
    }

    #[test]
    fn bridges_and_doors_are_made_of_boards() {
        let map = shipped("tower").map;
        let mut grid = Grid::new();
        ground(&mut grid, &map, Ink::NAVY, 5);
        for (x, y) in [(7, 5), (7, 11), (7, 12)] {
            assert_eq!(grid.get(x, y), cell('▤', Ink::WOOD, Ink::BLACK));
        }
    }
}
