//! The 24 colours of DUNGEON.mode, each with a name and the letter that stands for it.

/// One colour of the palette, kept as its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ink(u8);

const RGB: [[u8; 3]; 24] = [
    [0, 0, 0],
    [0, 43, 36],
    [24, 30, 42],
    [84, 106, 0],
    [25, 17, 74],
    [47, 42, 76],
    [68, 63, 65],
    [8, 66, 72],
    [40, 84, 72],
    [82, 82, 76],
    [115, 97, 80],
    [119, 120, 91],
    [94, 82, 107],
    [130, 91, 49],
    [181, 59, 89],
    [255, 87, 119],
    [255, 185, 21],
    [255, 224, 119],
    [67, 62, 166],
    [71, 114, 191],
    [150, 102, 238],
    [87, 176, 103],
    [153, 215, 229],
    [255, 249, 228],
];

/// Name and letter of every ink, in the palette's order.
pub const NAMES: [(&str, char); 24] = [
    ("black", 'k'),
    ("pine", 'p'),
    ("navy", 'n'),
    ("olive", 'o'),
    ("ink", 'i'),
    ("dusk", 'd'),
    ("ash", 'a'),
    ("teal", 't'),
    ("moss", 'm'),
    ("stone", 's'),
    ("clay", 'c'),
    ("khaki", 'h'),
    ("mauve", 'u'),
    ("wood", 'w'),
    ("wine", 'r'),
    ("pink", 'P'),
    ("gold", 'g'),
    ("cream", 'y'),
    ("indigo", 'I'),
    ("blue", 'b'),
    ("violet", 'v'),
    ("green", 'G'),
    ("ice", 'e'),
    ("white", 'W'),
];

impl Ink {
    pub const BLACK: Ink = Ink(0);
    pub const PINE: Ink = Ink(1);
    pub const NAVY: Ink = Ink(2);
    pub const OLIVE: Ink = Ink(3);
    pub const INK: Ink = Ink(4);
    pub const DUSK: Ink = Ink(5);
    pub const ASH: Ink = Ink(6);
    pub const TEAL: Ink = Ink(7);
    pub const MOSS: Ink = Ink(8);
    pub const STONE: Ink = Ink(9);
    pub const CLAY: Ink = Ink(10);
    pub const KHAKI: Ink = Ink(11);
    pub const MAUVE: Ink = Ink(12);
    pub const WOOD: Ink = Ink(13);
    pub const WINE: Ink = Ink(14);
    pub const PINK: Ink = Ink(15);
    pub const GOLD: Ink = Ink(16);
    pub const CREAM: Ink = Ink(17);
    pub const INDIGO: Ink = Ink(18);
    pub const BLUE: Ink = Ink(19);
    pub const VIOLET: Ink = Ink(20);
    pub const GREEN: Ink = Ink(21);
    pub const ICE: Ink = Ink(22);
    pub const WHITE: Ink = Ink(23);

    pub fn named(name: &str) -> Option<Ink> {
        Self::find(|n| n.0 == name)
    }

    pub fn letter(letter: char) -> Option<Ink> {
        Self::find(|n| n.1 == letter)
    }

    fn find(wanted: impl Fn(&(&str, char)) -> bool) -> Option<Ink> {
        NAMES.iter().position(wanted).map(|at| Ink(at as u8))
    }

    pub fn rgb(self) -> [u8; 3] {
        RGB[usize::from(self.0)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn inks_have_one_name_and_one_letter() {
        assert_eq!(Ink::named("khaki").unwrap().rgb(), [119, 120, 91]);
        assert_eq!(Ink::letter('P'), Ink::named("pink"));
        assert_eq!(NAMES.iter().map(|n| n.1).collect::<BTreeSet<_>>().len(), 24);
    }
}
