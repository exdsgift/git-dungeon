use crate::font;
use crate::grid::Grid;
use crate::palette::Ink;

/// The feet of a creature: at rest, and the other way.
const FEET: [char; 2] = ['ˆ', '¨'];

/// Draws a creature: one glyph, and its feet in the cell below. `step` puts them the other way.
pub fn creature(grid: &mut Grid, x: i32, y: i32, glyph: char, ink: Ink, step: bool) {
    grid.put(x, y, glyph, ink, Ink::BLACK);
    grid.put(x, y + 1, FEET[usize::from(step)], ink, Ink::BLACK);
}

/// Whether a cell holds the feet of a creature.
pub fn feet(grid: &Grid, x: i32, y: i32) -> bool {
    let is = |c| font::shape(c).map(|shape| shape.index) == grid.get(x, y).map(|cell| cell.glyph);
    FEET.into_iter().any(is)
}

/// The floor a creature in this cell takes away: its own cell, the one of its feet, and the one to
/// their right, which is its shadow.
pub fn shadow(x: i32, y: i32) -> [(i32, i32); 3] {
    [(x, y), (x, y + 1), (x + 1, y + 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;
    use crate::paint::{Cells, floor};

    #[test]
    fn a_creature_casts_its_shadow() {
        let mut cells: Cells = (3..=8).flat_map(|x| (3..=8).map(move |y| (x, y))).collect();
        for cell in shadow(5, 5) {
            assert!(cells.remove(&cell));
        }
        assert_eq!(cells.len(), 33);
        let mut grid = Grid::new();
        floor(&mut grid, &cells, Ink::NAVY);
        assert_eq!(grid.get(6, 6), Grid::new().get(6, 6));
        // The floor to its right frays round the head and the shadow.
        assert_eq!(grid.get(6, 5), cell('▜', Ink::NAVY, Ink::BLACK));
        creature(&mut grid, 5, 5, '⚇', Ink::GREEN, false);
        assert_eq!(grid.get(5, 5), cell('⚇', Ink::GREEN, Ink::BLACK));
        assert_eq!(grid.get(5, 6), cell('ˆ', Ink::GREEN, Ink::BLACK));
        creature(&mut grid, 5, 5, '⚇', Ink::GREEN, true);
        assert_eq!(grid.get(5, 6), cell('¨', Ink::GREEN, Ink::BLACK));
    }
}
