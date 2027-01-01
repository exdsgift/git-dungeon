//! The week as a fight with a foe, seen from the front: each day the party strikes it, or leaves it in
//! peace. In a week of rest the foe sleeps.

mod look;

use super::Scene;
use super::common::art;
use crate::font::shape;
use crate::grid::{Grid, letters};
use crate::paint;
use crate::palette::Ink;
use crate::screen::{Art, Fight as Arena, Foe, Tint};
use crate::slots::Scope;
use crate::story::fight::{Chapter, Fight, Turn};
use crate::story::look::Manner;
use std::cmp::Ordering;

/// How many moments a day lasts, and the whole week.
const DAY: usize = 10;
const WEEK: usize = 7 * DAY;

/// How many moments the end takes. The days without a blow that are left go by meanwhile.
const END: usize = 26;

/// How many moments the foe sleeps, before it all begins again.
const SLEEP: usize = 72;

/// The hours of a day: when who strikes is up in the air, when the blow lands, and when somebody
/// staggers after the foe has answered.
const UP: std::ops::Range<usize> = 3..7;
const LANDS: std::ops::Range<usize> = 4..6;
const ANSWERS: usize = 7;
const STAGGERS: std::ops::Range<usize> = 8..10;

/// The largest number there is room for.
const MOST: u64 = 999;

/// The middle of the foe, where a blow lands.
const HEART: (i32, i32) = (8, 7);

/// Where each of the party stands: the hero, then the agents.
const STAND: [i32; 3] = [2, 4, 6];
const FLOOR: i32 = 12;

/// Draws the fight, day by day, and how it ends. `party` has the glyphs and inks of the hero and of the
/// agents of the `fight`, in its order.
pub fn draw(
    arena: &Arena,
    foe: &Foe,
    fight: &Fight,
    party: &[(char, Ink)],
    scope: &Scope,
) -> Scene {
    let dressed = fight.look.variant.map(|variant| look::dress(foe, variant));
    let stage = Stage {
        arena,
        foe: dressed.as_ref().unwrap_or(foe),
        fight,
        party,
        scope,
    };
    let frames: Vec<Grid> = match fight.chapter {
        Chapter::Rest => (0..SLEEP).map(|t| stage.asleep(t)).collect(),
        _ => {
            let length = WEEK.max(stage.end() + END);
            (0..length).map(|t| stage.moment(t)).collect()
        }
    };
    Scene { frames }
}

struct Stage<'a> {
    arena: &'a Arena,
    foe: &'a Foe,
    fight: &'a Fight,
    party: &'a [(char, Ink)],
    scope: &'a Scope<'a>,
}

impl Stage<'_> {
    /// When the fight is over: after the blow that took the last of the life, or after the week.
    fn end(&self) -> usize {
        let last = self.fight.turns.iter().position(|turn| turn.life == 0);
        last.map_or(WEEK, |last| (last + 1) * DAY)
    }

    fn moment(&self, t: usize) -> Grid {
        let (today, hour) = (t / DAY, t % DAY);
        let mut grid = self.empty(t);
        days(&mut grid, &self.fight.turns, today);
        if self.fight.is_best && today + 1 >= self.fight.turns.len() {
            // The room of the last day stays of gold.
            grid.put(3, 2, '🭽', Ink::CREAM, Ink::GOLD);
        }
        if let Some(after) = t.checked_sub(self.end()) {
            self.over(&mut grid, t, after);
            return grid;
        }
        let turn = &self.fight.turns[today];
        self.name(&mut grid, self.foe.ink, t);
        self.foe_at(&mut grid, turn, hour, t);
        for (i, &(glyph, ink)) in self.party.iter().enumerate() {
            let is_up = turn.striker == Some(i) && UP.contains(&hour);
            let step = super::steps(t, i, 3, i * 5);
            let y = FLOOR - i32::from(is_up);
            let is_gold = self.is_gold(turn) && turn.striker == Some(i);
            let ink = if is_gold { blink(t) } else { ink };
            paint::creature(&mut grid, STAND[i], y, glyph, ink, step);
            if turn.staggers == Some(i) {
                if hour == ANSWERS {
                    // What the foe throws is halfway.
                    let x = (HEART.0 + STAND[i]) / 2;
                    let (glyph, ink) = look::missile(self.manner());
                    grid.put(x, FLOOR - 2, glyph, ink, Ink::BLACK);
                } else if STAGGERS.contains(&hour) {
                    paint::creature(&mut grid, STAND[i], FLOOR, '✕', Ink::PINK, true);
                    grid.put(STAND[i], FLOOR + 1, '¨', ink, Ink::BLACK);
                }
            }
        }
        match turn.blow {
            0 => word(&mut grid, "Rest", Ink::ASH),
            _ if self.is_gold(turn) => word(&mut grid, "Record!", blink(t)),
            _ => word(&mut grid, "Merge", Ink::GOLD),
        }
        // A blow lands in the middle of its day.
        let left = if hour < DAY / 2 {
            turn.life + u64::from(turn.blow)
        } else {
            turn.life
        };
        self.numbers(&mut grid, left);
        grid
    }

    /// The room, before anybody comes in.
    fn empty(&self, t: usize) -> Grid {
        let mut grid = Grid::new();
        super::common(&mut grid, &self.arena.common, self.scope, t);
        grid
    }

    /// Whether a day is the best of eight weeks, whose blow is of gold.
    fn is_gold(&self, turn: &Turn) -> bool {
        self.fight.is_best && turn.is_critical
    }

    fn manner(&self) -> Option<Manner> {
        self.fight.look.variant.map(|variant| variant.manner)
    }

    /// The name of a foe that stands, in a box as mighty as it is.
    fn name(&self, grid: &mut Grid, ink: Ink, t: usize) {
        look::frame(grid, self.fight.look.might, t);
        self.say(grid, ink);
    }

    /// The name of a foe that has fallen.
    fn fallen(&self, grid: &mut Grid, frame: Ink) {
        paint::border(grid, (6, 1), (9, 3), frame);
        self.say(grid, Ink::ASH);
    }

    fn say(&self, grid: &mut Grid, ink: Ink) {
        let width = letters(&self.foe.name).count() as i32;
        let x = 6 + (9 - width) / 2;
        grid.say(x, 2, &self.foe.name, ink, Ink::BLACK);
    }

    /// Below the foe: the life it has left and what it has lost.
    fn numbers(&self, grid: &mut Grid, left: u64) {
        let dealt = self.fight.life - left;
        for (y, sign, number, ink) in [(12, '♡', left, Ink::WINE), (13, '₲', dealt, Ink::BLUE)]
        {
            let number = format!("{sign}{:>3}", number.min(MOST));
            grid.say(10, y, &number, ink, Ink::BLACK);
        }
    }

    fn pose(&self, t: usize) -> &Art {
        &self.foe.poses[t / self.foe.every % self.foe.poses.len()]
    }

    /// The foe at an hour of a day, and the blow it takes.
    fn foe_at(&self, grid: &mut Grid, turn: &Turn, hour: usize, t: usize) {
        let is_hit = turn.blow > 0 && LANDS.contains(&hour);
        let is_shaken = turn.is_critical && is_hit;
        let age = hour.wrapping_sub(LANDS.start);
        let manner = self.manner().filter(|_| is_hit);
        match self.pose(t) {
            pose if is_shaken && self.is_gold(turn) => {
                self.stand(grid, &lit(pose, Ink::GOLD), (age as i32, 0), t);
            }
            pose if is_shaken && age == 0 => self.stand(grid, &white(pose), (0, 0), t),
            pose if is_shaken => self.stand(grid, pose, (1, 0), t),
            pose if manner == Some(Manner::Flares) => self.stand(grid, &white(pose), (0, 0), t),
            pose => self.stand(grid, pose, look::thrown(manner, age), t),
        }
        // A blow puts the aura out for a moment, so that all of it is seen, and its number.
        if !is_hit && !(turn.is_critical && UP.contains(&hour)) {
            self.aura(grid, self.pose(t), t);
        }
        if manner == Some(Manner::Sheds) {
            look::sheds(grid, HEART, self.foe.ink, age);
        }
        if turn.is_critical && UP.contains(&hour) {
            burst(grid, hour - UP.start);
            if self.is_gold(turn) {
                stars(grid, hour - UP.start);
            }
        }
        let number = format!("-{}", u64::from(turn.blow).min(MOST));
        if turn.is_critical && (LANDS.start..LANDS.end + 1).contains(&hour) {
            let ink = if self.is_gold(turn) {
                Ink::GOLD
            } else {
                Ink::WHITE
            };
            grid.say(10, 6, &format!("{number}!"), ink, Ink::BLACK);
        } else if is_hit {
            grid.put(HEART.0, HEART.1, '✕', Ink::WHITE, Ink::BLACK);
            grid.say(10, 6, &number, Ink::GOLD, Ink::BLACK);
        }
    }

    /// Draws a pose on the altar, so many cells to the right and down, with what the foe brings.
    fn stand(&self, grid: &mut Grid, pose: &Art, (right, down): (i32, i32), t: usize) {
        let (left, top) = corner(pose);
        art(grid, pose, (left + right, top + down), self.scope, t);
        for one in &self.foe.art {
            art(grid, one, (0, 0), self.scope, t);
        }
    }

    /// The aura of the foe that stands on the altar in a pose.
    fn aura(&self, grid: &mut Grid, pose: &Art, t: usize) {
        let cells = self.pieces(pose).into_iter();
        let cells = cells.map(|(x, y, ..)| (x, y)).collect();
        look::aura(grid, &cells, self.fight.look.might, t);
    }

    /// What there is so many moments `after` the end of the fight.
    fn over(&self, grid: &mut Grid, t: usize, after: usize) {
        let blink = blink(t);
        // Where each of the party is.
        let place: fn(usize, usize) -> (i32, i32) = match self.fight.chapter {
            Chapter::Triumph => {
                self.fallen(grid, Ink::GOLD);
                self.shatter(grid, after, t);
                if let Some(after) = after.checked_sub(7) {
                    look::loot(grid, &self.fight.look.loot, after);
                }
                if after >= 5 {
                    grid.put(8, 8, '★', blink, Ink::BLACK);
                }
                word(grid, "Triumph", blink);
                |i, after| (STAND[i], FLOOR - i32::from((after / 3 + i) % 2 == 0))
            }
            Chapter::Retreat | Chapter::Rest => {
                self.name(grid, self.foe.ink, t);
                self.stand(grid, self.pose(t), (0, 0), t);
                self.aura(grid, self.pose(t), t);
                word(grid, "Retreat", Ink::CREAM);
                |i, after| (STAND[i] - after.saturating_sub(2) as i32 / 3, FLOOR)
            }
            Chapter::Victory => {
                self.fallen(grid, Ink::STONE);
                self.crumble(grid, after, t);
                if let Some(after) = after.checked_sub(9) {
                    look::loot(grid, &self.fight.look.loot, after);
                }
                if after >= 7 {
                    grid.put(8, 8, '★', blink, Ink::BLACK);
                }
                word(grid, "Won", Ink::GOLD);
                // One after the other they jump, once.
                |i, after| {
                    let jumps = (8 + 3 * i..11 + 3 * i).contains(&after);
                    (STAND[i], FLOOR - i32::from(jumps))
                }
            }
        };
        for (i, &(glyph, ink)) in self.party.iter().enumerate() {
            let (x, y) = place(i, after);
            // Behind the wall there is nobody to see.
            if x >= STAND[0] {
                let walks = self.fight.chapter == Chapter::Retreat && after >= 5;
                let step = walks && (after + i) / 2 % 2 == 0;
                paint::creature(grid, x, y, glyph, ink, step);
            }
        }
        let left = self.fight.turns[6].life;
        self.numbers(grid, left);
    }

    /// The foe bursts: first a flash, then its pieces fly away from its middle.
    fn shatter(&self, grid: &mut Grid, after: usize, t: usize) {
        let pose = self.pose(t);
        if after == 0 {
            return art(grid, &white(pose), corner(pose), self.scope, t);
        }
        let away = after as i32;
        for (x, y, glyph, ink) in self.pieces(pose) {
            // The further it is from the middle the faster it goes; what is on it goes up.
            let x = x + (x - HEART.0) * away + i32::from(x == HEART.0) * (y - 8).signum();
            let y = y + (y - 9) * away / 2;
            if away <= 5 && (3..=12).contains(&x) && (4..=9).contains(&y) {
                let glyph = if away < 3 { glyph } else { '∙' };
                grid.put(x, y, glyph, ink, Ink::BLACK);
            }
        }
    }

    /// The foe goes grey, then to pieces from its head down.
    fn crumble(&self, grid: &mut Grid, after: usize, t: usize) {
        let pose = self.pose(t);
        let (_, top) = corner(pose);
        for (x, y, glyph, _) in self.pieces(pose) {
            let late = paint::chance(5, 0, x, y) * 2.0;
            let gone = 2.0 + f64::from(y - top) + late;
            let after = after as f64;
            if after < gone {
                grid.put(x, y, glyph, Ink::ASH, Ink::BLACK);
            } else if after < gone + 1.0 {
                grid.put(x, y, '∙', Ink::STONE, Ink::BLACK);
            }
        }
    }

    /// The cells of a pose, on the screen.
    fn pieces(&self, pose: &Art) -> Vec<(i32, i32, char, Ink)> {
        let (left, top) = corner(pose);
        let mut pieces = Vec::new();
        for (y, row) in (top..).zip(&pose.rows) {
            for (x, mark) in (left..).zip(row).filter(|(_, mark)| mark.glyph != ' ') {
                pieces.push((x, y, mark.glyph, self.scope.tint(&mark.ink)));
            }
        }
        pieces
    }

    /// The foe asleep in its room, and the party that lets it be.
    fn asleep(&self, t: usize) -> Grid {
        let mut grid = self.empty(t);
        days(&mut grid, &self.fight.turns, 7);
        self.name(&mut grid, Ink::ASH, t);
        let pose = sleeping(&self.foe.poses[0], |ink| ink.clone());
        self.stand(&mut grid, &pose, (0, 0), t);
        self.aura(&mut grid, &pose, t);
        // Beside its head, whatever its width.
        let columns = self.pieces(&pose).into_iter().map(|(x, ..)| x + 1);
        let beside = columns.max().unwrap_or(HEART.0);
        snore(&mut grid, (beside, 6), t);
        for (i, &(glyph, ink)) in self.party.iter().enumerate() {
            let step = super::steps(t, i, 3, i * 5);
            paint::creature(&mut grid, STAND[i], FLOOR, glyph, ink, step);
        }
        word(&mut grid, "Rest", Ink::CREAM);
        self.numbers(&mut grid, self.fight.turns[6].life);
        grid
    }
}

/// Where the top left corner of a pose goes, on the altar.
fn corner(pose: &Art) -> (i32, i32) {
    let (columns, rows) = pose.size();
    (8 - columns as i32 / 2, 10 - rows as i32)
}

/// The ink of what shines.
fn blink(t: usize) -> Ink {
    if t % 2 == 0 { Ink::GOLD } else { Ink::CREAM }
}

/// A pose all in one light, as at a great blow.
fn white(pose: &Art) -> Art {
    lit(pose, Ink::WHITE)
}

fn lit(pose: &Art, ink: Ink) -> Art {
    let mut pose = pose.clone();
    pose.flicker.clear();
    for mark in pose.rows.iter_mut().flatten() {
        mark.ink = Tint::Ink(ink);
    }
    pose
}

/// A pose with its eyes closed, in other inks.
pub fn sleeping(pose: &Art, ink: impl Fn(&Tint) -> Tint) -> Art {
    let mut pose = pose.clone();
    for mark in pose.rows.iter_mut().flatten() {
        mark.ink = ink(&mark.ink);
        if ['◉', '•'].contains(&mark.glyph) {
            mark.glyph = '─';
        }
    }
    pose
}

/// The breath of who sleeps, which goes up from a cell.
pub fn snore(grid: &mut Grid, (x, y): (i32, i32), t: usize) {
    let (dx, dy, glyph, ink) = match t % 24 / 6 {
        0 => (0, 0, 'z', Ink::STONE),
        1 => (1, -1, 'z', Ink::KHAKI),
        2 => (0, -2, 'Z', Ink::CREAM),
        _ => return,
    };
    let (x, y) = (x + dx, y + dy);
    // Over a hill it has the hill behind it.
    let ground = match grid.get(x, y) {
        Some(cell) if Some(cell.glyph) == shape('█').map(|shape| shape.index) => cell.ink,
        _ => Ink::BLACK,
    };
    grid.put(x, y, glyph, ink, ground);
}

/// The great blow of the best day, moment by moment: it grows, and goes out.
fn burst(grid: &mut Grid, age: usize) {
    let ((x, y), rays) = (
        HEART,
        [('╲', -1, -1), ('╱', 1, -1), ('╱', -1, 1), ('╲', 1, 1)],
    );
    let far = age as i32;
    for (ray, dx, dy) in rays {
        let (glyph, ink) = match age {
            1 => ('✕', Ink::GOLD),
            2 => (ray, Ink::CREAM),
            3 => ('∙', Ink::GOLD),
            _ => continue,
        };
        // Below there is the altar, which it does not reach.
        grid.put(x + dx * far, (y + dy * far).min(9), glyph, ink, Ink::BLACK);
        if age == 2 {
            grid.put(x + dx, y + dy, '✕', Ink::GOLD, Ink::BLACK);
        }
    }
    if age == 1 || age == 2 {
        grid.put(x, y, '✕', Ink::WHITE, Ink::BLACK);
    }
}

/// The stars that fly out of a blow of gold, moment by moment, beyond its rays.
fn stars(grid: &mut Grid, age: usize) {
    let far = 1 + age as i32;
    for (dx, dy) in [(-1, -1), (1, -1), (-1, 0), (1, 0), (0, -1)] {
        let (x, y) = (HEART.0 + dx * far, HEART.1 + dy * far);
        let ink = if age % 2 == 0 { Ink::GOLD } else { Ink::CREAM };
        grid.put(x, y, if age < 3 { '★' } else { '∙' }, ink, Ink::BLACK);
    }
}

/// The one word below the party.
fn word(grid: &mut Grid, word: &str, ink: Ink) {
    let x = 5 - word.len() as i32 / 2;
    grid.say(x, 14, word, ink, Ink::BLACK);
}

/// Draws the days as the seven rooms of a map, with a light in the one of today and a trace in
/// those where a blow was struck.
fn days(grid: &mut Grid, turns: &[Turn; 7], today: usize) {
    for (day, turn) in turns.iter().enumerate() {
        let ground = match day.cmp(&today) {
            Ordering::Equal => Ink::TEAL,
            Ordering::Less if turn.blow > 0 => Ink::ASH,
            _ => Ink::BLACK,
        };
        let (x, y) = (1 + day as i32 % 4, 1 + day as i32 / 4);
        grid.put(x, y, '🭽', Ink::KHAKI, ground);
    }
    // Each room has a line above and one on its left; these are the last on the right and below.
    grid.put(5, 1, '▏', Ink::KHAKI, Ink::BLACK);
    grid.put(4, 2, '🭽', Ink::KHAKI, Ink::BLACK);
    grid.say(1, 3, "▔▔▔", Ink::KHAKI, Ink::BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::encode::encode;
    use crate::kinds::check;
    use crate::kinds::tests::{looks, party, profile, save, says};
    use crate::paint::tests::cell;
    use crate::screen::Library;
    use crate::story::fight::fight;
    use crate::story::fight::tests::{TODAY, after};
    use std::fs;

    const WEEK: [u32; 7] = [23, 0, 0, 0, 71, 40, 3];

    /// The fight of the hero and so many agents with a foe in these days, after weeks of `typical`
    /// contributions.
    fn told(foe: &str, typical: u32, week: [u32; 7], agents: usize) -> (Fight, Scene) {
        let library = Library::load(None).unwrap();
        let foe = &library.foes[foe];
        let arena = &library.fights[&foe.arena];
        let fight = fight(&after(typical, week), TODAY, &[4, 9][..agents]);
        let snapshot = Snapshot::example();
        let scene = draw(arena, foe, &fight, &party(agents), &profile(&snapshot));
        (fight, scene)
    }

    fn scene(foe: &str, week: &[u32; 7]) -> Scene {
        told(foe, 0, *week, 2).1
    }

    /// Whether the numbers beside the party are these.
    fn counts(grid: &Grid, life: u32, dealt: u32) -> bool {
        says(grid, 10, 12, &format!("♡{life:>3}"), Ink::WINE)
            && says(grid, 10, 13, &format!("₲{dealt:>3}"), Ink::BLUE)
    }

    fn rests(grid: &Grid) -> bool {
        says(grid, 3, 14, "Rest", Ink::ASH)
    }

    fn strikes(grid: &Grid) -> bool {
        says(grid, 3, 14, "Merge", Ink::GOLD)
    }

    /// Whether one of the party stands in a cell.
    fn stands(grid: &Grid, who: usize, x: i32, y: i32) -> bool {
        let (glyph, ink) = party(2)[who];
        grid.get(x, y) == cell(glyph, ink, Ink::BLACK)
    }

    #[test]
    fn hits_take_the_whole_life() {
        let (fight, Scene { frames }) = told("bug", 0, WEEK, 2);
        let mut dealt = 0;
        for (t, grid) in frames[..70].iter().enumerate() {
            let (blow, hour) = (WEEK[t / 10], t % 10);
            if hour == 5 {
                dealt += blow;
            }
            assert!(counts(grid, 137 - dealt, dealt), "{t}");
            assert!(
                if blow == 0 {
                    rests(grid)
                } else {
                    strikes(grid)
                },
                "{t}"
            );
            // The blow is seen as it lands, and that of the best day is larger.
            let lands = blow > 0 && (hour == 4 || hour == 5);
            assert_eq!(says(grid, 8, 7, "✕", Ink::WHITE), lands, "{t}");
            let is_best = blow == 71 && (4..=6).contains(&hour);
            assert_eq!(says(grid, 10, 6, "-71!", Ink::WHITE), is_best, "{t}");
            let number = format!("-{blow}");
            let is_said = says(grid, 10, 6, &number, Ink::GOLD);
            assert_eq!(is_said, lands && blow != 71, "{t}");
            // Whoever strikes is up in the air, and comes down again.
            for (who, x) in [(0, 2), (1, 4), (2, 6)] {
                let is_up = fight.turns[t / 10].striker == Some(who) && (3..7).contains(&hour);
                assert!(stands(grid, who, x, 12 - i32::from(is_up)), "{t}: {who}");
            }
        }
        assert!(counts(&frames[0], 137, 0) && counts(&frames[69], 0, 137));
    }

    #[test]
    fn whoever_the_foe_hits_staggers_for_a_moment_and_stands_again() {
        // Two is less than a seventh of 21.
        let (fight, Scene { frames }) = told("bug", 21, [9, 0, 2, 5, 5, 0, 5], 2);
        for (t, grid) in frames[..70].iter().enumerate() {
            let turn = &fight.turns[t / 10];
            assert_eq!(turn.staggers.is_some(), t / 10 == 2);
            for (who, x) in [(0, 2), (1, 4), (2, 6)] {
                let is_hit = turn.staggers == Some(who) && t % 10 >= 8;
                let cross = grid.get(x, 12) == cell('✕', Ink::PINK, Ink::BLACK);
                assert_eq!(cross, is_hit, "{t}: {who}");
            }
        }
        let end = frames.last().unwrap();
        assert!(
            (0..3).all(|who| stands(end, who, STAND[who], 12) || stands(end, who, STAND[who], 11))
        );
    }

    #[test]
    fn each_chapter_ends_in_its_own_way() {
        let end = |typical, week| told("bug", typical, week, 2).1.frames.pop().unwrap();
        let foe = |grid: &Grid| grid.get(8, 9) == cell('▓', Ink::WINE, Ink::BLACK);
        let star = |grid: &Grid| {
            [Ink::GOLD, Ink::CREAM]
                .map(|ink| cell('★', ink, Ink::BLACK))
                .contains(&grid.get(8, 8))
        };
        let there =
            |grid: &Grid, who: usize| [11, 12].iter().any(|&y| stands(grid, who, STAND[who], y));

        let triumph = end(20, [0, 9, 0, 9, 0, 9, 9]);
        assert!(star(&triumph) && !foe(&triumph) && counts(&triumph, 0, 36));
        let victory = end(40, [0, 9, 0, 9, 0, 9, 9]);
        assert!(star(&victory) && !foe(&victory) && counts(&victory, 0, 36));
        assert!(says(&victory, 4, 14, "Won", Ink::GOLD));
        let is_triumph = |ink| says(&triumph, 2, 14, "Triumph", ink);
        assert!(is_triumph(Ink::GOLD) || is_triumph(Ink::CREAM));
        for who in 0..3 {
            assert!(there(&triumph, who) && there(&victory, who));
        }
        let retreat = end(100, [0, 9, 0, 9, 0, 9, 9]);
        assert!(!star(&retreat) && foe(&retreat) && counts(&retreat, 4, 36));
        assert!(says(&retreat, 2, 14, "Retreat", Ink::CREAM));
        assert!((0..3).all(|who| !there(&retreat, who)));
        // They were all there when it was decided.
        let (_, Scene { frames }) = told("bug", 100, [0, 9, 0, 9, 0, 9, 9], 2);
        assert!((0..3).all(|who| there(&frames[70], who)));
    }

    #[test]
    fn the_foe_falls_on_the_last_active_day_while_the_others_go_by() {
        let (_, Scene { frames }) = told("bug", 0, [5, 5, 0, 0, 0, 0, 0], 2);
        assert_eq!(frames.len(), 70);
        assert!(strikes(&frames[19]) && counts(&frames[19], 0, 10));
        assert!(
            frames[20..]
                .iter()
                .all(|grid| says(grid, 4, 14, "Won", Ink::GOLD))
        );
        assert_eq!(frames[45].get(1, 2), cell('🭽', Ink::KHAKI, Ink::TEAL));
        assert_eq!(
            told("bug", 0, [0, 0, 0, 0, 0, 5, 0], 2).1.frames.len(),
            60 + END
        );
        assert_eq!(
            told("bug", 0, [0, 0, 0, 0, 0, 0, 5], 2).1.frames.len(),
            70 + END
        );
    }

    #[test]
    fn in_a_week_of_rest_the_foe_sleeps() {
        for week in [[0; 7], [0, 0, 1, 0, 0, 0, 0]] {
            let (_, Scene { frames }) = told("bug", 100, week, 2);
            for (t, grid) in frames.iter().enumerate() {
                assert_eq!(grid.get(8, 7), cell('─', Ink::GOLD, Ink::BLACK), "{t}");
                assert!(says(grid, 3, 14, "Rest", Ink::CREAM), "{t}");
                assert!((0..3).all(|who| stands(grid, who, STAND[who], 12)), "{t}");
            }
            assert!(says(&frames[0], 10, 6, "z", Ink::STONE));
        }
    }

    #[test]
    fn the_breath_of_a_foe_does_not_cover_it() {
        for (name, foe) in Library::load(None).unwrap().foes {
            let (_, Scene { frames }) = told(&name, 0, [0; 7], 2);
            let (left, top) = corner(&foe.poses[0]);
            let breath = ['z', 'Z'].map(|c| shape(c).unwrap().index);
            for (t, grid) in frames.iter().enumerate() {
                for (y, row) in (top..).zip(&foe.poses[0].rows) {
                    for (x, _) in (left..).zip(row) {
                        let glyph = grid.get(x, y).unwrap().glyph;
                        assert!(!breath.contains(&glyph), "{name}, {t}: {x}, {y}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_days_light_up_one_by_one() {
        let Scene { frames } = scene("bug", &WEEK);
        for (t, grid) in frames.iter().enumerate() {
            for (day, blow) in WEEK.into_iter().enumerate() {
                let ground = match () {
                    _ if day == t / 10 => Ink::TEAL,
                    _ if day < t / 10 && blow > 0 => Ink::ASH,
                    _ => Ink::BLACK,
                };
                let (x, y) = [(1, 1), (2, 1), (3, 1), (4, 1), (1, 2), (2, 2), (3, 2)][day];
                assert_eq!(grid.get(x, y), cell('🭽', Ink::KHAKI, ground), "{t}, {day}");
            }
        }
    }

    #[test]
    fn every_foe_stands_in_its_room() {
        let library = Library::load(None).unwrap();
        // The row of the name and those of the foe, in the middle of a day of rest.
        let expected = [
            (
                "backlog",
                [
                    "│🭽🭽🭽🭽 │Backlog││",
                    "││ │▥▥    ▥▥│ ││",
                    "││🮏│  ◢▤█▤◣ │ ││",
                    "││🮎 ▥ ▼▼▼▼▼  🝚││",
                    "││🮎 ∙• ◉ ◉ •▥ ││",
                    "│ 🮎   █▤█▤█    │",
                ],
            ),
            (
                "bug",
                [
                    "│🭽🭽🭽🭽 │  Bug  ││",
                    "││ │        │ ││",
                    "││🮏│   \\ /  │ ││",
                    "││🮎    ◢◉◣   🝚││",
                    "││🮎 ∙• ─█─ •  ││",
                    "│ 🮎    ◥▓◤     │",
                ],
            ),
            (
                "clash",
                [
                    "│🭽🭽🭽🭽 │ Clash ││",
                    "││ │∘       │ ││",
                    "││🮏│  ◢◣ ◢◣ │ ││",
                    "││🮎   ◉█ █◉  🝚││",
                    "││🮎\"∙• █ █ •\" ││",
                    "│ 🮎    ╚✕╝     │",
                ],
            ),
            (
                "depends",
                [
                    "│🭽🭽🭽🭽 │Depends││",
                    "││ │╲   │ ╱ │ ││",
                    "││🮏│    │   │ ││",
                    "││🮎   ┌◢█◣┐  🝚││",
                    "││🮎♣∙•│◉█◉│•♣ ││",
                    "│ 🮎   ∙▼ ▼∙    │",
                ],
            ),
            (
                "flaky",
                [
                    "│🭽🭽🭽🭽 │ Flaky ││",
                    "││ │        │ ││",
                    "││🮏│   ◢█◣  │ ││",
                    "││🮎    •█•   🝚││",
                    "││🮎 ∙• ▓██ •  ││",
                    "│ 🮎    ▼ ▼     │",
                ],
            ),
            (
                "leak",
                [
                    "│🭽🭽🭽🭽 │ Leak  ││",
                    "││ │╗       │ ││",
                    "││🮏│║ ∘██🬽  │ ││",
                    "││🮎 ∙ █••█   🝚││",
                    "││🮎 ∙•████ •⟎ ││",
                    "│ 🮎   ⬓█⬓█     │",
                ],
            ),
            (
                "legacy",
                [
                    "│🭽🭽🭽🭽 │Legacy ││",
                    "│╔═╗        ╔═╗│",
                    "│║▥║    ♖  ⟁║▥║│",
                    "│║▥║   🭋☠🭀  ║▥║│",
                    "│◢█◣   ╚═╝  ◢█◣│",
                    "│█+█   🭅✕🭐  █+█│",
                ],
            ),
            (
                "loop",
                [
                    "│🭽🭽🭽🭽 │ Loop  ││",
                    "│║∙║        ┬─┬│",
                    "│║ ║  ◢██▓◣ ⊤ ⟎│",
                    "│║▒║  █   █    │",
                    "│◢█◣  ▓   •    │",
                    "│█▀▀◣ ◥█▓█♦ ▄▄▄│",
                ],
            ),
            (
                "null",
                [
                    "│🭽🭽🭽🭽 │ Null  ││",
                    "│╔═╗        ╔═╗│",
                    "│║▥║  🭽   🭾 ║▥║│",
                    "│║▥║  ▏◉ ◉  ║▥║│",
                    "│◢█◣      ▕ ◢█◣│",
                    "│█+█  🭼▁ ▁  █+█│",
                ],
            ),
            (
                "overdue",
                [
                    "│🭽🭽🭽🭽 │Overdue││",
                    "│╔═╗        ╔═╗│",
                    "│║▥║   ▲ ⋱  ║▥║│",
                    "│║▥║  🭋☠🭀│  ║▥║│",
                    "│◢█◣  ◢▓◣│  ◢█◣│",
                    "│█+█  ▼ ▼│  █+█│",
                ],
            ),
            (
                "relapse",
                [
                    "│🭽🭽🭽🭽 │Relapse││",
                    "│║∙║        ┬─┬│",
                    "│║ ║  ◣▲ ▲◢ ⊤ ⟎│",
                    "│║▒║  ▓◉█◉▓    │",
                    "│◢█◣⟁  ◥▼◤  ⟁  │",
                    "│█▀▀◣  ◢▤◣  ▄▄▄│",
                ],
            ),
            (
                "tangle",
                [
                    "│🭽🭽🭽🭽 │Tangle ││",
                    "│║∙║⚱     ⚱⊶┬─┬│",
                    "│║ ║   ◉ ◉  ⊤ ⟎│",
                    "│║▒║   ║╔╝     │",
                    "│◢█◣   ╠╬╣     │",
                    "│█▀▀◣  ╚╬╗  ▄▄▄│",
                ],
            ),
            (
                "timeout",
                [
                    "│🭽🭽🭽🭽 │Timeout││",
                    "││ │        │ ││",
                    "││🮏│  ◥•█•◤ │ ││",
                    "││🮎    ◥█◤   🝚││",
                    "││🮎 ∙• ◢∙◣ •  ││",
                    "│ 🮎   ◢█▄█◣    │",
                ],
            ),
            (
                "zombie",
                [
                    "│🭽🭽🭽🭽 │Zombie ││",
                    "│╔═╗        ╔═╗│",
                    "│║▥║        ║▥║│",
                    "│║▥║        ║▥║│",
                    "│◢█◣    ▄▄▄ ◢█◣│",
                    "│█+█  ▄▓•█• █+█│",
                ],
            ),
        ];
        assert!(library.foes.keys().eq(expected.iter().map(|one| one.0)));
        for (foe, [name, a, b, c, d, e]) in expected {
            println!("{foe}");
            let [above, below, floor] = match library.foes[foe].arena.as_str() {
                "forge" => ["│▔▔▔▔──  ──▔▔▔▔│", "│█⟁⟁█◥█████◤█═█│", "│█▒▒█ ◢███◣ ███│"],
                "crypt" => ["│▔▔▔╲      ╱▔▔▔│", "│███◢▄▄▄▄▄▄◣███│", "│▓▓▓█▒▒☥☥▒▒█▓▓▓│"],
                _ => ["│⋱╲ ──    ── ╱⋰│", "│  🭈🭆🮎▔▔🮎▔▔🭑🬽  │", "│🭈🭆██▒▒▒▒▒▒██🭑🬽│"],
            };
            let rows = [
                "┌──────────────┐",
                "│🭽🭽🭽🭽▏┌───────┐│",
                name,
                "│▔▔▔  └───────┘│",
                above,
                a,
                b,
                c,
                d,
                e,
                below,
                floor,
                "││⚇ ⌤ 🕱  │♡114││",
                "││¨ ˆ ˆ  │₲ 23││",
                "││ Rest  │    ││",
                "└──────────────┘",
            ];
            looks(&scene(foe, &WEEK).frames[15], rows);
        }
    }

    #[test]
    fn the_sand_of_timeout_does_not_come_back() {
        // Less than two fifths of a usual week: the foe stands to the end.
        let (fight, Scene { frames }) = told("timeout", 100, [5, 5, 5, 5, 5, 5, 5], 2);
        assert_eq!(
            (fight.chapter, frames.len()),
            (Chapter::Retreat, 7 * DAY + END)
        );
        let sand = |t: usize| [6, 9].map(|y| frames[t].get(8, y).unwrap().ink == Ink::GOLD);
        assert_eq!(sand(0), [true, false]);
        for t in 7 * DAY - 3..7 * DAY + END {
            assert_eq!(sand(t), [false, true], "{t}");
        }
    }

    #[test]
    fn foes_and_their_room_have_their_inks() {
        for (foe, t, x, y, glyph, ink, ground) in [
            ("bug", 15, 6, 1, '┌', Ink::STONE, Ink::BLACK),
            ("bug", 15, 9, 2, 'B', Ink::WINE, Ink::BLACK),
            ("bug", 15, 1, 4, '⋱', Ink::NAVY, Ink::BLACK),
            ("bug", 15, 2, 7, '🮎', Ink::NAVY, Ink::BLACK),
            ("bug", 15, 5, 8, '•', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 5, 10, '🮎', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 4, 11, '█', Ink::ASH, Ink::BLACK),
            ("bug", 15, 5, 11, '▒', Ink::DUSK, Ink::ASH),
            ("bug", 15, 9, 14, '│', Ink::ASH, Ink::BLACK),
            ("bug", 15, 8, 7, '◉', Ink::GOLD, Ink::BLACK),
            // A pebble grows every other day.
            ("bug", 5, 11, 8, '∙', Ink::DUSK, Ink::BLACK),
            ("bug", 15, 11, 8, '•', Ink::DUSK, Ink::BLACK),
            // The light of Flaky goes out.
            ("flaky", 3, 9, 7, '•', Ink::BLACK, Ink::ICE),
            ("flaky", 15, 9, 7, '•', Ink::PINK, Ink::DUSK),
            ("flaky", 30, 9, 7, '•', Ink::BLACK, Ink::ICE),
            // The flame of Legacy jumps.
            ("legacy", 3, 11, 7, '⟁', Ink::PINK, Ink::INK),
            ("legacy", 3, 11, 6, ' ', Ink::BLACK, Ink::BLACK),
            ("legacy", 13, 11, 6, '⟁', Ink::WINE, Ink::INK),
            ("legacy", 13, 11, 7, ' ', Ink::BLACK, Ink::BLACK),
            // The bubble of Leak is above its head, then bites it.
            ("leak", 0, 7, 5, '∘', Ink::MOSS, Ink::BLACK),
            ("leak", 0, 7, 6, '█', Ink::GREEN, Ink::BLACK),
            ("leak", 3, 7, 5, ' ', Ink::BLACK, Ink::BLACK),
            ("leak", 3, 7, 6, '∘', Ink::MOSS, Ink::BLACK),
            ("leak", 0, 7, 7, '•', Ink::BLACK, Ink::GREEN),
            ("depends", 15, 8, 6, '│', Ink::ASH, Ink::BLACK),
            // The sand of Timeout runs out with the week.
            ("timeout", 3, 8, 6, '█', Ink::GOLD, Ink::BLACK),
            ("timeout", 63, 8, 6, '█', Ink::TEAL, Ink::BLACK),
            ("timeout", 63, 8, 8, '█', Ink::GOLD, Ink::BLACK),
            // The fire of the forge changes each day.
            ("loop", 3, 2, 10, '⟁', Ink::GOLD, Ink::BLACK),
            ("loop", 13, 2, 10, '⟁', Ink::PINK, Ink::BLACK),
        ] {
            let grid = &scene(foe, &WEEK).frames[t];
            assert_eq!(
                grid.get(x, y),
                cell(glyph, ink, ground),
                "{foe}, {t}: {x}, {y}"
            );
        }
    }

    #[test]
    fn every_foe_has_its_inks_and_its_name_too() {
        // One row of each foe, as the approved screens have it: its place, glyphs and inks.
        for (foe, name, ink, (x, y), glyphs, inks) in [
            ("backlog", "Backlog", Ink::GOLD, (6, 6), "◢▤█▤◣", "wwgww"),
            ("bug", "Bug", Ink::WINE, (7, 7), "◢◉◣", "rgP"),
            ("clash", "Clash", Ink::GREEN, (6, 7), "◉█ █◉", "gv Gg"),
            ("depends", "Depends", Ink::VIOLET, (6, 7), "┌◢█◣┐", "uvvIu"),
            ("flaky", "Flaky", Ink::ICE, (7, 8), "▓██", "bee"),
            ("leak", "Leak", Ink::GREEN, (6, 8), "████", "GGmm"),
            ("legacy", "Legacy", Ink::VIOLET, (7, 7), "🭋☠🭀", "Iyv"),
            (
                "overdue",
                "Overdue",
                Ink::letter('u').unwrap(),
                (6, 8),
                "◢▓◣│",
                "uduw",
            ),
            ("relapse", "Relapse", Ink::WINE, (6, 7), "▓◉█◉▓", "rgPgr"),
            ("tangle", "Tangle", Ink::CREAM, (7, 7), "║╔╝", "ygg"),
            ("loop", "Loop", Ink::GREEN, (6, 9), "◥█▓█◤", "mmmmo"),
            ("null", "Null", Ink::KHAKI, (6, 7), "▏◉ ◉▕", "sv vs"),
            ("timeout", "Timeout", Ink::GOLD, (6, 9), "◢███◣", "ttttt"),
            ("zombie", "Zombie", Ink::GREEN, (6, 8), "▀▀▓█▓", "GGIII"),
        ] {
            let grid = &scene(foe, &WEEK).frames[3];
            let start = 6 + (9 - name.len() as i32) / 2;
            assert!(says(grid, start, 2, name, ink), "{foe}");
            for ((x, glyph), ink) in (x..).zip(glyphs.chars()).zip(inks.chars()) {
                let ink = Ink::letter(ink).unwrap_or(Ink::BLACK);
                assert_eq!(grid.get(x, y), cell(glyph, ink, Ink::BLACK), "{foe}, {x}");
            }
        }
    }

    #[test]
    fn a_blow_is_drawn_over_what_the_foe_brings() {
        // On even days the flame of Legacy is where the number of the blow goes.
        let Scene { frames } = scene("legacy", &WEEK);
        let flame = cell('⟁', Ink::PINK, Ink::INK);
        assert_eq!(frames[53].get(11, 6), flame);
        assert!(says(&frames[54], 10, 6, "-40", Ink::GOLD));
        assert!(says(&frames[55], 10, 6, "-40", Ink::GOLD));
        assert_eq!(frames[57].get(11, 6), flame);
    }

    #[test]
    fn a_flame_has_the_inks_it_was_approved_in() {
        let (legacy, relapse) = (scene("legacy", &WEEK), scene("relapse", &WEEK));
        for t in 0..70 {
            let ink = [Ink::WINE, Ink::PINK][t / 3 % 2];
            let y = [7, 6][t / 10 % 2];
            // There the number of a blow goes over it.
            if ![54, 55].contains(&t) {
                let shown = legacy.frames[t].get(11, y);
                assert_eq!(shown, cell('⟁', ink, Ink::INK), "{t}");
            }
            for x in [4, 12] {
                let shown = relapse.frames[t].get(x, 8);
                assert_eq!(shown, cell('⟁', Ink::WINE, Ink::BLACK), "{t}");
            }
        }
    }

    #[test]
    fn a_fight_begins_with_the_foe_whole() {
        let library = Library::load(None).unwrap();
        for (name, foe) in &library.foes {
            let first = &scene(name, &WEEK).frames[0];
            assert_eq!(first.get(1, 1), cell('🭽', Ink::KHAKI, Ink::TEAL));
            assert!(counts(first, 137, 0) && strikes(first));
            // All of its first pose is there, with its eyes open.
            let rows = &foe.poses[0].rows;
            for (y, row) in (10 - rows.len() as i32..).zip(rows) {
                let marks = (8 - row.len() as i32 / 2..).zip(row);
                for (x, mark) in marks.filter(|(_, mark)| mark.glyph != ' ') {
                    let ink = profile(&Snapshot::example()).tint(&mark.ink);
                    let expected = cell(mark.glyph, ink, mark.ground);
                    assert_eq!(first.get(x, y), expected, "{name}: {x}, {y}");
                }
            }
        }
    }

    #[test]
    fn every_foe_and_party_is_whole_in_every_chapter() {
        let foes = Library::load(None).unwrap().foes;
        let mut chapters = std::collections::BTreeSet::new();
        for foe in foes.keys() {
            for typical in [0, 20, 100, 1_000] {
                for agents in 0..=2 {
                    let (fight, scene) = told(foe, typical, [5, 0, 1, 9, 0, 14, 6], agents);
                    chapters.insert(fight.chapter);
                    check(&scene, &[]);
                }
            }
        }
        assert_eq!(chapters.len(), 4, "{chapters:?}");
    }

    #[test]
    fn a_number_over_999_has_no_room() {
        let scene = scene("bug", &[1_200, 0, 0, 0, 0, 0, 34]);
        check(&scene, &[]);
        let first = &scene.frames;
        assert!(counts(&first[0], 999, 0) && counts(&first[5], 34, 999));
        assert!(says(&first[4], 10, 6, "-999!", Ink::WHITE));
        assert!(counts(&first[69], 0, 999));
        check(&told("bug", 7, [u32::MAX; 7], 2).1, &[]);
    }

    /// The days are the invented ones of the tests; the numbers on the approved screens are others.
    #[test]
    #[ignore = "draws out/fight/*.ppm and *.gif, to be looked at"]
    fn pictures_of_every_fight() {
        fs::create_dir_all("out/fight").unwrap();
        for foe in Library::load(None).unwrap().foes.keys() {
            let Scene { frames } = scene(foe, &WEEK);
            for t in [0, 5, 13, 20, 31, 69] {
                save(&format!("out/fight/{foe}-{t}"), &frames[t]);
            }
            let gif = encode(&[frames]).unwrap();
            println!("{foe}: {} KB", gif.len() / 1024);
            fs::write(format!("out/fight/{foe}.gif"), gif).unwrap();
        }
    }

    #[test]
    fn the_best_day_of_eight_weeks_is_of_gold() {
        let library = Library::load(None).unwrap();
        let (arena, foe) = (&library.fights["altar"], &library.foes["bug"]);
        let snapshot = Snapshot::example();
        let (mut fight, plain) = told("bug", 7, [1, 0, 2, 1, 0, 1, 9], 2);
        fight.is_best = true;
        let gold = draw(arena, foe, &fight, &party(2), &profile(&snapshot));
        check(&gold, &[]);
        let (gold, plain) = (gold.frames, plain.frames);
        assert_eq!(gold.len(), plain.len());
        // Nothing changes before the last day, and after it only the room of that day on the map.
        assert!(gold[..6 * DAY] == plain[..6 * DAY]);
        for t in 6 * DAY..gold.len() {
            assert_eq!(gold[t].get(3, 2), cell('🭽', Ink::CREAM, Ink::GOLD), "{t}");
            let cells = (0..256).map(|at| (at % 16, at / 16));
            let other = cells.filter(|&(x, y)| gold[t].get(x, y) != plain[t].get(x, y));
            assert_eq!(other.count() > 1, t < 7 * DAY, "{t}");
        }
        let hit = &gold[6 * DAY + LANDS.start];
        assert!(says(hit, 10, 6, "-9!", Ink::GOLD));
        assert!(says(hit, 2, 14, "Record!", Ink::GOLD));
    }
}
