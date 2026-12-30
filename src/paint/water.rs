use super::{Cells, chance};
use crate::grid::{Grid, SIDE};
use crate::palette::Ink;

/// Fills `cells` with water, dark near a shore and light far from it. Each tone begins with a wave
/// over the one above, and a few crests come and go.
pub fn water(grid: &mut Grid, cells: &Cells, seed: i64, t: usize) {
    fill(grid, cells, seed, t, from_shore);
}

/// Fills `cells` with the water of a tunnel, where a shore is always near: dark in its first row and
/// light below.
pub fn cave_water(grid: &mut Grid, cells: &Cells, seed: i64, t: usize) {
    let from_surface = |cells: &Cells, x, y| {
        let is_water = |up: &i32| cells.contains(&(x, y - up));
        (0..2).take_while(is_water).count()
    };
    fill(grid, cells, seed, t, from_surface);
}

/// How deep the water is in a cell: 0 where there is none, 1 where it is dark, 2 where it is light.
type Depth = fn(&Cells, i32, i32) -> usize;

fn fill(grid: &mut Grid, cells: &Cells, seed: i64, t: usize, depth: Depth) {
    let tones = [Ink::BLACK, Ink::INDIGO, Ink::BLUE];
    for &(x, y) in cells {
        let (above, here) = (depth(cells, x, y - 1), depth(cells, x, y));
        if above < here {
            grid.put(x, y, '⬓', tones[here], tones[above]);
        } else {
            grid.put(x, y, '█', tones[here], Ink::BLACK);
        }
    }
    for (i, (x, y)) in crests(cells, seed, depth).into_iter().enumerate() {
        let glyph = match (t / 8 + i) % 3 {
            0 => '~',
            _ => ['^', '≈', '‸'][i % 3],
        };
        grid.put(x, y, glyph, Ink::ICE, tones[depth(cells, x, y)]);
    }
}

/// 2 where no shore is within two steps. The edge of the screen is no shore: the water goes on
/// behind it.
fn from_shore(cells: &Cells, x: i32, y: i32) -> usize {
    if !cells.contains(&(x, y)) {
        return 0;
    }
    let inside = 1..SIDE - 1;
    let shore = |x, y| inside.contains(&x) && inside.contains(&y) && !cells.contains(&(x, y));
    let near = |dx: i32| {
        let far = 2 - dx.abs();
        (-far..=far).any(|dy| shore(x + dx, y + dy))
    };
    if (-2..=2).any(near) { 1 } else { 2 }
}

/// Where the crests are: one in each of a few strips of the water, so that they stay apart.
fn crests(cells: &Cells, seed: i64, depth: Depth) -> Vec<(i32, i32)> {
    if cells.len() < 10 {
        return Vec::new();
    }
    let count = (cells.len() / 12).clamp(2, 4);
    let by_column: Vec<_> = cells.iter().copied().collect();
    // A crest hides the wave of the cell it is in, so it goes there only for want of another.
    let rank = |&(x, y): &(i32, i32)| {
        let on_wave = depth(cells, x, y - 1) < depth(cells, x, y);
        chance(seed, 0, x, y) + f64::from(u8::from(on_wave))
    };
    let strips = by_column.chunks(cells.len().div_ceil(count));
    let best = |strip: &[(i32, i32)]| {
        strip
            .iter()
            .copied()
            .min_by(|a, b| rank(a).total_cmp(&rank(b)))
    };
    strips.filter_map(best).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::LOOP;
    use crate::paint::tests::cell;

    fn pool(columns: std::ops::RangeInclusive<i32>, rows: std::ops::RangeInclusive<i32>) -> Cells {
        columns
            .flat_map(|x| rows.clone().map(move |y| (x, y)))
            .collect()
    }

    fn draw(cells: &Cells, seed: i64, t: usize) -> Grid {
        let mut grid = Grid::new();
        water(&mut grid, cells, seed, t);
        grid
    }

    /// The cells that hold a crest, which alone are drawn in ice.
    fn crests(cells: &Cells, seed: i64, t: usize) -> Vec<(i32, i32)> {
        let grid = draw(cells, seed, t);
        let lit = |&&(x, y): &&(i32, i32)| grid.get(x, y).unwrap().ink == Ink::ICE;
        cells.iter().filter(lit).copied().collect()
    }

    #[test]
    fn water_starts_with_a_wave_and_deepens_away_from_the_shore() {
        let cells = pool(4..=10, 4..=10);
        let crests = crests(&cells, 1, 0);
        let grid = draw(&cells, 1, 0);
        let mut seen = [0; 4];
        for &(x, y) in cells.iter().filter(|cell| !crests.contains(cell)) {
            let deep = (6..=8).contains(&x) && (6..=8).contains(&y);
            let (kind, expected) = match (deep, y) {
                (false, 4) => (0, cell('⬓', Ink::INDIGO, Ink::BLACK)),
                (false, _) => (1, cell('█', Ink::INDIGO, Ink::BLACK)),
                (true, 6) => (2, cell('⬓', Ink::BLUE, Ink::INDIGO)),
                (true, _) => (3, cell('█', Ink::BLUE, Ink::BLACK)),
            };
            assert_eq!(grid.get(x, y), expected, "{x}, {y}");
            seen[kind] += 1;
        }
        assert!(seen.iter().all(|&cells| cells > 0), "{seen:?}");
    }

    #[test]
    fn the_water_of_a_tunnel_is_dark_in_its_first_row_only() {
        // The pool of the arena: three cells over five.
        let cells: Cells = pool(7..=9, 11..=12)
            .into_iter()
            .chain([(6, 12), (10, 12)])
            .collect();
        let mut grid = Grid::new();
        cave_water(&mut grid, &cells, 1, 0);
        let [dark, light] = [(Ink::INDIGO, Ink::BLACK), (Ink::BLUE, Ink::INDIGO)]
            .map(|(ink, above)| cell('⬓', ink, above));
        for &(x, y) in &cells {
            let deep = cells.contains(&(x, y - 1));
            assert_eq!(grid.get(x, y), if deep { light } else { dark }, "{x}, {y}");
        }
        let cells = pool(3..=3, 3..=5);
        cave_water(&mut grid, &cells, 1, 0);
        assert_eq!(grid.get(3, 5), cell('█', Ink::BLUE, Ink::BLACK));
    }

    #[test]
    fn the_edge_of_the_screen_is_no_shore() {
        let cells = pool(1..=14, 1..=14);
        let grid = draw(&cells, 1, 0);
        let tones = cells
            .iter()
            .map(|&(x, y)| grid.get(x, y).unwrap())
            .filter(|cell| cell.ink == Ink::INDIGO || cell.ground == Ink::INDIGO);
        assert_eq!(tones.count(), 0);
    }

    #[test]
    fn a_pond_has_two_crests_and_a_sea_four() {
        for seed in 0..50 {
            for (cells, count) in [
                (pool(3..=5, 3..=5), 0),
                (pool(3..=6, 3..=6), 2),
                (pool(1..=14, 3..=3), 2),
                (pool(1..=14, 1..=3), 3),
                (pool(1..=14, 1..=14), 4),
            ] {
                assert_eq!(crests(&cells, seed, 0).len(), count, "{seed}");
            }
        }
    }

    #[test]
    fn crests_move_and_come_back() {
        let cells = pool(1..=14, 1..=5);
        assert!(draw(&cells, 1, 0) != draw(&cells, 1, 8));
        for t in 0..LOOP {
            assert!(draw(&cells, 1, t) == draw(&cells, 1, t + LOOP));
        }
    }
}
