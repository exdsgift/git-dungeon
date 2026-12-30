use super::Cells;
use crate::grid::Grid;
use crate::palette::Ink;

/// Hatches the floor. It frays into the black where it ends, and that is the shadow of whatever
/// ends it.
pub fn floor(grid: &mut Grid, cells: &Cells, ink: Ink) {
    let there = |x, y| cells.contains(&(x, y));
    for &(x, y) in cells {
        let (above, below) = (there(x, y - 1), there(x, y + 1));
        let glyph = match (above, below, there(x - 1, y), there(x + 1, y)) {
            (true, true, true, true) => '▒',
            (true, false, true, false) => '▛',
            (true, false, false, true) => '▜',
            (false, true, true, false) => '▙',
            (false, true, false, true) => '▟',
            (true, true, true, false) => '🮌',
            (true, true, false, true) => '🮍',
            (true, ..) => '🮎',
            (false, true, ..) => '🮏',
            (false, false, ..) => '🮌',
        };
        grid.put(x, y, glyph, ink, Ink::BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;

    #[test]
    fn a_floor_frays_where_it_ends() {
        // Which of the cells above, below, left and right are floor too, and what that draws.
        for (above, below, left, right, glyph) in [
            (1, 1, 1, 1, '▒'),
            (1, 0, 1, 0, '▛'),
            (1, 0, 0, 1, '▜'),
            (1, 0, 1, 1, '🮎'),
            (0, 1, 1, 1, '🮏'),
            (0, 1, 1, 0, '▙'),
            (0, 1, 0, 1, '▟'),
            (1, 1, 1, 0, '🮌'),
            (1, 1, 0, 1, '🮍'),
            // Passages one cell wide, and what is left between two shadows.
            (1, 1, 0, 0, '🮎'),
            (1, 0, 0, 0, '🮎'),
            (0, 1, 0, 0, '🮏'),
            (0, 0, 1, 1, '🮌'),
            (0, 0, 0, 0, '🮌'),
        ] {
            let around = [
                ((5, 4), above),
                ((5, 6), below),
                ((4, 5), left),
                ((6, 5), right),
            ];
            let around = around.into_iter().filter(|&(_, there)| there == 1);
            let mut cells: Cells = around.map(|(cell, _)| cell).collect();
            cells.insert((5, 5));
            let mut grid = Grid::new();
            floor(&mut grid, &cells, Ink::NAVY);
            assert_eq!(
                grid.get(5, 5),
                cell(glyph, Ink::NAVY, Ink::BLACK),
                "{glyph}"
            );
        }
    }
}
