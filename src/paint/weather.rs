use super::{Cells, LOOP, chance, shadow};
use crate::font::shape;
use crate::grid::{Grid, SIDE};
use crate::palette::Ink;
use crate::screen::{Letter, Map};
use crate::weather::Weather;

/// What falls comes back to its row after so many, more than the screen shows.
const ROUND: i32 = 16;

/// Lets the weather come over a place, before the `figures` are drawn in it, each told by its cell and its ink.
/// Nothing falls on them, and at night there is light around the `lamps`.
pub fn weather(
    grid: &mut Grid,
    map: &Map,
    weather: Weather,
    seed: i64,
    figures: &[((i32, i32), Ink)],
    lamps: &[(i32, i32)],
    t: usize,
) {
    let taken = figures.iter().flat_map(|&((x, y), _)| shadow(x, y));
    let taken = &taken.collect();
    match weather {
        Weather::Clear => {}
        Weather::Rain => rain(grid, seed, taken, t),
        Weather::Snow => snow(grid, map, seed, figures, taken, t),
        Weather::Fog => fog(grid, seed, taken, t),
        Weather::Night => night(grid, map, seed, taken, lamps, t),
    }
}

/// The cells inside the frame.
fn inside() -> impl Iterator<Item = (i32, i32)> {
    (1..SIDE - 1).flat_map(|y| (1..SIDE - 1).map(move |x| (x, y)))
}

/// What a drop or a flake would fall on in a cell: the ground where nothing stands, or the water and the top of a wall.
/// None where it would hide something.
fn bed(grid: &Grid, x: i32, y: i32) -> Option<Ink> {
    let cell = grid.get(x, y)?;
    let is = |glyphs: &str| {
        glyphs
            .chars()
            .any(|c| shape(c).is_some_and(|s| s.index == cell.glyph))
    };
    if is(" ∙∘▒▛▜▙▟🮌🮍🮎🮏") {
        Some(cell.ground)
    } else {
        is("█").then_some(cell.ink)
    }
}

fn fall(grid: &mut Grid, taken: &Cells, (x, y): (i32, i32), c: char, ink: Ink) {
    let (x, y) = (x.rem_euclid(ROUND), y.rem_euclid(ROUND));
    let is_inside = (1..SIDE - 1).contains(&x) && (1..SIDE - 1).contains(&y);
    if is_inside
        && !taken.contains(&(x, y))
        && let Some(ground) = bed(grid, x, y)
    {
        grid.put(x, y, c, ink, ground);
    }
}

/// Where the nth thing that falls begins.
fn start(seed: i64, nth: i32) -> (i32, i32) {
    let throw = |draw| (chance(seed, draw, nth % 16, nth / 16) * f64::from(ROUND)) as i32;
    (throw(4), throw(5))
}

/// Everything is darker, and drops fall on the ground and on the water.
fn rain(grid: &mut Grid, seed: i64, taken: &Cells, t: usize) {
    for (x, y) in inside() {
        grid.dye(x, y, |ink| match ink {
            Ink::OLIVE | Ink::MOSS => Ink::PINE,
            Ink::KHAKI => Ink::STONE,
            Ink::CLAY | Ink::STONE => Ink::ASH,
            _ => ink,
        });
    }
    let t = t as i32;
    // Each one is a ring for a while, then lands elsewhere.
    for nth in 0..10 {
        let (beat, turn) = ((t + nth * 5) % 24, (t + nth * 5) / 24 % 4);
        let at = start(seed, 64 + nth * 8 + turn);
        match beat {
            0..4 => fall(grid, taken, at, '∙', Ink::ICE),
            4..14 => fall(grid, taken, at, '∘', Ink::BLUE),
            _ => {}
        }
    }
    // Every moment would be a heavier picture, not a wetter one.
    let t = t / 3;
    for nth in 0..12 {
        let (x, y) = start(seed, nth);
        let ink = if nth % 3 == 0 { Ink::ICE } else { Ink::BLUE };
        fall(grid, taken, (x - t, y + t * 2), '/', ink);
    }
}

/// Trees and walls are white on top, and flakes come down slowly.
fn snow(
    grid: &mut Grid,
    map: &Map,
    seed: i64,
    figures: &[((i32, i32), Ink)],
    taken: &Cells,
    t: usize,
) {
    for (x, y) in inside() {
        // A tree beside somebody white is not white, or one would not tell them apart.
        let beside = |ink: Ink| {
            let is_near = |&((fx, fy), of): &((i32, i32), Ink)| {
                of == ink && (fx - x).abs() < 2 && (fy - 1..=fy + 2).contains(&y)
            };
            figures.iter().any(is_near)
        };
        let is_ice = chance(seed, 6, x, y) < 0.5;
        let white = match (beside(Ink::WHITE), beside(Ink::ICE)) {
            (true, true) => Ink::MAUVE,
            (true, false) => Ink::ICE,
            (false, true) => Ink::WHITE,
            (false, false) if is_ice => Ink::ICE,
            (false, false) => Ink::WHITE,
        };
        match map.at(x, y) {
            Letter::Wood => grid.dye(x, y, |ink| match ink {
                Ink::BLACK => ink,
                Ink::NAVY | Ink::INDIGO => Ink::DUSK,
                _ => white,
            }),
            Letter::Wall if map.at(x, y - 1) != Letter::Wall => {
                let is_corner =
                    map.at(x - 1, y) != Letter::Wall || map.at(x + 1, y) != Letter::Wall;
                if let Some(cell) = grid.get(x, y).filter(|_| !is_corner) {
                    let top = if cell.ink == Ink::BLACK {
                        cell.ground
                    } else {
                        cell.ink
                    };
                    grid.put(x, y, '▀', Ink::WHITE, top);
                } else {
                    grid.dye(x, y, |ink| if ink == Ink::BLACK { ink } else { Ink::WHITE });
                }
            }
            Letter::Ground | Letter::Path => grid.dye(x, y, |ink| match ink {
                Ink::NAVY if is_ice => Ink::BLUE,
                Ink::NAVY => Ink::DUSK,
                _ => ink,
            }),
            _ => {}
        }
    }
    let t = t as i32;
    for nth in 0..10 {
        let (x, y) = start(seed, nth);
        let sway = (t / 24 + nth) % 2;
        let c = if nth % 4 == 0 { '•' } else { '∙' };
        fall(grid, taken, (x + sway, y + (t + nth) / 6), c, Ink::WHITE);
    }
}

/// Banks of fog in two greys: all the screens of a game share the colours of its GIF, and more greys here make
/// every one of them heavier. They sway from side to side, thicker towards the middle, as dots over what is there, and
/// what they cannot lie on loses its colours.
fn fog(grid: &mut Grid, seed: i64, taken: &Cells, t: usize) {
    // A little at a time, and not at every moment: the whole screen changes, and that is heavy.
    let half = LOOP / 2;
    let sway = (t / 8 * 8 % LOOP).abs_diff(half) as f64 / half as f64 * 1.2;
    for (x, y) in inside() {
        let thick = bank(seed, f64::from(x) + sway, f64::from(y));
        let (c, ink) = match thick {
            ..0.40 => continue,
            ..0.46 => ('⸬', Ink::ASH),
            ..0.60 => ('░', Ink::ASH),
            _ => ('░', Ink::STONE),
        };
        if bed(grid, x, y).is_some() {
            fall(grid, taken, (x, y), c, ink);
        } else if thick > 0.57 {
            grid.dye(x, y, |ink| match ink {
                // A grey wave would be a hole in the water.
                Ink::BLACK | Ink::INDIGO | Ink::BLUE | Ink::ICE => ink,
                _ if thick > 0.68 => Ink::STONE,
                _ => Ink::ASH,
            });
        }
    }
}

/// How thick the fog is at a point, from 0 up to 1, without a jump from one to the next.
fn bank(seed: i64, x: f64, y: f64) -> f64 {
    let (x, y) = (x / 5.0, y / 4.0);
    let (left, top) = (x.floor(), y.floor());
    let smooth = |v: f64| v * v * (3.0 - 2.0 * v);
    let (dx, dy) = (smooth(x - left), smooth(y - top));
    let at = |i: i32, j: i32| chance(seed, 7, left as i32 + i, top as i32 + j);
    let row = |j| at(0, j) * (1.0 - dx) + at(1, j) * dx;
    row(0) * (1.0 - dy) + row(1) * dy
}

/// Takes the day from these cells, as far as they are inside the frame. Only what is near a lamp keeps its
/// colours, with what shines by itself.
pub fn dusk(grid: &mut Grid, mut cells: Cells, lamps: &[(i32, i32)]) {
    let is_inside = 1..SIDE - 1;
    cells.retain(|(x, y)| is_inside.contains(x) && is_inside.contains(y));
    for (x, y) in cells {
        let near = |&(lx, ly): &(i32, i32)| (x - lx).pow(2) + (y - ly).pow(2) <= 5;
        if lamps.iter().any(near) {
            continue;
        }
        grid.dye(x, y, |ink| match ink {
            Ink::OLIVE | Ink::MOSS | Ink::TEAL => Ink::PINE,
            Ink::KHAKI | Ink::CLAY => Ink::INDIGO,
            Ink::STONE | Ink::WOOD | Ink::WINE | Ink::MAUVE => Ink::DUSK,
            Ink::BLUE => Ink::INDIGO,
            Ink::INDIGO | Ink::DUSK | Ink::ASH => Ink::INK,
            _ => ink,
        });
    }
}

/// It is dark but for the lamps, and fireflies come and go.
fn night(grid: &mut Grid, map: &Map, seed: i64, taken: &Cells, lamps: &[(i32, i32)], t: usize) {
    dusk(grid, inside().collect(), lamps);
    let grounds = [Letter::Ground, Letter::Path, Letter::Wood].map(|letter| map.cells(letter));
    let grounds = grounds.concat();
    if grounds.is_empty() {
        return;
    }
    for nth in 0..7 {
        let (beat, turn) = ((t + nth * 11) % 24, (t + nth * 11) / 24 % 4);
        let which = chance(seed, 8, nth as i32, turn as i32) * grounds.len() as f64;
        let ink = match beat {
            0..3 | 9..12 => Ink::WOOD,
            3..9 => Ink::GOLD,
            _ => continue,
        };
        fall(grid, taken, grounds[which as usize], '∙', ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::tests::{cell, shipped};
    use crate::paint::{water, wood};
    use crate::screen::Place;

    const ALL: [Weather; 4] = [Weather::Rain, Weather::Snow, Weather::Fog, Weather::Night];

    /// A place under some weather, with nobody in it.
    fn under(place: &Place, sky: Weather, figures: &[((i32, i32), Ink)], t: usize) -> Grid {
        let cells = |letter| -> Cells { place.map.cells(letter).into_iter().collect() };
        let mut grid = Grid::new();
        water(&mut grid, &cells(Letter::Water), 1, t);
        wood(&mut grid, &cells(Letter::Wood), 1, &place.trees);
        weather(&mut grid, &place.map, sky, 1, figures, &[], t);
        grid
    }

    #[test]
    fn nothing_falls_where_somebody_is_nor_on_the_frame() {
        let hold = shipped("hold");
        let heads = inside().filter(|(x, y)| x % 3 == 1 && y % 3 == 1);
        let figures: Vec<_> = heads.map(|head| (head, Ink::PINK)).collect();
        for sky in ALL {
            for t in 0..LOOP {
                let (bare, grid) = (
                    under(&hold, Weather::Clear, &figures, t),
                    under(&hold, sky, &figures, t),
                );
                let glyph = |grid: &Grid, x, y| grid.get(x, y).unwrap().glyph;
                let taken = figures.iter().flat_map(|&((x, y), _)| shadow(x, y));
                for (x, y) in taken {
                    // Snow lies on the walls even so: nobody stands there.
                    let is_wall = hold.map.at(x, y) == Letter::Wall;
                    assert!(
                        is_wall || glyph(&grid, x, y) == glyph(&bare, x, y),
                        "{sky:?}, {t}"
                    );
                }
                for at in 0..SIDE {
                    for (x, y) in [(at, 0), (at, 15), (0, at), (15, at)] {
                        assert_eq!(grid.get(x, y), Grid::new().get(x, y), "{sky:?}, {t}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_weather_moves_and_comes_back() {
        let hold = shipped("hold");
        for sky in ALL {
            let at = |t| under(&hold, sky, &[], t);
            let still = (1..LOOP).filter(|&t| at(t) == at(t - 1)).count();
            assert!(still < LOOP * 9 / 10, "{sky:?}: {still}");
            assert!(
                (0..LOOP).step_by(5).all(|t| at(t) == at(t + LOOP)),
                "{sky:?}"
            );
        }
    }

    #[test]
    fn rain_falls_on_the_ground_and_on_the_water() {
        let hold = shipped("hold");
        let mut beds = [0; 2];
        for t in 0..LOOP {
            let grid = under(&hold, Weather::Rain, &[], t);
            let rings = [Ink::BLACK, Ink::INDIGO].map(|ground| cell('∘', Ink::BLUE, ground));
            for (bed, letter) in [Letter::Ground, Letter::Water].into_iter().enumerate() {
                let cells = hold.map.cells(letter).into_iter();
                beds[bed] += cells
                    .filter(|&(x, y)| rings.contains(&grid.get(x, y)))
                    .count();
            }
        }
        assert!(beds.iter().all(|&rings| rings > 5), "{beds:?}");
    }

    #[test]
    fn fog_has_no_edges() {
        for seed in 0..20 {
            for (x, y) in inside() {
                let here = bank(seed, f64::from(x), f64::from(y));
                assert!((0.0..1.0).contains(&here));
                for beside in [
                    bank(seed, f64::from(x) + 1.0, f64::from(y)),
                    bank(seed, f64::from(x), f64::from(y) + 1.0),
                ] {
                    assert!(
                        (here - beside).abs() < 0.6,
                        "{seed}: {here} beside {beside}"
                    );
                }
            }
        }
    }

    #[test]
    fn trees_and_walls_are_white_in_the_snow_and_dark_at_night() {
        let hold = shipped("hold");
        let trees = hold.map.cells(Letter::Wood);
        // Nothing falls on them.
        let figures: Vec<_> = trees.iter().map(|&tree| (tree, Ink::PINK)).collect();
        let [snow, night] =
            [Weather::Snow, Weather::Night].map(|sky| under(&hold, sky, &figures, 0));
        for &(x, y) in &trees {
            let (white, dark) = (snow.get(x, y).unwrap(), night.get(x, y).unwrap());
            assert!([Ink::WHITE, Ink::ICE, Ink::DUSK].contains(&white.ink) || white.glyph == 0);
            assert!([Ink::PINE, Ink::INK, Ink::NAVY, Ink::DUSK, Ink::BLACK].contains(&dark.ink));
        }
    }
}
