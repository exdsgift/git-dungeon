//! The painters: each draws one kind of thing, whichever screen it is on.

mod border;
mod creature;
mod dark;
mod floor;
mod ground;
mod header;
mod life;
mod thing;
mod tunnel;
mod wall;
mod water;
mod weather;
mod wood;

pub use border::border;
pub use creature::{creature, feet, shadow};
pub use dark::dark;
pub use floor::floor;
pub use ground::ground;
pub use header::header;
pub use life::{alive, flicker};
pub use thing::thing;
pub use tunnel::{Zone, is_rock, tunnel, zone};
pub use wall::{shaded, wall};
pub use water::{cave_water, water};
pub use weather::{dusk, weather};
pub use wood::wood;

use crate::noise::noise;
use std::collections::BTreeSet;

/// Cells of the screen, each as column and row.
pub type Cells = BTreeSet<(i32, i32)>;

/// After this many moments everything a painter moves is back where it began.
pub const LOOP: usize = 96;

/// A number from 0 up to 1 for a cell. Each `draw` for the same cell gives another one.
pub fn chance(seed: i64, draw: u32, x: i32, y: i32) -> f64 {
    noise(seed, draw * 256 + (y * 16 + x) as u32)
}

/// The option that a number from 0 up to 1 falls on.
fn pick<T: Copy>(options: &[T], chance: f64) -> T {
    // Rounding may take a chance worked out from another one up to 1.
    let at = (chance * options.len() as f64) as usize;
    options[at.min(options.len() - 1)]
}

#[cfg(test)]
pub mod tests {
    use crate::grid::{Cell, Grid};
    use crate::palette::Ink;
    use crate::screen::{Library, Place};

    /// What `put` leaves in a cell.
    pub fn cell(c: char, ink: Ink, ground: Ink) -> Option<Cell> {
        let mut grid = Grid::new();
        grid.put(0, 0, c, ink, ground);
        grid.get(0, 0)
    }

    pub fn shipped(name: &str) -> Place {
        Library::load(None).unwrap().places[name].clone()
    }
}
