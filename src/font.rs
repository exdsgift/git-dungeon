//! The 256 glyphs of DUNGEON.mode and the characters that name them.

/// How a character is drawn: a glyph of the font, perhaps with its two colours exchanged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub index: u8,
    pub swapped: bool,
}

/// The character of each glyph, 16 rows of 16.
const NAMES: &str = include_str!("../assets/font/dungeon-mode.txt");
const BITMAP: &[u8; 2048] = include_bytes!("../assets/font/dungeon-mode.bin");

pub fn shape(c: char) -> Option<Shape> {
    // Shapes the font names otherwise or has only the other way round.
    let (index, swapped) = match c {
        '◢' => (0x88, false),
        '◣' => (0x89, false),
        '◤' => (0x88, true),
        '◥' => (0x89, true),
        '▀' => (0xA0, true),
        '▌' => (0xA1, true),
        _ => {
            let at = NAMES.lines().flat_map(str::chars).position(|n| n == c)?;
            (u8::try_from(at).ok()?, false)
        }
    };
    Some(Shape { index, swapped })
}

/// The eight rows of a glyph, top first, the high bit on the left.
pub fn rows(index: u8) -> [u8; 8] {
    std::array::from_fn(|y| BITMAP[usize::from(index) * 8 + y])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_are_found_by_their_character() {
        assert_eq!(shape('A').unwrap().index, 0x41);
        assert_eq!(shape('⚇').unwrap().index, 0xDC);
        assert_eq!(shape('◉').unwrap().index, 0xBE);
        assert!(shape('漢').is_none());
    }

    #[test]
    fn four_shapes_are_others_with_their_colours_swapped() {
        // ◢ 0x88, ◣ 0x89 as they are; ◤ is ◢, ◥ is ◣, ▀ is ▄ (0xA0), ▌ is ▐ (0xA1), swapped
        for (c, index, swapped) in [
            ('◢', 0x88, false),
            ('◣', 0x89, false),
            ('◤', 0x88, true),
            ('◥', 0x89, true),
            ('▀', 0xA0, true),
            ('▌', 0xA1, true),
        ] {
            assert_eq!(shape(c), Some(Shape { index, swapped }));
        }
    }

    #[test]
    fn the_high_bit_of_a_row_is_its_left_pixel() {
        assert_eq!(rows(shape('▐').unwrap().index), [0x0F; 8]);
    }
}
