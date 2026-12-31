//! What there is instead of the fight in a week of rest. The files in `assets/rests/` have what stands
//! still, as those of the rooms of a fight; what moves is here.

use super::Scene;
use super::fight::{sleeping, snore};
use crate::font::shape;
use crate::grid::{Grid, SIDE};
use crate::paint;
use crate::palette::Ink;
use crate::screen::{Fight as Stage, Foe, Tint};
use crate::slots::Scope;
use std::f64::consts::TAU;

/// How many moments a rest lasts, before it begins again.
pub const LOOP: usize = 72;

/// The rests there are. Each has its file, and its turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rest {
    Camp,
    Lake,
    Snow,
    Night,
    Dawn,
    Meadow,
}

impl Rest {
    pub const ALL: [Rest; 6] = [
        Rest::Camp,
        Rest::Lake,
        Rest::Snow,
        Rest::Night,
        Rest::Dawn,
        Rest::Meadow,
    ];

    /// The name of its file.
    pub fn name(self) -> &'static str {
        match self {
            Rest::Camp => "camp",
            Rest::Lake => "lake",
            Rest::Snow => "snow",
            Rest::Night => "night",
            Rest::Dawn => "dawn",
            Rest::Meadow => "meadow",
        }
    }
}

/// Draws a rest on its `stage`. `party` has the glyphs and inks of the hero and of the first agents, and
/// `foe` is the one of the week, which rests too.
pub fn draw(rest: Rest, stage: &Stage, foe: &Foe, party: &[(char, Ink)], scope: &Scope) -> Scene {
    let frames = (0..LOOP).map(|t| {
        let mut grid = Grid::new();
        match rest {
            Rest::Camp => sky(&mut grid, 1, 4, 12, t),
            Rest::Lake => {
                sky(&mut grid, 2, 6, 18, t);
                lake(&mut grid, t);
            }
            // The clouds hide the stars.
            Rest::Snow => {}
            Rest::Night => sky(&mut grid, 4, 7, 21, t),
            Rest::Dawn => dawn(&mut grid, t),
            Rest::Meadow => sky(&mut grid, 6, 6, 18, t),
        }
        super::common(&mut grid, &stage.common, scope, t);
        match rest {
            Rest::Camp => camp(&mut grid, party, t),
            Rest::Lake => fishing(&mut grid, party, t),
            Rest::Snow => snow(&mut grid, party, t),
            Rest::Night => night(&mut grid, foe, party, scope, t),
            Rest::Dawn => watch(&mut grid, party, t),
            Rest::Meadow => meadow(&mut grid, party, t),
        }
        grid
    });
    Scene {
        frames: frames.collect(),
    }
}

/// Draws one of the party, if there are that many, and perhaps a step or a hop.
fn stand(grid: &mut Grid, party: &[(char, Ink)], who: usize, at: (i32, i32), step: bool) {
    if let Some(&(glyph, ink)) = party.get(who) {
        paint::creature(grid, at.0, at.1, glyph, ink, step);
    }
}

/// A row up for who hops with joy, now one and now another.
fn hop(t: usize, who: usize) -> i32 {
    i32::from((t / 3 + who) % 2 == 0)
}

/// Draws what is in the air, which passes behind everything but the stars.
fn air(grid: &mut Grid, x: i32, y: i32, glyph: char, ink: Ink) {
    let is_free = |c| shape(c).map(|shape| shape.index) == grid.get(x, y).map(|cell| cell.glyph);
    let inside = 1..SIDE - 1;
    if inside.contains(&x) && inside.contains(&y) && [' ', '∙', '✕'].into_iter().any(is_free) {
        grid.put(x, y, glyph, ink, Ink::BLACK);
    }
}

/// So many stars in the first rows, each always in its place. Now and then one of them twinkles.
fn sky(grid: &mut Grid, seed: i64, rows: i32, stars: i32, t: usize) {
    for star in 0..stars {
        // Each is five columns from the one before, so that they spread over the whole sky.
        let x = 1 + (star * 5 + star / 14 + seed as i32 * 3) % 14;
        let y = 1 + (paint::chance(seed, 0, star % 16, star / 16) * f64::from(rows)) as i32;
        let ink = [Ink::NAVY, Ink::DUSK, Ink::INK, Ink::STONE][star as usize % 4];
        let (glyph, ink) = match (t / 4 + star as usize * 5) % 18 {
            0 => ('✕', Ink::KHAKI),
            _ => ('∙', ink),
        };
        grid.put(x, y, glyph, ink, Ink::BLACK);
    }
}

/// A fire with its sparks. Once in a loop somebody feeds it, and it flares up.
fn camp(grid: &mut Grid, party: &[(char, Ink)], t: usize) {
    let (left, bottom) = (9, 12);
    let flares = (34..50).contains(&t);
    let inks = [Ink::GOLD, Ink::CREAM, Ink::GOLD, Ink::PINK];
    let (outer, inner) = (inks[t / 3 % 4], inks[(t / 3 + 1) % 4]);
    // From below: the embers, the body of the flame, more of it when it flares, and its tip.
    grid.say(left, bottom, "🭅🭐", outer, Ink::BLACK);
    let mut top = bottom - 1;
    if flares {
        grid.say(left, top, "🭅🭐", inner, Ink::BLACK);
        top -= 1;
    }
    let tip = [('🭋', '🭀'), ('◢', ' '), ('🭋', '🭀'), (' ', '◣')][t / 4 % 4];
    grid.put(left, top, tip.0, inner, Ink::BLACK);
    grid.put(left + 1, top, tip.1, inner, Ink::BLACK);
    // Sparks go up from it, and out.
    let count = if flares { 9 } else { 4 };
    for spark in 0..count {
        let age = (t + spark * 18 / count * 4) % 18;
        let sway = (age as f64 / 3.0 + spark as f64).sin() * (1.0 + age as f64 / 9.0);
        let x = left + (spark as i32 % 2) + sway.round() as i32;
        let y = top - 1 - age as i32 / 2;
        let ink = [Ink::CREAM, Ink::GOLD, Ink::PINK, Ink::WINE, Ink::DUSK][age / 4];
        air(grid, x, y, '∙', ink);
    }
    // Who feeds it takes a step nearer with a log, throws it and goes back.
    let feeds = party.len().saturating_sub(1).min(1);
    let near = (26..36).contains(&t);
    for (who, x) in [(0, 7), (1, 12), (2, 14)] {
        let toward = match who {
            _ if who != feeds || !near => 0,
            0 => 1,
            _ => -1,
        };
        let step = near && who == feeds || super::steps(t, who, 3, who * 5);
        let up = if (38..47).contains(&t) {
            hop(t, who)
        } else {
            0
        };
        stand(grid, party, who, (x + toward, 11 - up), step);
        if who == feeds && (24..34).contains(&t) {
            // Over its head, then through the air.
            let x = if t < 32 {
                x + toward
            } else {
                (x + toward + left) / 2
            };
            grid.put(x, 10 - i32::from(t >= 32), '=', Ink::WOOD, Ink::BLACK);
        }
    }
}

/// The water of the lake, with the light of the moon on it.
fn lake(grid: &mut Grid, t: usize) {
    for (x, y) in (1..=14).flat_map(|x| (10..=14).map(move |y| (x, y))) {
        let (glyph, ink, ground) = match y {
            10 => ('⬓', Ink::INDIGO, Ink::BLACK),
            11 | 12 => ('█', Ink::INDIGO, Ink::BLACK),
            13 => ('⬓', Ink::BLUE, Ink::INDIGO),
            _ => ('█', Ink::BLUE, Ink::BLACK),
        };
        grid.put(x, y, glyph, ink, ground);
    }
    // It breaks on the waves, each row in its own time.
    for y in 11..=14 {
        let ground = if y < 13 { Ink::INDIGO } else { Ink::BLUE };
        for x in 11..=13 {
            let glyph = match (t / 6 + (x * 2 + y * 3) as usize) % 4 {
                0 => '~',
                1 => '≈',
                2 if y < 13 => '‸',
                _ => continue,
            };
            grid.put(x, y, glyph, Ink::CREAM, ground);
        }
    }
}

/// Somebody fishes from the pier, until something bites.
fn fishing(grid: &mut Grid, party: &[(char, Ink)], t: usize) {
    const BITES: usize = 34;
    const PULLS: usize = 40;
    for x in 4..=7 {
        grid.put(
            x,
            10,
            '▀',
            Ink::WOOD,
            if x < 5 { Ink::PINE } else { Ink::INDIGO },
        );
    }
    for y in 11..=12 {
        grid.put(7, y, '│', Ink::WOOD, Ink::INDIGO);
    }
    // A fish goes by, and comes back to the float.
    let glides = match t {
        ..BITES => Some(14 - t as i32 / 6),
        _ => None,
    };
    if let Some(x) = glides.filter(|&x| x < 14) {
        let ink = if t < 20 { Ink::INDIGO } else { Ink::ICE };
        grid.put(x, 13, '♦', ink, Ink::BLUE);
        grid.put(x + 1, 13, '◄', ink, Ink::BLUE);
    }
    let caught = t.checked_sub(PULLS);
    let cheers = caught.is_some_and(|after| (6..24).contains(&after));
    for (who, x) in [(0, 7), (1, 4), (2, 2)] {
        let up = if cheers && who > 0 { hop(t, who) } else { 0 };
        let step = super::steps(t, who, 3, who * 5);
        stand(grid, party, who, (x, 8 - up), step);
    }
    // The rod is down to the water, then up in the air.
    let line = |grid: &mut Grid, rows: std::ops::RangeInclusive<i32>| {
        for y in rows {
            grid.put(10, y, '│', Ink::STONE, Ink::BLACK);
        }
    };
    match caught {
        Some(after @ ..26) => {
            grid.put(8, 7, '╱', Ink::WOOD, Ink::BLACK);
            grid.put(9, 6, '╱', Ink::WOOD, Ink::BLACK);
            // The fish leaps out of the water and lands on the pier.
            let way = [(10, 9), (10, 7), (9, 4), (8, 4), (7, 4), (6, 5), (5, 7)];
            let (x, y) = *way.get(after / 2).unwrap_or(&(5, 9));
            // On the boards it flips now and then.
            let fish = if after < 14 || after / 3 % 2 == 0 {
                "♦◄"
            } else {
                "►♦"
            };
            grid.say(x, y, fish, Ink::ICE, Ink::BLACK);
            if after < 6 {
                for (drop, x) in [(1, 9), (2, 11), (0, 12)] {
                    let y = 9 - (after as i32 + drop) % 3;
                    air(grid, x, y, '∙', Ink::ICE);
                }
            }
        }
        _ => {
            grid.put(8, 8, '╱', Ink::WOOD, Ink::BLACK);
            grid.put(9, 7, '╱', Ink::WOOD, Ink::BLACK);
            line(grid, 7..=9);
            let bites = (BITES..PULLS).contains(&t);
            let glyph = if bites && t % 2 == 0 { '•' } else { '∘' };
            // It goes up and down with the water.
            let y = 10 + i32::from(bites || t / 9 % 2 == 1);
            if y == 11 {
                grid.put(10, 10, '│', Ink::STONE, Ink::INDIGO);
            }
            grid.put(10, y, glyph, Ink::PINK, Ink::INDIGO);
            if bites {
                grid.put(7, 6, '!', Ink::GOLD, Ink::BLACK);
            }
        }
    }
}

/// It snows, and the party makes a snowman.
fn snow(grid: &mut Grid, party: &[(char, Ink)], t: usize) {
    // The smoke of the chimney.
    grid.put(13, 7, '▐', Ink::CLAY, Ink::BLACK);
    for puff in 0..3 {
        let age = (t + puff * 8) % 24;
        let (x, y) = (13 + age as i32 / 14, 6 - age as i32 / 6);
        let look = [('•', Ink::STONE), ('∘', Ink::STONE), ('∘', Ink::ASH)][age / 8];
        air(grid, x, y, look.0, look.1);
    }
    let middle = 6;
    // First a ball that is rolled from the left and grows, and at the end what is left of it melts.
    match t {
        ..18 => {
            let ball = ['∙', '•', '•', '⬓', '⬓'][t / 4];
            grid.put(2 + t as i32 / 4, 12, ball, Ink::WHITE, Ink::BLACK);
        }
        18..65 => grid.say(middle - 1, 12, "🭅█🭐", Ink::WHITE, Ink::BLACK),
        65..69 => grid.say(middle - 1, 12, "🭈⬓🬽", Ink::WHITE, Ink::BLACK),
        _ => grid.put(middle, 12, '∙', Ink::WHITE, Ink::BLACK),
    }
    match t {
        22..28 | 60..63 => grid.put(middle, 11, '•', Ink::WHITE, Ink::BLACK),
        28..60 => grid.put(middle, 11, '⚉', Ink::WHITE, Ink::BLACK),
        _ => {}
    }
    match t {
        34..38 => grid.put(middle, 9, '⊥', Ink::WINE, Ink::BLACK),
        38..60 => grid.put(middle, 10, '⊥', Ink::WINE, Ink::BLACK),
        // The wind takes the hat.
        60.. => {
            let flies = t as i32 - 60;
            air(grid, middle + flies, 9 - flies, '⊥', Ink::WINE);
        }
        _ => {}
    }
    let leaves = t.saturating_sub(60) as i32 / 3;
    for who in 0..3 {
        let x = match who {
            // The hero rolls the ball, and at the end goes back to where it starts.
            0 if t < 18 => 1 + t as i32 / 4,
            0 => (4 - leaves).max(1),
            1 => 8,
            // The last one comes when the ball is made, and is the first to go.
            _ if t < 18 => t.saturating_sub(12) as i32 / 3,
            _ => 2 - leaves,
        };
        let up = if (40..58).contains(&t) {
            hop(t, who)
        } else {
            0
        };
        let walks = who != 1 && !(18..60).contains(&t);
        let step = if walks {
            t / 2 % 2 == 0
        } else {
            super::steps(t, who, 3, who * 5)
        };
        if x > 0 {
            stand(grid, party, who, (x, 11 - up), step);
        }
    }
    // The flakes that are near fall faster. Behind what they meet they are not seen.
    for flake in 0..26 {
        let near = flake % 3 == 0;
        let lasts = if near { 3 } else { 6 };
        let start = (paint::chance(7, 0, flake % 16, flake / 16) * 12.0) as usize;
        let fall = (t / lasts + start) % 12;
        let sway = [0, 0, 1, 1][(fall + flake as usize) % 4];
        let x = 1 + (flake * 5 + sway) % 14;
        let y = 1 + fall as i32;
        let (glyph, ink) = if near {
            ('•', Ink::WHITE)
        } else {
            ('∙', Ink::ICE)
        };
        air(grid, x, y, glyph, ink);
    }
}

/// Everybody sleeps, and a star falls.
fn night(grid: &mut Grid, foe: &Foe, party: &[(char, Ink)], scope: &Scope, t: usize) {
    // Far away the foe has only the colours of the night.
    let dim = |ink: &Tint| {
        let [red, green, blue] = scope.tint(ink).rgb().map(u32::from);
        Tint::Ink(match red + green + blue {
            0 => Ink::BLACK,
            1..330 => Ink::INK,
            _ => Ink::DUSK,
        })
    };
    let mut pose = sleeping(&foe.poses[0], dim);
    for mark in pose.rows.iter_mut().flatten() {
        if mark.ground != Ink::BLACK {
            mark.ground = Ink::DUSK;
        }
    }
    let (columns, rows) = pose.size();
    let corner = (11 - columns as i32 / 2, 8 - rows as i32);
    super::common::art(grid, &pose, corner, scope, t);
    snore(grid, (12, 4 - (rows as i32 - 3)), t);
    // A star falls behind it all.
    if let Some(age) = t.checked_sub(40).filter(|&age| age < 6) {
        let (x, y) = (9 - age as i32, 1 + age as i32 / 2);
        for (tail, ink) in [(2, Ink::DUSK), (1, Ink::STONE), (0, Ink::WHITE)] {
            let glyph = if tail == 0 { '★' } else { '∙' };
            air(grid, x + tail, y - tail / 2, glyph, ink);
        }
    }
    // What is left of the fire.
    let ember = [Ink::WINE, Ink::PINK, Ink::GOLD, Ink::PINK][t / 6 % 4];
    grid.put(6, 12, '∙', ember, Ink::BLACK);
    for (who, &(glyph, ink)) in party.iter().enumerate() {
        let x = [2, 7, 11][who];
        grid.put(x, 12, glyph, ink, Ink::BLACK);
        // The blanket goes up and down as they breathe.
        let up = (t + who * 4) % 12 < 6;
        let blanket = if up { "🭆▄🬽" } else { "▄▄🬽" };
        grid.say(
            x + 1,
            12,
            blanket,
            [Ink::MAUVE, Ink::CLAY, Ink::MOSS][who],
            Ink::BLACK,
        );
        let breath = (t + who * 8) % 24;
        snore(grid, (x, 11), breath);
    }
}

/// How high the sun is over the sea, in cells. It is there when the loop begins, as the first picture may
/// be the only one that is seen; it goes down, and after a short night comes up again.
fn sun(t: usize) -> i32 {
    let t = t as i32;
    match t {
        ..14 => 6,
        14..26 => 6 - (t - 14) / 2,
        26..38 => 0,
        _ => ((t - 38) / 4 + 1).min(6),
    }
}

/// The sun and its light on the sky and on the sea.
fn dawn(grid: &mut Grid, t: usize) {
    const SEA: i32 = 10;
    let high = sun(t);
    // The higher it is, the fewer stars are left.
    sky(grid, 5, 5, 15 - high * 3 / 2, t);
    // The light over the sea, the wider the higher the sun is.
    for (row, ink) in (0..high / 2).zip([Ink::WINE, Ink::MAUVE, Ink::DUSK]) {
        for x in 8 + row..=14 {
            let glyph = ['▒', '🮎', '⸬'][row as usize];
            grid.put(x, SEA - 1 - row, glyph, ink, Ink::BLACK);
        }
    }
    let disc = ["◢██◣", "████", "████", "◥██◤"];
    let light = if high < 4 { Ink::PINK } else { Ink::GOLD };
    for (y, row) in (SEA - high..SEA).zip(disc) {
        for (x, c) in (9..).zip(row.chars()).filter(|&(_, c)| c != ' ') {
            grid.put(x, y, c, light, Ink::BLACK);
        }
    }
    for (x, y) in (1..=14).flat_map(|x| (SEA..=14).map(move |y| (x, y))) {
        let (glyph, ink, ground) = match y {
            SEA => ('⬓', Ink::INDIGO, Ink::BLACK),
            _ => ('█', Ink::INDIGO, Ink::BLACK),
        };
        grid.put(x, y, glyph, ink, ground);
        let near = (x * 2 - 21).abs() <= 1 + (y - SEA);
        let waves = (t / 5 + (x * 3 + y * 2) as usize) % 3;
        if high > 1 && y > SEA && y - SEA < high && near && waves > 0 {
            grid.put(x, y, ['~', '≈'][waves - 1], light, Ink::INDIGO);
        }
    }
}

/// The party looks at the sun, and gulls go by.
fn watch(grid: &mut Grid, party: &[(char, Ink)], t: usize) {
    for (gull, y, late) in [(0, 3, 0), (1, 4, 3), (2, 2, 6)] {
        if let Some(way) = t.checked_sub(38 + late) {
            let glyph = if (t / 3 + gull) % 2 == 0 { '‸' } else { '^' };
            air(grid, 1 + way as i32 / 2, y, glyph, Ink::KHAKI);
        }
    }
    let up = t >= 58;
    for (who, x) in [(0, 6), (1, 4), (2, 2)] {
        let up = if up { hop(t, who) } else { 0 };
        let step = super::steps(t, who, 3, who * 5);
        stand(grid, party, who, (x, 8 - up), step);
    }
}

/// Somebody plays, and the fireflies dance until they make a heart.
fn meadow(grid: &mut Grid, party: &[(char, Ink)], t: usize) {
    const HEART: [(i32, i32); 10] = [
        (9, 3),
        (10, 2),
        (11, 3),
        (12, 2),
        (13, 3),
        (13, 4),
        (12, 5),
        (11, 6),
        (10, 5),
        (9, 4),
    ];
    // How much of the way to their place they have made.
    let gathered = match t {
        ..26 => 0.0,
        26..38 => (t - 26) as f64 / 12.0,
        38..56 => 1.0,
        56..68 => 1.0 - (t - 56) as f64 / 12.0,
        _ => 0.0,
    };
    for (fly, &(to_x, to_y)) in HEART.iter().enumerate() {
        let turn = TAU * t as f64 / LOOP as f64;
        let (a, b) = (
            paint::chance(8, 0, fly as i32, 0),
            paint::chance(8, 1, fly as i32, 0),
        );
        let x = 7.0 + a * 7.0 + 1.6 * (turn * 2.0 + a * TAU).sin();
        let y = 4.0 + b * 6.0 + 1.4 * (turn + b * TAU).cos();
        let along = |from: f64, to: i32| (from + (f64::from(to) - from) * gathered).round() as i32;
        let (x, y) = (along(x, to_x).clamp(1, 14), along(y, to_y));
        let (glyph, ink) = match (t / 3 + fly * 5) % 8 {
            _ if gathered == 1.0 => ('•', [Ink::GOLD, Ink::CREAM][(t / 3 + fly) % 2]),
            0..=1 => ('∙', Ink::OLIVE),
            2..=3 => ('∙', Ink::GOLD),
            _ => ('•', Ink::GOLD),
        };
        air(grid, x, y, glyph, ink);
    }
    // The last agent plays, or the hero when alone.
    let plays = party.len().saturating_sub(1);
    for (who, x) in [(0, 8), (1, 10), (2, 12)] {
        let up = i32::from(who != plays && (t / 6 + who) % 4 == 0);
        let step = (t / 6 + who) % 2 == 0;
        stand(grid, party, who, (x, 11 - up), step);
        if who == plays {
            for note in 0..2 {
                let age = (t + note * 12) % 24;
                let (x, y) = (x + 1 + [0, 1, 0, 1][age / 6], 10 - age as i32 / 6);
                let ink = [Ink::ICE, Ink::BLUE, Ink::INDIGO, Ink::INK][age / 6];
                air(grid, x, y, ['♪', '♫'][note], ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::kinds::check;
    use crate::kinds::tests::{party, profile};
    use crate::paint::tests::cell;
    use crate::screen::Library;

    fn scene(rest: Rest, foe: &str, agents: usize) -> Scene {
        let library = Library::load(None).unwrap();
        let (stage, foe) = (&library.rests[rest.name()], &library.foes[foe]);
        draw(
            rest,
            stage,
            foe,
            &party(agents),
            &profile(&Snapshot::example()),
        )
    }

    /// The moments when a glyph in an ink is somewhere on the screen.
    fn seen(scene: &Scene, glyph: char, ink: Ink) -> Vec<usize> {
        let is_there = |t: &usize| {
            let cells = (1..15).flat_map(|x| (1..15).map(move |y| (x, y)));
            let mut cells = cells.map(|(x, y)| scene.frames[*t].get(x, y));
            cells.any(|one| one == cell(glyph, ink, Ink::BLACK))
        };
        (0..LOOP).filter(is_there).collect()
    }

    #[test]
    fn every_rest_has_its_file_and_every_file_its_rest() {
        let files = Library::load(None).unwrap().rests;
        let mut names = Rest::ALL.map(Rest::name);
        names.sort_unstable();
        assert!(files.keys().eq(&names));
    }

    #[test]
    fn every_rest_is_whole_and_everybody_is_in_it() {
        for rest in Rest::ALL {
            for agents in 0..=2 {
                let scene = scene(rest, "bug", agents);
                assert_eq!(scene.frames.len(), LOOP);
                check(&scene, &[]);
                for (glyph, ink) in party(agents) {
                    let there = seen(&scene, glyph, ink).len();
                    // In the snow the last one comes when the ball is made.
                    assert!(there > LOOP / 2, "{rest:?}: {glyph} for {there} moments");
                }
            }
        }
    }

    #[test]
    fn something_happens_in_every_rest() {
        for (rest, glyph, ink) in [
            (Rest::Camp, '=', Ink::WOOD),
            (Rest::Lake, '!', Ink::GOLD),
            (Rest::Snow, '⊥', Ink::WINE),
            (Rest::Night, '★', Ink::WHITE),
            (Rest::Dawn, '‸', Ink::KHAKI),
            (Rest::Meadow, '•', Ink::CREAM),
        ] {
            // Also for who is alone.
            for agents in [0, 2] {
                let there = seen(&scene(rest, "bug", agents), glyph, ink);
                assert!(
                    !there.is_empty() && !there.contains(&0),
                    "{rest:?}: {there:?}"
                );
            }
        }
    }

    #[test]
    fn the_stars_go_out_before_the_sun_but_never_move() {
        let lit = |stars| {
            let mut grid = Grid::new();
            sky(&mut grid, 5, 5, stars, 0);
            let cells = (0..SIDE).flat_map(|x| (0..SIDE).map(move |y| (x, y)));
            let black = Grid::new().get(0, 0);
            cells
                .filter(|&(x, y)| grid.get(x, y) != black)
                .collect::<paint::Cells>()
        };
        assert!(lit(6).len() < lit(15).len());
        assert!((6..15).all(|stars| lit(stars).is_subset(&lit(stars + 1))));
    }

    #[test]
    fn every_foe_sleeps_on_its_hill() {
        for foe in Library::load(None).unwrap().foes.keys() {
            let scene = scene(Rest::Night, foe, 2);
            check(&scene, &[]);
            // The party alone is in full light.
            for grid in &scene.frames {
                for (x, y) in (8..15).flat_map(|x| (4..8).map(move |y| (x, y))) {
                    let cell = grid.get(x, y).unwrap();
                    let is_open = crate::font::shape('◉').unwrap().index == cell.glyph;
                    assert!(!is_open && cell.ink != Ink::PINK, "{foe}: {x}, {y}");
                }
            }
        }
    }
}
