//! What a fight looks like this time: the foe in its variant, the aura that a long streak gives it, and
//! the loot it leaves.

use crate::grid::{Cell, Grid};
use crate::paint::{self, Cells};
use crate::palette::Ink;
use crate::screen::{Art, Foe, Mark, Tint};
use crate::story::look::{COMMON, LEGENDARY, Loot, Manner, RARE, Trait, Variant};
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

/// The colours that a coat exchanges, each with its shadow and with another ink that counts as that shadow,
/// unless the foe has both. A coat moves them all so many places on, so that two different inks still are.
const COLOURS: [[Ink; 3]; 7] = [
    [Ink::PINK, Ink::WINE, Ink::WINE],
    [Ink::GOLD, Ink::WOOD, Ink::WOOD],
    [Ink::GREEN, Ink::OLIVE, Ink::MOSS],
    [Ink::ICE, Ink::STONE, Ink::TEAL],
    [Ink::VIOLET, Ink::MAUVE, Ink::MAUVE],
    [Ink::CREAM, Ink::KHAKI, Ink::CLAY],
    [Ink::BLUE, Ink::INDIGO, Ink::INDIGO],
];

/// The pieces of loot. The common ones are the colour of bone, the rare ones have those of gems, and the
/// legendary ones are of gold.
const COMMONS: [char; COMMON] = ['₲', '⚱', '⊶', '⩌', '⸙', '⩀', '⛼', '⊔'];
const RARES: [(char, Ink); RARE] = [
    ('⛨', Ink::ICE),
    ('†', Ink::GREEN),
    ('♦', Ink::PINK),
    ('☥', Ink::VIOLET),
    ('⛑', Ink::VIOLET),
    ('♣', Ink::GREEN),
    ('♠', Ink::ICE),
    ('♫', Ink::PINK),
];
const LEGENDS: [char; LEGENDARY] = ['♖', '⚷', '♥', '◉'];

/// The row above the altar, where foes stand, and the columns of the pieces there, round the star: the best
/// one is on the right.
const ALTAR: i32 = 9;
const PLACES: [i32; 3] = [10, 6, 8];

/// How many moments a piece falls, and how many the next one comes after.
const FALLS: usize = 2;
const APART: usize = 3;

/// Where an aura may be: as far on each side of the foe, within the pillars of the shipped arena and below its
/// ceiling.
const COLUMNS: RangeInclusive<i32> = 5..=11;
const CEILING: i32 = 4;

/// How many moments a gleam of the strongest aura lasts. Each makes the picture heavier, as all of it changes.
const GLEAM: usize = 10;

/// The inks of what stands in the dark of a room.
const DARK: [Ink; 7] = [
    Ink::BLACK,
    Ink::PINE,
    Ink::NAVY,
    Ink::INK,
    Ink::DUSK,
    Ink::ASH,
    Ink::STONE,
];

/// The foe in its variant. The trait it has more is part of its poses, one cell wider on each side and
/// one higher, so that it goes wherever the foe does.
pub fn dress(foe: &Foe, variant: Variant) -> Foe {
    let mut foe = foe.clone();
    // A name is never in a shadow, where it would be hard to read.
    foe.ink = colour(foe.ink).map_or(foe.ink, |at| moved(at, variant.coat)[0]);
    let worn: BTreeSet<Ink> = inks(&mut foe).map(|ink| *ink).collect();
    inks(&mut foe).for_each(|ink| *ink = recolour(*ink, variant.coat, &worn));
    for pose in &mut foe.poses {
        let more = grow(pose, variant.more, foe.ink);
        // What it brings into the room would hide it.
        for art in &mut foe.art {
            for (y, row) in (art.at.1..).zip(&mut art.rows) {
                let marks = (art.at.0..)
                    .zip(row)
                    .filter(|&(x, _)| more.contains(&(x, y)));
                marks.for_each(|(_, mark)| mark.glyph = ' ');
            }
        }
    }
    foe
}

/// All the inks of a foe and of what it brings, but for that of its name.
fn inks(foe: &mut Foe) -> impl Iterator<Item = &mut Ink> {
    let arts = foe.poses.iter_mut().chain(&mut foe.art);
    arts.flat_map(|art| {
        let marks = art.rows.iter_mut().flatten().flat_map(|mark| {
            let ink = match &mut mark.ink {
                Tint::Ink(ink) => Some(ink),
                Tint::Slot(_) => None,
            };
            ink.into_iter().chain([&mut mark.ground])
        });
        art.flicker.iter_mut().chain(marks)
    })
}

/// Which of the colours an ink is, or a shadow of. The darkest inks and white are none, and stay.
fn colour(ink: Ink) -> Option<usize> {
    COLOURS.iter().position(|inks| inks.contains(&ink))
}

/// The colour that takes the place of another in a coat.
fn moved(at: usize, coat: usize) -> [Ink; 3] {
    COLOURS[(at + coat + 1) % COLOURS.len()]
}

/// What an ink becomes in a coat, on a foe that has all of the `worn` ones.
fn recolour(ink: Ink, coat: usize, worn: &BTreeSet<Ink>) -> Ink {
    let Some(at) = colour(ink) else {
        return ink;
    };
    let ([light, shadow, _], to) = (COLOURS[at], moved(at, coat));
    match ink {
        _ if ink == light => to[0],
        // Next to the shadow it counts as, it stays as it is, not to become the same.
        _ if ink != shadow && worn.contains(&shadow) => ink,
        _ => to[1],
    }
}

/// Gives a pose what it has more, and tells in which cells of the screen that is.
fn grow(pose: &mut Art, more: Trait, own: Ink) -> Vec<(i32, i32)> {
    let mark = |glyph, ink, ground| Mark {
        glyph,
        ink: Tint::Ink(ink),
        ground,
        is_steady: true,
    };
    let nothing = mark(' ', Ink::BLACK, Ink::BLACK);
    let width = pose.size().0 + 2;
    for row in &mut pose.rows {
        row.insert(0, nothing.clone());
        row.resize(width, nothing.clone());
    }
    pose.rows.insert(0, vec![nothing; width]);

    // The rows with something in them, and where each begins and ends.
    let ends = pose.rows.iter().enumerate().filter_map(|(y, row)| {
        let left = row.iter().position(is_there)?;
        Some((y, left, row.iter().rposition(is_there)?))
    });
    let ends: Vec<(usize, usize, usize)> = ends.collect();
    let Some(&(top, left, right)) = ends.first() else {
        return Vec::new();
    };
    let low = ends[ends.len() - 1];
    // Above the middle of the head, or in a dip of it, and above one head where there are two.
    let above = |glyph, ink| {
        let columns = (left..=right).filter_map(|x| {
            let from =
                (top..=top + 1).find(|&y| pose.rows.get(y).is_some_and(|row| is_there(&row[x])));
            Some((x, from? - 1))
        });
        let middle = columns.min_by_key(|&(x, _)| x.abs_diff((width - 1) / 2));
        let one = |(x, y)| (x, y, mark(glyph, ink, Ink::BLACK));
        middle.map(one).into_iter().collect()
    };
    // One thing on each side of a row.
    let beside = |(y, left, right): (usize, usize, usize), one: (char, Ink), other: (char, Ink)| {
        vec![
            (left - 1, y, mark(one.0, one.1, Ink::BLACK)),
            (right + 1, y, mark(other.0, other.1, Ink::BLACK)),
        ]
    };
    let more = match more {
        Trait::Crown => above('♖', Ink::GOLD),
        // As every flame, it trembles.
        Trait::Flame => above('⟁', Ink::PINK),
        Trait::Horns => {
            let apart = usize::from(left == right);
            let horn = |glyph, x| (x, top - 1, mark(glyph, Ink::CREAM, Ink::BLACK));
            vec![horn('🭀', left - apart), horn('🭋', right + apart)]
        }
        Trait::Wings => {
            let row = ends.get(1).copied().unwrap_or(ends[0]);
            beside(row, ('◥', own), ('◤', own))
        }
        Trait::Arms => {
            let row = ends[ends.len().saturating_sub(2)];
            beside(row, ('†', Ink::ICE), ('⛨', Ink::BLUE))
        }
        Trait::Brood => beside(low, ('☠', own), ('☠', own)),
        Trait::Shadow => {
            let cells = ends
                .iter()
                .flat_map(|&(y, ..)| (1..width).map(move |x| (x, y)));
            let behind = cells.filter(|&(x, y)| !is_there(&pose.rows[y][x]));
            let behind = behind.filter(|&(x, y)| is_there(&pose.rows[y][x - 1]));
            let shade = |(x, y): (usize, usize)| {
                // In a shadow no eye blinks and no flame trembles.
                let glyph = match pose.rows[y][x - 1].glyph {
                    '◉' | '⟁' => '•',
                    glyph => glyph,
                };
                (x, y, mark(glyph, Ink::DUSK, Ink::BLACK))
            };
            behind.map(shade).collect()
        }
        Trait::Scar => {
            let cells = ends
                .iter()
                .flat_map(|&(y, ..)| (0..width).map(move |x| (x, y)));
            let cells = cells.filter(|&(x, y)| is_there(&pose.rows[y][x]));
            let is_eye = |x: usize, y: usize| ['◉', '•', '☠', '⚉'].contains(&pose.rows[y][x].glyph);
            // Across a full cell, the nearest to the middle of the top. One that changes its ink has none to
            // leave behind the scar.
            let full = cells.clone().filter_map(|(x, y)| match pose.rows[y][x] {
                Mark {
                    glyph: '█' | '▓' | '▒',
                    ink: Tint::Ink(ink),
                    ..
                } if pose.flicker.is_empty() => Some((x, y, ink)),
                _ => None,
            });
            let full = full.min_by_key(|&(x, y, _)| (y, x.abs_diff(width / 2)));
            // Else through the middle of the body, or beside a foe that is all eyes.
            let middle = (top + low.0).div_ceil(2);
            let body = cells.filter(|&(x, y)| !is_eye(x, y));
            let body = body.min_by_key(|&(x, y)| y.abs_diff(middle) + x.abs_diff(width / 2));
            let (x, y) = body.unwrap_or((left - 1, top));
            let (x, y, ground) = full.unwrap_or((x, y, Ink::BLACK));
            let is_light = [Ink::WHITE, Ink::CREAM, Ink::ICE].contains(&ground);
            let ink = if is_light { Ink::BLACK } else { Ink::WHITE };
            vec![(x, y, mark('/', ink, ground))]
        }
    };
    let corner = super::corner(pose);
    let cells = more.into_iter().map(|(x, y, mark)| {
        pose.rows[y][x] = mark;
        (corner.0 + x as i32, corner.1 + y as i32)
    });
    cells.collect()
}

fn is_there(mark: &Mark) -> bool {
    mark.glyph != ' '
}

/// How far a foe is from its place while a blow lands, `age` moments ago.
pub fn thrown(manner: Option<Manner>, age: usize) -> (i32, i32) {
    match (manner, age) {
        (Some(Manner::Leaps), _) => (0, -1),
        (Some(Manner::Reels), 0) => (-1, 0),
        (Some(Manner::Reels), _) => (1, 0),
        _ => (0, 0),
    }
}

/// What a foe throws at who strikes too weakly.
pub fn missile(manner: Option<Manner>) -> (char, Ink) {
    match manner {
        None => ('•', Ink::PINK),
        Some(Manner::Leaps) => ('▼', Ink::CREAM),
        Some(Manner::Reels) => ('≈', Ink::GREEN),
        Some(Manner::Flares) => ('⟁', Ink::GOLD),
        Some(Manner::Sheds) => ('✕', Ink::ICE),
    }
}

/// What flies off a foe at a blow that landed `age` moments ago.
pub fn sheds(grid: &mut Grid, (x, y): (i32, i32), ink: Ink, age: usize) {
    let far = age as i32 + 1;
    for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1), (-2, 0), (0, -2)] {
        let glyph = if age == 0 { '•' } else { '∙' };
        grid.put(
            x + dx * far,
            (y + dy * far).clamp(CEILING, ALTAR),
            glyph,
            ink,
            Ink::BLACK,
        );
    }
}

/// The gold of what shines, one gleam after the other.
fn shine(gleam: usize) -> Ink {
    [Ink::GOLD, Ink::CREAM][gleam % 2]
}

/// The aura of so much might round the cells of a foe: sparks that go up along it, and from the second on
/// rays, more and more of them. It covers what is dark in the room, and nothing that shines.
pub fn aura(grid: &mut Grid, foe: &Cells, might: usize, t: usize) {
    let across = || foe.iter().map(|&(x, _)| x);
    let (Some(left), Some(right)) = (across().min(), across().max()) else {
        return;
    };
    let top = foe.iter().map(|&(_, y)| y).min().unwrap_or(ALTAR);
    let shine = shine(t / GLEAM);
    let ink = [Ink::BLACK, Ink::WOOD, Ink::ICE, Ink::GOLD, shine][might];

    let mut light = |x, y, glyph| {
        // Of the largest foes the traits are where the rays would be.
        let is_foe = (left..=right).contains(&x) && y >= top;
        if is_foe || !COLUMNS.contains(&x) {
            return;
        }
        // A glyph may have its two colours exchanged.
        let is_dark = |cell: Cell| DARK.contains(&cell.ink) && DARK.contains(&cell.ground);
        if grid.get(x, y).is_some_and(is_dark) {
            grid.put(x, y, glyph, ink, Ink::BLACK);
        }
    };

    // Out of the foe, also of its gaps.
    let sides = (top - 1..=ALTAR).flat_map(|y| [(left - 1, y), (right + 1, y)]);
    let over = (left..=right).map(|x| (x, top - 1));
    for (x, y) in sides.chain(over) {
        let chance = paint::chance(9, 0, x, (y + t as i32 / 5) % 16);
        if chance < [0., 0.3, 0.35, 0.4, 0.6][might] {
            let spark = if chance < 0.15 { '•' } else { '∙' };
            light(x, y, spark);
        }
    }
    // A cell further, where there is room.
    let middle = (left + right) / 2;
    let left = (left - 2).max(*COLUMNS.start());
    let right = (right + 2).min(*COLUMNS.end());
    let high = (top - 2).max(CEILING);
    let half = (high + ALTAR) / 2;
    let rays = [
        (left, high, '╲'),
        (right, high, '╱'),
        (middle, high, '│'),
        (left, half, '─'),
        (right, half, '─'),
        (left, ALTAR, '╱'),
        (right, ALTAR, '╲'),
        (middle - 2, high, '╲'),
        (middle + 2, high, '╱'),
    ];
    for (x, y, ray) in rays.into_iter().take([0, 0, 2, 5, 9][might]) {
        light(x, y, ray);
    }
}

/// The box round the name of a foe of so much might: bronze, silver, gold, and gold that shines.
pub fn frame(grid: &mut Grid, might: usize, t: usize) {
    let shine = shine(t / GLEAM);
    let ink = [Ink::STONE, Ink::WOOD, Ink::ICE, Ink::GOLD, shine][might];
    paint::border(grid, (6, 1), (9, 3), ink);
    if might == 4 {
        for corner in [(6, 1), (14, 1), (6, 3), (14, 3)] {
            grid.put(corner.0, corner.1, '♦', ink, Ink::BLACK);
        }
    }
}

/// The loot on the altar, so many moments after its first piece. Each falls there and lands with a glint. Then
/// a common one just lies, a rare one lights the altar below it, and a legendary one has rays too.
pub fn loot(grid: &mut Grid, loot: &[Loot], after: usize) {
    for (nth, (&piece, x)) in loot.iter().zip(PLACES).enumerate() {
        let Some(age) = after.checked_sub(nth * APART) else {
            return;
        };
        let shine = shine(age / 4);
        let (glyph, ink) = match piece {
            Loot::Common(one) => (COMMONS[one], Ink::CREAM),
            Loot::Rare(one) => RARES[one],
            Loot::Legendary(one) => (LEGENDS[one], shine),
        };
        let Some(landed) = age.checked_sub(FALLS) else {
            grid.put(x, ALTAR - (FALLS - age) as i32, glyph, ink, Ink::BLACK);
            continue;
        };
        let glints = landed < 2;
        let now = if glints { Ink::WHITE } else { ink };
        grid.put(x, ALTAR, glyph, now, Ink::BLACK);
        if glints {
            for x in [x - 1, x + 1] {
                grid.put(x, ALTAR, ['✕', '∙'][landed], Ink::WHITE, Ink::BLACK);
            }
        }
        if !matches!(piece, Loot::Common(_)) {
            grid.put(x, ALTAR + 1, '─', now, Ink::BLACK);
        }
        if matches!(piece, Loot::Legendary(_)) && !glints {
            for (ray, x) in [('╲', x - 1), ('│', x), ('╱', x + 1)] {
                grid.put(x, ALTAR - 1, ray, ink, Ink::BLACK);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::font::shape;
    use crate::kinds::tests::{party, profile, says};
    use crate::kinds::{Scene, check};
    use crate::palette::NAMES;
    use crate::screen::Library;
    use crate::story::fight::tests::{TODAY, after};
    use crate::story::fight::{Chapter, Fight, fight};
    use crate::story::look::{COATS, Look};
    use std::sync::LazyLock;

    /// A week with a blow, a great one, a day of rest and one weak enough for an answer.
    const WEEK: [u32; 7] = [9, 0, 1, 14, 0, 5, 7];

    /// Typical weeks beside which that one is each chapter there is.
    const TYPICAL: [u32; 4] = [20, 36, 100, 1_000];

    /// The shipped foes, and two of one's own: as small and as large as they may be.
    fn foes() -> Vec<Foe> {
        let own = |name: &str, glyphs: &str| {
            let text = format!(
                "name = \"{name}\"\nink = \"white\"\n[[pose]]\nglyphs = [{glyphs}]\nink = \"cream\"\n"
            );
            let files = [(format!("foes/{name}.toml"), text)];
            Library::parse(&files).unwrap().foes[name].clone()
        };
        let mut foes: Vec<Foe> = LIBRARY.foes.values().cloned().collect();
        foes.extend([
            own("Speck", "'◉'"),
            own("Wall", "'█████', '█◉█◉█', '█████', '█████'"),
        ]);
        foes
    }

    static LIBRARY: LazyLock<Library> = LazyLock::new(|| Library::load(None).unwrap());
    static EXAMPLE: LazyLock<Snapshot> = LazyLock::new(Snapshot::example);

    fn drawn(foe: &Foe, typical: u32, look: Look) -> (Fight, Scene) {
        let mut fight = fight(&after(typical, WEEK), TODAY, &[4, 9]);
        fight.look = look;
        let arena = &LIBRARY.fights["altar"];
        let scene = super::super::draw(arena, foe, &fight, &party(2), &profile(&EXAMPLE));
        (fight, scene)
    }

    /// Every trait with every manner and might, in one coat or another and with some loot.
    fn looks() -> Vec<Look> {
        let mut looks = Vec::new();
        for more in Trait::ALL {
            for manner in Manner::ALL {
                for might in 0..=4 {
                    let coat = looks.len() % COATS;
                    let variant = Some(Variant { coat, more, manner });
                    let one = looks.len();
                    let loot = [
                        Loot::Legendary(one % LEGENDARY),
                        Loot::Rare(one % RARE),
                        Loot::Common(one % COMMON),
                    ];
                    let loot = loot.to_vec();
                    looks.push(Look {
                        variant,
                        might,
                        loot,
                    });
                }
            }
        }
        looks
    }

    #[test]
    fn every_look_is_whole_and_changes_neither_the_blows_nor_the_end() {
        // Side by side, as there are many moments to draw.
        std::thread::scope(|scope| {
            for foe in foes() {
                scope.spawn(move || sees_every_look(&foe));
            }
        });
    }

    fn sees_every_look(foe: &Foe) {
        let plain = TYPICAL.map(|typical| drawn(foe, typical, Look::default()));
        for (n, look) in looks().into_iter().enumerate() {
            // Each might has its turn with each chapter.
            let (told, plain) = &plain[n % 4];
            let (as_told, scene) = drawn(foe, TYPICAL[n % 4], look.clone());
            check(&scene, &[]);
            assert_eq!(told.turns, as_told.turns);
            assert_eq!(scene.frames.len(), plain.frames.len());
            for (t, (grid, plain)) in scene.frames.iter().zip(&plain.frames).enumerate() {
                // The days, then the party with its word and the numbers.
                let days = (1..=5).flat_map(|x| (1..=3).map(move |y| (x, y)));
                let below = (1..=14).flat_map(|x| (11..=14).map(move |y| (x, y)));
                for (x, y) in days.chain(below) {
                    let (now, was) = (grid.get(x, y), plain.get(x, y));
                    assert!(now == was, "{}, {look:?}, {t}: {x}, {y}", foe.name);
                }
                let Some(turn) = told.turns.get(t / 10).filter(|turn| turn.blow > 0) else {
                    continue;
                };
                let is_over = told.turns[..t / 10].iter().any(|turn| turn.life == 0);
                if told.chapter == Chapter::Rest || is_over || ![4, 5].contains(&(t % 10)) {
                    continue;
                }
                let (sign, ink) = if turn.is_critical {
                    ("!", Ink::WHITE)
                } else {
                    ("", Ink::GOLD)
                };
                let number = format!("-{}{sign}", turn.blow);
                assert!(says(grid, 10, 6, &number, ink), "{}, {t}", foe.name);
                assert!(says(grid, 8, 7, "✕", Ink::WHITE), "{}, {t}", foe.name);
            }
        }
    }

    #[test]
    fn a_foe_wears_all_of_its_trait_and_keeps_its_shape() {
        for foe in foes() {
            for more in Trait::ALL {
                let variant = Variant {
                    coat: 0,
                    more,
                    manner: Manner::Flares,
                };
                let dressed = dress(&foe, variant);
                let look = Look {
                    variant: Some(variant),
                    might: 4,
                    loot: Vec::new(),
                };
                let first = &drawn(&foe, 36, look).1.frames[0];
                let (before, after) = (&foe.poses[0], &dressed.poses[0]);
                let (left, top) = super::super::corner(after);
                assert_eq!((left + 1, top + 1), super::super::corner(before));
                let what = format!("{}, {more:?}", foe.name);
                let mut worn = 0;
                for (y, row) in after.rows.iter().enumerate() {
                    for (x, mark) in row.iter().enumerate().filter(|(_, mark)| is_there(mark)) {
                        let (column, line) = (left + x as i32, top + y as i32);
                        assert!(
                            (4..=12).contains(&column) && (4..=9).contains(&line),
                            "{what}"
                        );
                        let was = y
                            .checked_sub(1)
                            .and_then(|y| before.rows[y].get(x.wrapping_sub(1)));
                        let was = was.filter(|was| was.glyph == mark.glyph);
                        worn += usize::from(was.is_none());
                        let shown = first.get(column, line).unwrap().glyph;
                        if was.is_none() {
                            assert_eq!(shown, shape(mark.glyph).unwrap().index, "{what}: {x}, {y}");
                        }
                    }
                }
                assert!(worn > 0, "{what}");
                // A scar is on the foe, and all the rest is beside it.
                let count = |pose: &Art| pose.rows.iter().flatten().filter(|m| is_there(m)).count();
                let lost = count(before) + worn - count(after);
                assert!(lost == 0 || more == Trait::Scar && lost == 1, "{what}");
            }
        }
    }

    /// The inks of a foe in a coat, in the order of its cells.
    fn dyed(foe: &Foe, coat: usize) -> Vec<Ink> {
        let worn: BTreeSet<Ink> = inks(&mut foe.clone()).map(|ink| *ink).collect();
        let dye = |ink: &mut Ink| recolour(*ink, coat, &worn);
        inks(&mut foe.clone()).map(dye).collect()
    }

    /// One of one's own, with a cell of each of these inks on each of these grounds.
    fn painted(inks: &str, grounds: &str) -> Foe {
        let glyphs = "█".repeat(inks.len());
        let text = format!(
            "name = \"Own\"\nink = \"white\"\n[[pose]]\nglyphs = [\"{glyphs}\"]\n\
             inks = [\"{inks}\"]\ngrounds = [\"{grounds}\"]\n"
        );
        let files = [("foes/own.toml".to_owned(), text)];
        Library::parse(&files).unwrap().foes["own"].clone()
    }

    #[test]
    fn a_coat_keeps_different_inks_different_and_changes_every_foe() {
        let shipped = LIBRARY.foes.values().cloned();
        // Each pair of inks, one on the other, which no shipped foe has to have.
        let letters: Vec<char> = NAMES.iter().map(|name| name.1).collect();
        let pairs = letters
            .iter()
            .flat_map(|a| letters.iter().map(move |b| (a, b)));
        let pairs = pairs.map(|(a, b)| painted(&a.to_string(), &b.to_string()));
        for foe in shipped.chain(pairs) {
            let own: Vec<Ink> = inks(&mut foe.clone()).map(|ink| *ink).collect();
            for coat in 0..COATS {
                let dyed = dyed(&foe, coat);
                for (a, was) in dyed.iter().zip(&own) {
                    for (b, other) in dyed.iter().zip(&own) {
                        assert_eq!(
                            a == b,
                            was == other,
                            "{}, {coat}: {was:?}, {other:?}",
                            foe.name
                        );
                    }
                }
            }
        }
        // All of them at once.
        let mut every = painted("k", "k");
        let mark = every.poses[0].rows[0][0].clone();
        let mark = |name: &(&str, char)| Mark {
            ink: Tint::Ink(Ink::letter(name.1).unwrap()),
            ..mark.clone()
        };
        every.poses[0].rows[0] = NAMES.iter().map(mark).collect();
        for coat in 0..COATS {
            let dyed: BTreeSet<Ink> = dyed(&every, coat).into_iter().collect();
            assert_eq!(dyed.len(), NAMES.len(), "{coat}");
        }
        for foe in LIBRARY.foes.values() {
            let coats: BTreeSet<Vec<Ink>> = (0..COATS).map(|coat| dyed(foe, coat)).collect();
            assert_eq!(coats.len(), COATS, "{}", foe.name);
            assert!(!coats.contains(&inks(&mut foe.clone()).map(|ink| *ink).collect::<Vec<_>>()));
            for number in 0..COATS {
                let variant = Variant {
                    coat: number,
                    more: Trait::Crown,
                    manner: Manner::Leaps,
                };
                let name = dress(foe, variant).ink;
                assert!(COLOURS.iter().any(|inks| inks[0] == name), "{}", foe.name);
            }
        }
    }

    #[test]
    fn a_trait_keeps_its_ink_on_a_foe_that_flickers() {
        let mut foe = painted("rrr", "kkk");
        foe.poses[0].flicker = vec![Ink::PINK, Ink::WINE];
        for (more, glyph, inks) in [
            (Trait::Crown, '♖', &[Ink::GOLD][..]),
            (Trait::Arms, '⛨', &[Ink::BLUE]),
            (Trait::Shadow, '█', &[Ink::DUSK]),
            (Trait::Scar, '/', &[Ink::WHITE]),
            (Trait::Flame, '⟁', &[Ink::GOLD, Ink::PINK]),
        ] {
            let variant = Variant {
                coat: 0,
                more,
                manner: Manner::Leaps,
            };
            let look = Look {
                variant: Some(variant),
                ..Look::default()
            };
            let pose = &dress(&foe, variant).poses[0];
            let (left, top) = super::super::corner(pose);
            let mut cells = (0..2).flat_map(|y| (0..5).map(move |x| (x, y)));
            let (x, y) = cells
                .find(|&(x, y)| {
                    let mark = &pose.rows[y as usize][x as usize];
                    mark.is_steady && mark.glyph == glyph
                })
                .unwrap();
            let frames = drawn(&foe, 36, look).1.frames;
            // The first day has no blow before its middle.
            let seen = frames[..4]
                .iter()
                .map(|grid| grid.get(left + x, top + y).unwrap().ink);
            assert!(seen.into_iter().all(|ink| inks.contains(&ink)), "{more:?}");
        }
    }

    #[test]
    fn a_scar_is_seen_on_every_foe() {
        let light = ["W", "y", "e"].map(|ink| painted(ink, "k"));
        for foe in foes().into_iter().chain(light) {
            for coat in 0..COATS {
                let variant = Variant {
                    coat,
                    more: Trait::Scar,
                    manner: Manner::Leaps,
                };
                for pose in dress(&foe, variant).poses {
                    let marks: Vec<&Mark> = pose.rows.iter().flatten().collect();
                    let scars: Vec<_> = marks
                        .iter()
                        .filter(|mark| mark.is_steady && mark.glyph == '/')
                        .collect();
                    assert_eq!(scars.len(), 1, "{}", foe.name);
                    let ground = scars[0].ground;
                    let ink = if [Ink::WHITE, Ink::CREAM, Ink::ICE].contains(&ground) {
                        Ink::BLACK
                    } else {
                        Ink::WHITE
                    };
                    assert_eq!(scars[0].ink, Tint::Ink(ink), "{}, {ground:?}", foe.name);
                }
            }
        }
    }

    #[test]
    fn an_aura_grows_round_the_foe_and_never_over_it() {
        for foe in foes() {
            let cells: Cells = {
                let (left, top) = super::super::corner(&foe.poses[0]);
                let (columns, rows) = foe.poses[0].size();
                let row = |y| (0..columns as i32).map(move |x| (left + x, top + y));
                (0..rows as i32).flat_map(row).collect()
            };
            let lit = |might| -> usize {
                let grids = (0..48).map(|t| {
                    let mut grid = Grid::new();
                    aura(&mut grid, &cells, might, t);
                    let all = (0..16).flat_map(|x| (0..16).map(move |y| (x, y)));
                    let lit = all.filter(|&(x, y)| grid.get(x, y) != Grid::new().get(x, y));
                    let lit: Vec<(i32, i32)> = lit.collect();
                    for (x, y) in &lit {
                        assert!((5..=11).contains(x) && (4..=9).contains(y), "{x}, {y}");
                        assert!(!cells.contains(&(*x, *y)), "{}: {x}, {y}", foe.name);
                    }
                    lit.len()
                });
                grids.sum()
            };
            let lit: Vec<usize> = (0..=4).map(lit).collect();
            assert_eq!(lit[0], 0);
            assert!(lit.is_sorted_by(|a, b| a < b), "{}: {lit:?}", foe.name);
        }
    }

    #[test]
    fn a_piece_of_loot_shows_how_rare_it_is() {
        let at = |piece: Loot, after| {
            let mut grid = Grid::new();
            loot(&mut grid, &[piece], after);
            [7, 8, 9, 10].map(|y| grid.get(10, y).unwrap())
        };
        let is = |cell: Cell, c| cell.glyph == shape(c).unwrap().index;
        let mut glyphs = BTreeSet::new();
        let mut look = |piece: Loot| {
            // It falls, lands with a glint and lies there.
            let [first, ..] = at(piece, 0);
            let [_, second, ..] = at(piece, 1);
            let [_, _, landed, _] = at(piece, 2);
            assert!(
                [second.glyph, landed.glyph] == [first.glyph; 2],
                "{piece:?}"
            );
            assert_eq!(landed.ink, Ink::WHITE);
            assert!(glyphs.insert(landed.glyph), "{piece:?} is there twice");
            // Whether the altar is lit and there are rays, always the same, and the inks it goes through.
            let mut signs = BTreeSet::new();
            let mut inks = BTreeSet::new();
            for after in 4..20 {
                let [_, above, lies, below] = at(piece, after);
                signs.insert((!is(below, ' '), is(above, '│')));
                inks.insert(lies.ink);
            }
            assert_eq!(signs.len(), 1, "{piece:?}");
            (signs.pop_first().unwrap(), inks)
        };
        let commons: Vec<_> = (0..COMMON).map(|one| look(Loot::Common(one))).collect();
        let rares: Vec<_> = (0..RARE).map(|one| look(Loot::Rare(one))).collect();
        let legends = (0..LEGENDARY).map(|one| look(Loot::Legendary(one)));
        assert!(commons.iter().all(|(signs, _)| *signs == (false, false)));
        assert!(rares.iter().all(|(signs, _)| *signs == (true, false)));
        for (signs, inks) in legends {
            assert_eq!(signs, (true, true));
            assert_eq!(inks, [Ink::GOLD, Ink::CREAM].into());
        }
        let apart = |rare: &BTreeSet<Ink>| commons.iter().all(|(_, one)| one.is_disjoint(rare));
        assert!(rares.iter().all(|(_, inks)| inks.len() == 1 && apart(inks)));
        // None is taken for a missing glyph.
        assert!(!glyphs.contains(&shape('?').unwrap().index));
    }

    #[test]
    fn a_blow_puts_the_aura_out_until_its_number_is_gone() {
        for foe in foes() {
            for more in Trait::ALL {
                let variant = Some(Variant {
                    coat: 2,
                    more,
                    manner: Manner::Sheds,
                });
                let look = |might| Look {
                    variant,
                    might,
                    loot: Vec::new(),
                };
                let (told, bare) = drawn(&foe, 100, look(0));
                let bright = drawn(&foe, 100, look(4)).1;
                for (t, (grid, bare)) in bright.frames.iter().zip(&bare.frames).take(70).enumerate()
                {
                    let (turn, hour) = (&told.turns[t / 10], t % 10);
                    let is_blow = turn.blow > 0 && [4, 5].contains(&hour)
                        || turn.is_critical && (3..7).contains(&hour);
                    let mut room = (0..16).flat_map(|x| (4..16).map(move |y| (x, y)));
                    let is_out = room.all(|(x, y)| grid.get(x, y) == bare.get(x, y));
                    assert_eq!(is_out, is_blow, "{}, {more:?}, {t}", foe.name);
                }
            }
        }
    }
}
