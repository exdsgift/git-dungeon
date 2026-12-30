use super::LOOP;
use super::life::flame;
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::Thing;

/// Draws a thing. A flame trembles by itself, and fast; anything else changes only if its file says
/// so.
pub fn thing(grid: &mut Grid, x: i32, y: i32, thing: &Thing, t: usize) {
    let inks = &thing.flicker;
    let is_flame = thing.glyph == '⟁';
    let ink = if !inks.is_empty() {
        // An ink lasts about this many moments, and the loop holds whole rounds of them.
        let lasts = if is_flame { 3 } else { 8 };
        let changes = inks.len() * (LOOP / lasts / inks.len()).max(1);
        // Counting from the cell, a row of things does not change all at once.
        inks[((x + y) as usize + t * changes / LOOP) % inks.len()]
    } else if is_flame {
        flame(thing.ink, t)
    } else {
        thing.ink
    };
    grid.put(x, y, thing.glyph, ink, Ink::BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::NAMES;
    use std::collections::BTreeSet;

    /// The ink a thing has in a cell at a moment.
    fn ink(glyph: char, flicker: &[Ink], x: i32, t: usize) -> Ink {
        let one = Thing {
            glyph,
            ink: Ink::CREAM,
            flicker: flicker.to_vec(),
        };
        let mut grid = Grid::new();
        thing(&mut grid, x, 5, &one, t);
        grid.get(x, 5).unwrap().ink
    }

    #[test]
    fn a_flame_trembles_and_a_chest_does_not() {
        let mut flame: Vec<Ink> = (0..LOOP).map(|t| ink('⟁', &[], 5, t)).collect();
        flame.dedup();
        assert_eq!(flame[..3], [Ink::GOLD, Ink::CREAM, Ink::GOLD]);
        assert!((0..LOOP).all(|t| ink('⧇', &[], 5, t) == Ink::CREAM));
    }

    #[test]
    fn a_flame_goes_through_its_own_inks_as_fast() {
        let fire = [Ink::CREAM, Ink::GOLD, Ink::CREAM, Ink::PINK];
        let mut inks: Vec<Ink> = (0..LOOP).map(|t| ink('⟁', &fire, 5, t)).collect();
        assert!((0..LOOP).all(|t| inks[t] == inks[t / 3 * 3]));
        inks.dedup();
        assert_eq!(inks.len(), LOOP / 3);
    }

    #[test]
    fn things_side_by_side_change_in_turn() {
        let gate = [Ink::VIOLET, Ink::INDIGO, Ink::VIOLET];
        for t in 0..LOOP {
            let dark = (6..=8).filter(|&x| ink('∿', &gate, x, t) == Ink::INDIGO);
            assert_eq!(dark.count(), 1, "{t}");
        }
    }

    #[test]
    fn any_number_of_inks_comes_back_to_the_first() {
        let inks: Vec<Ink> = NAMES.iter().filter_map(|n| Ink::named(n.0)).collect();
        for count in 1..=inks.len() {
            for t in 0..LOOP {
                let some = &inks[..count];
                assert_eq!(ink('∿', some, 5, t), ink('∿', some, 5, t + LOOP));
            }
            let seen: BTreeSet<Ink> = (0..LOOP).map(|t| ink('∿', &inks[..count], 5, t)).collect();
            assert_eq!(seen.len(), count);
        }
    }
}
