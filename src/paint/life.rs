use crate::palette::Ink;
use std::ops::Range;

/// How many moments pass from one blink of an eye to the next.
const OPEN: usize = 48;

/// When it is closed. Not at the start, as the first picture may be the only one that is seen.
const CLOSED: Range<usize> = 30..33;

/// The ink of a flame at a moment: it trembles towards gold.
pub fn flame(ink: Ink, t: usize) -> Ink {
    if t / 3 % 2 == 0 { Ink::GOLD } else { ink }
}

/// The ink of a picture that goes through `inks`, each as long as a flame keeps its own; none when
/// there are none.
pub fn flicker(inks: &[Ink], t: usize) -> Option<Ink> {
    inks.get(t / 3 % inks.len().max(1)).copied()
}

/// How a glyph of a picture, a text or a foe looks at a moment. Flames tremble and eyes close now
/// and then; anything else stands still.
pub fn alive(glyph: char, ink: Ink, t: usize) -> (char, Ink) {
    match glyph {
        '⟁' => (glyph, flame(ink, t)),
        '◉' if CLOSED.contains(&(t % OPEN)) => ('─', ink),
        _ => (glyph, ink),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::LOOP;

    #[test]
    fn eyes_close_now_and_then() {
        let closed = |t: &usize| alive('◉', Ink::PINK, *t) == ('─', Ink::PINK);
        let closed: Vec<_> = (0..LOOP).filter(closed).collect();
        assert_eq!(closed, [30, 31, 32, 78, 79, 80]);
        assert_eq!(alive('◉', Ink::PINK, 0), ('◉', Ink::PINK));
    }

    #[test]
    fn only_a_flame_trembles() {
        let mut inks: Vec<_> = (0..LOOP).map(|t| alive('⟁', Ink::WINE, t).1).collect();
        inks.dedup();
        assert_eq!(inks.len(), LOOP / 3);
        assert_eq!(inks[..3], [Ink::GOLD, Ink::WINE, Ink::GOLD]);
        assert!((0..LOOP).all(|t| alive('♣', Ink::WINE, t) == ('♣', Ink::WINE)));
    }
}
