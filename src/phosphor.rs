//! The screen the grid is shown on: a slightly curved tube of red, green and blue dots that glow.

use crate::grid::{Grid, SIDE};

/// Pixels along each side of the grid.
const GRID: usize = SIDE as usize * 8;
/// How many times larger the picture is.
const ZOOM: usize = 5;
/// Width and height of a shone picture.
pub const PICTURE: usize = GRID * ZOOM;
/// How much the glass is curved.
const BEND: f32 = 0.035;

/// Red, green and blue, from 0 to 1.
type Light = [f32; 3];

/// A place between four pixels of the grid.
struct Spot {
    /// The upper left one of the four.
    at: usize,
    /// How far towards the right and the lower ones, from 0 to 1.
    across: f32,
    down: f32,
}

impl Spot {
    /// The place `u` across and `v` down the grid, each from -1 to 1. A `steep` change from one
    /// pixel to the next keeps the pixels square; 1 blends them evenly.
    fn new(u: f32, v: f32, steep: f32) -> Spot {
        let along = |s: f32| {
            let place = ((s + 1.0) / 2.0 * GRID as f32 - 0.5).clamp(0.0, GRID as f32 - 1.001);
            let next = ((place.fract() - 0.5) * steep + 0.5).clamp(0.0, 1.0);
            (place as usize, next)
        };
        let ((x, across), (y, down)) = (along(u), along(v));
        Spot {
            at: y * GRID + x,
            across,
            down,
        }
    }

    fn look(&self, image: &[Light]) -> Light {
        let [a, b, c, d] = [0, 1, GRID, GRID + 1].map(|next| image[self.at + next]);
        std::array::from_fn(|i| {
            let upper = a[i] * (1.0 - self.across) + b[i] * self.across;
            let lower = c[i] * (1.0 - self.across) + d[i] * self.across;
            upper * (1.0 - self.down) + lower * self.down
        })
    }
}

/// One pixel of the picture, the same for every grid.
struct Dot {
    /// What it shows of the grid, through the curved glass.
    sharp: Spot,
    /// Where it takes the glow from, which the glass does not bend.
    soft: Spot,
    /// How much red, green and blue phosphor there is.
    phosphor: Light,
    /// How bright it is for its distance from the middle; 0 outside the glass.
    shade: f32,
}

impl Dot {
    fn new(x: usize, y: usize) -> Dot {
        let from_middle = |p: usize| (p as f32 + 0.5) / PICTURE as f32 * 2.0 - 1.0;
        let (u, v) = (from_middle(x), from_middle(y));
        // The edges bulge out to the border and the corners pull in.
        let (bent_u, bent_v) = (u * (1.0 + BEND * v * v), v * (1.0 + BEND * u * u));
        // Columns of red, green and blue repeat every four pixels, and every other group sits half
        // a dot lower.
        let gap = [0.74, 1.1, 1.16, 0.94][(y + x / 4 % 2 * 2) % 4];
        let phosphor = [0.3, 1.6, 2.9].map(|column: f32| {
            let away = ((x as f32 - column + 2.0).rem_euclid(4.0) - 2.0).abs();
            (1.25 - 0.52 * away).clamp(0.42, 1.25) * gap
        });
        let vignette = 1.0 - 0.3 * ((u * u + v * v) / 2.0).powf(1.6);
        let inside = (1.0 - bent_u.abs().max(bent_v.abs())) * PICTURE as f32 / 2.0;
        Dot {
            sharp: Spot::new(bent_u, bent_v, ZOOM as f32 * 0.8),
            soft: Spot::new(u, v, 1.0),
            phosphor,
            shade: vignette * inside.clamp(0.0, 1.0),
        }
    }
}

/// The screen, worked out once for all the grids it shows.
pub struct Screen {
    dots: Vec<Dot>,
}

impl Screen {
    pub fn new() -> Screen {
        let dots = (0..PICTURE * PICTURE).map(|at| Dot::new(at % PICTURE, at / PICTURE));
        Screen {
            dots: dots.collect(),
        }
    }

    /// The picture of a grid on the screen, row by row.
    pub fn shine(&self, grid: &Grid) -> Vec<[u8; 3]> {
        let pixels = grid.pixels().into_iter();
        let image: Vec<Light> = pixels
            .map(|ink| ink.rgb().map(|c| f32::from(c) / 255.0))
            .collect();
        // Light adds up as the square of a colour's value.
        let light: Vec<Light> = image.iter().map(|c| c.map(|c| c * c)).collect();
        let (near, far) = (blur(&image, 1.1), blur(&image, 4.5));
        let dots = self.dots.iter().map(|dot| {
            let (sharp, near, far) = (
                dot.sharp.look(&light),
                dot.soft.look(&near),
                dot.soft.look(&far),
            );
            std::array::from_fn(|i| {
                let phosphor = dot.phosphor[i];
                let sum = sharp[i] * 1.35 * phosphor
                    + near[i] * near[i] * 0.42 * (0.55 + 0.45 * phosphor)
                    + far[i] * far[i] * 0.3;
                ((sum * dot.shade).min(1.0).sqrt() * 255.0).round() as u8
            })
        });
        dots.collect()
    }
}

/// A Gaussian blur of a picture the size of the grid; the border goes on outside.
fn blur(image: &[Light], radius: f32) -> Vec<Light> {
    let reach = (radius * 3.0).ceil() as isize;
    let weights = (-reach..=reach).map(|away| {
        let away = away as f32 / radius;
        (-away * away / 2.0).exp()
    });
    let weights: Vec<f32> = weights.collect();
    let total: f32 = weights.iter().sum();
    let mut image = image.to_vec();
    // Each pass blurs the rows and turns the picture over its diagonal, so two do both ways.
    for _ in 0..2 {
        let turned = (0..GRID * GRID).map(|at| {
            let (x, row) = (at / GRID, &image[at % GRID * GRID..][..GRID]);
            let mut sum = [0.0; 3];
            for (weight, from) in weights.iter().zip(x as isize - reach..) {
                let from = row[from.clamp(0, GRID as isize - 1) as usize];
                for (sum, c) in sum.iter_mut().zip(from) {
                    *sum += c * weight;
                }
            }
            sum.map(|sum| sum / total)
        });
        image = turned.collect();
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Ink;

    /// A screen of one colour, shone.
    fn lit(ink: Ink) -> Vec<[u8; 3]> {
        let mut grid = Grid::new();
        for y in 0..SIDE {
            grid.say(0, y, &" ".repeat(SIDE as usize), ink, ink);
        }
        Screen::new().shine(&grid)
    }

    #[test]
    fn the_corners_are_dark_and_the_middle_of_a_lit_screen_is_bright() {
        let picture = lit(Ink::CREAM);
        assert_eq!(picture.len(), PICTURE * PICTURE);
        let last = PICTURE - 1;
        for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
            assert_eq!(picture[y * PICTURE + x], [0, 0, 0], "corner {x}, {y}");
        }
        let middle = picture[PICTURE / 2 * PICTURE + PICTURE / 2];
        assert!(
            middle.map(u32::from).iter().sum::<u32>() > 300,
            "{middle:?}"
        );
    }

    #[test]
    fn every_colour_glows_alike() {
        let picture = lit(Ink::STONE);
        let mut sums = [0.0; 3];
        for y in 300..340 {
            for dot in &picture[y * PICTURE + 300..y * PICTURE + 340] {
                for (sum, &c) in sums.iter_mut().zip(dot) {
                    *sum += f64::from(c);
                }
            }
        }
        // How much brighter each channel comes out than the ink; all three alike.
        let gains: [f64; 3] = std::array::from_fn(|c| sums[c] / f64::from(Ink::STONE.rgb()[c]));
        let mean = gains.iter().sum::<f64>() / 3.0;
        for gain in gains {
            assert!((gain / mean - 1.0).abs() < 0.12, "{gains:?}");
        }
    }
}
