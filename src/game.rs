//! One screen after another, as in a video game that plays itself.

use crate::grid::Grid;
use crate::paint;

/// How much of a screen is in the dark in its first moments, and in its last ones from the end back.
const FIRST: [f64; 2] = [0.65, 0.3];
const LAST: [f64; 2] = [0.75, 0.4];

/// Joins screens, each as its moments, to be shown in their order. Each one goes back into the dark and
/// the next comes out of it, the first again after the last. That one begins whole: whoever turns
/// animations off sees nothing else.
pub fn join(screens: impl Iterator<Item = Vec<Grid>>) -> Vec<Vec<Grid>> {
    let joined = screens.zip(0..).map(|(mut screen, nth)| {
        if nth > 0 {
            for (grid, share) in screen.iter_mut().zip(FIRST) {
                paint::dark(grid, nth, share);
            }
        }
        for (grid, share) in screen.iter_mut().skip(1).rev().zip(LAST) {
            paint::dark(grid, nth, share);
        }
        screen
    });
    joined.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::SIDE;
    use crate::palette::Ink;

    /// Screens full of floor, as long as told. On the frame each moment has its number, counted
    /// through all of them.
    fn screens(lengths: &[usize]) -> impl Iterator<Item = Vec<Grid>> {
        let mut number = 0;
        lengths.iter().map(move |&length| {
            let moments = (number..number + length).map(|number| {
                let mut grid = Grid::new();
                for y in 0..SIDE {
                    grid.say(0, y, &"▒".repeat(16), Ink::NAVY, Ink::BLACK);
                }
                grid.say(0, 0, &format!("{number:>16}"), Ink::CREAM, Ink::BLACK);
                grid
            });
            number += length;
            moments.collect()
        })
    }

    /// How many cells of each moment are in the dark.
    fn dark(moments: &[Grid]) -> Vec<usize> {
        let cells = (1..15).flat_map(|x| (1..15).map(move |y| (x, y)));
        let is_dark = |grid: &Grid, (x, y)| grid.get(x, y) == Grid::new().get(x, y);
        let count = |grid| cells.clone().filter(|&cell| is_dark(grid, cell)).count();
        moments.iter().map(count).collect()
    }

    #[test]
    fn nothing_is_skipped_or_repeated_at_a_join() {
        // The screens of a list of one's own may be as short as a moment.
        let lengths = [5, 1, 4, 2, 30, 3];
        let game = join(screens(&lengths)).concat();
        let whole: Vec<Grid> = screens(&lengths).flatten().collect();
        assert_eq!(game.len(), 45);
        for (now, whole) in game.iter().zip(&whole) {
            let frame = (0..SIDE).flat_map(|at| [(at, 0), (at, 15), (0, at), (15, at)]);
            for (x, y) in frame {
                assert_eq!(now.get(x, y), whole.get(x, y));
            }
        }
    }

    #[test]
    fn a_screen_goes_into_the_dark_and_the_next_comes_out_of_it() {
        let dark = dark(&join(screens(&[10, 10, 10])).concat());
        let is_lit = |&t: &usize| dark[t] == 0;
        let lit: Vec<usize> = (0..30).filter(is_lit).collect();
        // Two moments at each side of a join, and two before the start comes again.
        assert_eq!(lit, Vec::from_iter((0..8).chain(12..18).chain(22..28)));
        for join in [10, 20] {
            assert!(dark[join - 2] < dark[join - 1] && dark[join] > dark[join + 1]);
        }
        assert!(dark[28] < dark[29]);
    }

    #[test]
    fn the_first_picture_is_whole_however_short_its_screen() {
        for lengths in [&[40, 40][..], &[1, 40], &[2, 1], &[1]] {
            assert_eq!(dark(&join(screens(lengths))[0])[0], 0, "{lengths:?}");
        }
    }
}
