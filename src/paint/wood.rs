use super::{Cells, chance, pick};
use crate::grid::Grid;
use crate::palette::Ink;

/// Grows a wood in `inks`, one or more: trees of two kinds, low plants, and black between them.
pub fn wood(grid: &mut Grid, cells: &Cells, seed: i64, inks: &[Ink]) {
    for &(x, y) in cells {
        // One number gives both the kind and the ink of a tree, so each kind has inks of its own.
        let look = chance(seed, 1, x, y);
        let (glyph, ink) = match chance(seed, 0, x, y) {
            ..0.34 => ('∙', Ink::NAVY),
            ..0.80 => (if look < 0.45 { '♣' } else { '♠' }, pick(inks, look)),
            ..0.92 => {
                let ink = [Ink::OLIVE, Ink::MOSS, Ink::DUSK, Ink::INK];
                let ink = pick(&ink, chance(seed, 2, x, y));
                (pick(&['≈', '"', '~'], look), ink)
            }
            ..0.97 => ('∘', Ink::NAVY),
            _ => ('%', Ink::INDIGO),
        };
        grid.put(x, y, glyph, ink, Ink::BLACK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_grows_the_same_wood() {
        let cells: Cells = (1..=14)
            .flat_map(|x| (1..=14).map(move |y| (x, y)))
            .collect();
        let grow = |seed| {
            let mut grid = Grid::new();
            wood(&mut grid, &cells, seed, &[Ink::MOSS, Ink::OLIVE, Ink::INK]);
            grid
        };
        assert!(grow(5) == grow(5));
        assert!(grow(5) != grow(6));
    }
}
