use crate::grid::{Grid, SIDE};
use crate::palette::Ink;

/// Leaves in the dark a `share` of the cells inside the frame, from 0 to 1. With the same `seed` what
/// is dark at a share is dark at every larger one.
pub fn dark(grid: &mut Grid, seed: i64, share: f64) {
    for (x, y) in (1..SIDE - 1).flat_map(|y| (1..SIDE - 1).map(move |x| (x, y))) {
        // Feet go with their head, whose cell is the one above. The wood takes the draws from 0
        // to 2.
        let is_feet = super::feet(grid, x, y);
        if super::chance(seed, 3, x, y - i32::from(is_feet)) < share {
            grid.put(x, y, ' ', Ink::BLACK, Ink::BLACK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::cell;
    use crate::paint::{Cells, border, creature};

    /// A frame full of floor, with a creature in every other column.
    fn crowd() -> Grid {
        let mut grid = Grid::new();
        for y in 0..SIDE {
            grid.say(0, y, &"▒".repeat(16), Ink::NAVY, Ink::BLACK);
        }
        for (x, y) in (1..15).step_by(2).flat_map(|x| [(x, 2), (x, 7), (x, 14)]) {
            creature(&mut grid, x, y, '⚇', Ink::GREEN, x % 4 == 1);
        }
        border(&mut grid, (0, 0), (SIDE, SIDE), Ink::KHAKI);
        grid
    }

    /// The cells that a share leaves in the dark.
    fn gone(seed: i64, share: f64) -> Cells {
        let mut grid = crowd();
        dark(&mut grid, seed, share);
        let cells = (0..SIDE).flat_map(|x| (0..SIDE).map(move |y| (x, y)));
        let changed = cells.filter(|&(x, y)| grid.get(x, y) != crowd().get(x, y));
        let changed: Cells = changed.collect();
        let black = cell(' ', Ink::BLACK, Ink::BLACK);
        assert!(changed.iter().all(|&(x, y)| grid.get(x, y) == black));
        changed
    }

    #[test]
    fn about_a_share_of_the_cells_goes_dark_and_never_the_frame() {
        for seed in 0..9 {
            assert!(gone(seed, 0.0).is_empty());
            assert_eq!(gone(seed, 1.0).len(), 14 * 14);
            let mut before = Cells::new();
            for share in [0.3, 0.4, 0.65, 0.75] {
                let now = gone(seed, share);
                let found = now.len() as f64 / 196.0;
                assert!((found - share).abs() < 0.12, "{seed}: {found} for {share}");
                assert!(now.is_superset(&before));
                before = now;
            }
            assert!(
                before
                    .iter()
                    .all(|(x, y)| (1..15).contains(x) && (1..15).contains(y))
            );
        }
        assert_ne!(gone(1, 0.5), gone(2, 0.5));
    }

    #[test]
    fn heads_and_feet_leave_together() {
        let gone = gone(4, 0.5);
        let heads = (1..15).step_by(2).flat_map(|x| [(x, 2), (x, 7)]);
        let there: Cells = heads.clone().filter(|head| !gone.contains(head)).collect();
        assert!(!there.is_empty() && there.len() < heads.clone().count());
        for (x, y) in heads {
            assert_eq!(
                gone.contains(&(x, y)),
                gone.contains(&(x, y + 1)),
                "{x}, {y}"
            );
        }
    }
}
