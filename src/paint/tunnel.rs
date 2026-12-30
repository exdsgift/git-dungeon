use super::{chance, pick};
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::{Letter, Map};

/// Digs the tunnels: the rock, and walls of double lines that join where they meet. Their stone
/// changes every few cells.
pub fn tunnel(grid: &mut Grid, map: &Map, seed: i64) {
    for (x, y) in map.cells(Letter::Rock) {
        grid.put(x, y, '▒', Ink::ASH, Ink::BLACK);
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
        let stones = [Ink::STONE, Ink::STONE, Ink::KHAKI, Ink::CLAY, Ink::ASH];
        let stone = pick(&stones, chance(seed, 1, x / 3, y / 3));
        grid.put(x, y, glyph, stone, Ink::BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;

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
        tunnel(&mut grid, &Map::new(&rows), 1);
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
            tunnel(&mut grid, &map, seed);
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
