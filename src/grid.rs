//! The screen: 16 by 16 cells, each one glyph of the font in two colours.

use crate::font;
use crate::palette::Ink;
use std::ops::RangeInclusive;

/// Cells along each side of the screen.
pub const SIDE: i32 = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub glyph: u8,
    pub ink: Ink,
    pub ground: Ink,
}

/// What the screen shows at one moment. Outside this crate it is only something to encode.
#[derive(Clone, PartialEq)]
pub struct Grid {
    cells: Vec<Cell>,
}

impl Grid {
    /// A black screen.
    pub(crate) fn new() -> Grid {
        let blank = Cell {
            glyph: 0,
            ink: Ink::BLACK,
            ground: Ink::BLACK,
        };
        Grid {
            cells: vec![blank; (SIDE * SIDE) as usize],
        }
    }

    pub(crate) fn get(&self, x: i32, y: i32) -> Option<Cell> {
        Self::at(x, y).map(|at| self.cells[at])
    }

    /// Draws `c` in one cell. Outside the screen nothing happens; a character the font
    /// lacks becomes a question mark.
    pub(crate) fn put(&mut self, x: i32, y: i32, c: char, ink: Ink, ground: Ink) {
        let Some(at) = Self::at(x, y) else { return };
        let shape = font::shape(c)
            .or_else(|| font::shape('?'))
            .expect("the font has a question mark");
        let (ink, ground) = if shape.swapped {
            (ground, ink)
        } else {
            (ink, ground)
        };
        self.cells[at] = Cell {
            glyph: shape.index,
            ink,
            ground,
        };
    }

    /// Changes the two colours of a cell, each by itself.
    pub(crate) fn dye(&mut self, x: i32, y: i32, into: impl Fn(Ink) -> Ink) {
        if let Some(at) = Self::at(x, y) {
            let cell = &mut self.cells[at];
            (cell.ink, cell.ground) = (into(cell.ink), into(cell.ground));
        }
    }

    /// Writes `text` rightwards from a cell, one character a cell.
    pub(crate) fn say(&mut self, x: i32, y: i32, text: &str, ink: Ink, ground: Ink) {
        for (x, c) in (x..).zip(letters(text)) {
            self.put(x, y, c, ink, ground);
        }
    }

    /// The screen as 128 by 128 pixels, row by row.
    pub(crate) fn pixels(&self) -> Vec<Ink> {
        let side = SIDE as usize;
        let mut pixels = vec![Ink::BLACK; side * side * 64];
        for (at, cell) in self.cells.iter().enumerate() {
            let (left, top) = (at % side * 8, at / side * 8);
            for (y, row) in font::rows(cell.glyph).into_iter().enumerate() {
                for x in 0..8 {
                    let ink = if row & (0x80 >> x) != 0 {
                        cell.ink
                    } else {
                        cell.ground
                    };
                    pixels[(top + y) * side * 8 + left + x] = ink;
                }
            }
        }
        pixels
    }

    fn at(x: i32, y: i32) -> Option<usize> {
        let inside = (0..SIDE).contains(&x) && (0..SIDE).contains(&y);
        inside.then(|| (y * SIDE + x) as usize)
    }
}

/// The columns that a text with its place in a cell may take: inside the frame it leaves the frame
/// alone, and on the frame it has the whole screen.
pub fn columns(x: i32, y: i32) -> RangeInclusive<i32> {
    let inside = 1..=SIDE - 2;
    if inside.contains(&x) && inside.contains(&y) {
        inside
    } else {
        0..=SIDE - 1
    }
}

/// Where a text of `width` cells with its place in column `x` starts: there, or half before it.
pub fn start(x: i32, width: i32, center: bool) -> i32 {
    if center { x - width / 2 } else { x }
}

/// The characters of a text that take a cell. U+FE0F only asks for an emoji look.
pub fn letters(text: &str) -> impl Iterator<Item = char> {
    text.chars().filter(|&c| c != '\u{fe0f}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::shape;

    #[test]
    fn a_swapped_shape_trades_ink_and_ground() {
        let mut g = Grid::new();
        g.put(1, 1, '▀', Ink::GOLD, Ink::BLACK);
        let px = g.pixels(); // the upper half of the cell is gold, the lower black
        assert_eq!((px[8 * 128 + 8], px[15 * 128 + 8]), (Ink::GOLD, Ink::BLACK));
    }

    #[test]
    fn what_falls_outside_is_left_out_and_unknown_letters_become_a_question_mark() {
        let mut g = Grid::new();
        g.say(14, 3, "a漢c", Ink::CREAM, Ink::BLACK);
        assert_eq!(g.get(15, 3).unwrap().glyph, shape('?').unwrap().index);
        assert!(g.get(16, 3).is_none());

        let before = g.clone();
        g.put(-1, 4, 'A', Ink::CREAM, Ink::BLACK);
        g.put(0, -1, 'A', Ink::CREAM, Ink::BLACK);
        g.put(0, 16, 'A', Ink::CREAM, Ink::BLACK);
        assert!(g == before);
        assert!(g.get(-1, 4).is_none());
    }

    #[test]
    fn an_emoji_variation_selector_takes_no_cell() {
        let mut g = Grid::new();
        g.say(0, 0, "⁉\u{fe0f}A", Ink::CREAM, Ink::BLACK);
        assert_eq!(g.get(1, 0).unwrap().glyph, 0x41);
    }
}
