//! git-dungeon draws a GitHub profile as a small exploration game made of the glyphs of a font, a
//! looping GIF for a profile README. The game plays itself, screen after screen, and each turn has
//! the next projects.
//!
//! A [`Snapshot`] is what is known of a profile, read by [`collect`] or invented. With the screens of a
//! [`Library`] and the choices of a [`Config`], [`play`] makes a game of it, and [`encode`] a GIF of the
//! game.

mod agents;
mod collect;
mod config;
mod data;
mod dig;
mod encode;
mod encounter;
mod font;
mod game;
mod grid;
mod kinds;
mod languages;
mod names;
mod news;
mod noise;
mod paint;
mod palette;
mod phosphor;
mod progress;
#[cfg(test)]
mod scratch;
mod screen;
mod show;
mod slots;
mod story;
mod weather;
#[cfg(test)]
mod year;

pub use collect::{Changes, CollectError, collect};
pub use config::{Config, GIF_FILE, Picture};
pub use data::{Repo, Snapshot};
pub use encode::{MOMENT, encode};
pub use grid::Grid;
pub use news::{Seen, told};
pub use progress::Progress;
pub use screen::{Library, Problems};
pub use show::play;
