use super::{Cells, chance, pick};
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::{Letter, Map};

/// Builds the walls. `inks` are their top, their front in the shade, and the shadow they cast on
/// the floor below them.
pub fn wall(grid: &mut Grid, map: &Map, inks: [Ink; 3], seed: i64) {
    let [top, front, shade] = inks;
    let is_wall = |x, y| map.at(x, y) == Letter::Wall;
    for (x, y) in map.cells(Letter::Wall) {
        let is_edge = !is_wall(x, y - 1);
        let wear = chance(seed, 0, x, y);
        let (glyph, ink, ground) = if !is_wall(x, y + 1) {
            ('▄', front, top)
        } else if is_edge && !is_wall(x - 1, y) {
            ('◢', top, Ink::BLACK)
        } else if is_edge && !is_wall(x + 1, y) {
            ('◣', top, Ink::BLACK)
        } else if wear < 0.13 {
            (pick(&['🝙', '🝚'], wear / 0.13), front, top)
        } else if wear < 0.28 {
            let crack = pick(&['└', '┐', '┤', '│'], (wear - 0.13) / 0.15);
            (crack, front, top)
        } else {
            ('█', top, Ink::BLACK)
        };
        grid.put(x, y, glyph, ink, ground);
    }
    for (x, y) in shaded(map) {
        if chance(seed, 1, x, y) < 0.6 {
            grid.put(x, y, '▄', Ink::BLACK, shade);
        } else {
            grid.put(x, y, '🮎', shade, Ink::BLACK);
        }
    }
}

/// The floor in the shadow of the wall or the door above it.
pub fn shaded(map: &Map) -> Cells {
    let below = |&(x, y): &(i32, i32)| matches!(map.at(x, y - 1), Letter::Wall | Letter::Door);
    map.cells(Letter::Floor).into_iter().filter(below).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::{cell, shipped};

    const INKS: [Ink; 3] = [Ink::CLAY, Ink::WOOD, Ink::ASH];

    fn draw(seed: i64) -> Grid {
        let mut grid = Grid::new();
        wall(&mut grid, &shipped("tower").map, INKS, seed);
        grid
    }

    #[test]
    fn a_wall_is_lit_on_top_and_dark_in_front() {
        let grid = draw(5);
        for (x, y, expected) in [
            (5, 4, cell('◢', Ink::CLAY, Ink::BLACK)),
            (9, 4, cell('◣', Ink::CLAY, Ink::BLACK)),
            // Above the door, beside it, and at the foot of the tower.
            (7, 4, cell('▄', Ink::WOOD, Ink::CLAY)),
            (6, 5, cell('▄', Ink::WOOD, Ink::CLAY)),
            (5, 8, cell('▄', Ink::WOOD, Ink::CLAY)),
            (9, 8, cell('▄', Ink::WOOD, Ink::CLAY)),
        ] {
            assert_eq!(grid.get(x, y), expected, "{x}, {y}");
        }
    }

    #[test]
    fn a_wall_shades_the_floor_below_it() {
        let map = shipped("tower").map;
        assert_eq!(shaded(&map), Cells::from([(6, 6), (7, 6), (8, 6)]));
        let grid = draw(5);
        let shades = [
            cell('▄', Ink::BLACK, Ink::ASH),
            cell('🮎', Ink::ASH, Ink::BLACK),
        ];
        for x in 6..=8 {
            assert!(shades.contains(&grid.get(x, 6)));
        }
    }

    #[test]
    fn a_wall_is_worn_here_and_there() {
        // The four cells of the tower with a wall below and no corner to them.
        let whole = cell('█', Ink::CLAY, Ink::BLACK);
        let sides = [(5, 6), (9, 6), (5, 7), (9, 7)];
        let is_worn = |seed| {
            let grid = draw(seed);
            sides.map(|(x, y)| usize::from(grid.get(x, y) != whole))
        };
        let worn: usize = (0..100).flat_map(is_worn).sum();
        assert!((60..=160).contains(&worn), "{worn} of 400");
    }
}
