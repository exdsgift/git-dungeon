//! What the party meets in a room, moment by moment.

use crate::encounter::{Encounter, Meeting, WORDS_ROW};
use crate::grid::Grid;
use crate::palette::Ink;
use crate::screen::{Letter, Map};

/// How many moments a wall trembles before it opens.
pub const OPENS: usize = 6;

/// How many moments the chest that is a monster goes on biting, once it is open: the star is to be
/// seen too.
pub const BITES: usize = 8;

/// How many moments a heart stays.
const CARES: usize = 12;

/// How far behind the hero an animal walks for each of the party.
const APART: usize = 2;

/// The words of an encounter, once there is something to see of it: a stall and a fountain are in plain
/// sight, the others wait for the party.
pub fn words(grid: &mut Grid, meeting: &Meeting, since: Option<usize>) {
    let encounter = meeting.encounter;
    let is_seen = match encounter {
        Encounter::Merchant | Encounter::Fountain => true,
        Encounter::Secret => since.is_some_and(|since| since >= OPENS),
        Encounter::Mimic => since.is_some_and(|since| since >= super::room::OPENS),
        Encounter::Trap | Encounter::Animal => since.is_some(),
    };
    if is_seen {
        let words = encounter.words();
        grid.say(meeting.words, WORDS_ROW, words, Ink::CREAM, Ink::BLACK);
    }
}

/// Whether whoever is at this step of the way is in the air.
pub fn is_in_the_air(meeting: &Meeting, step: usize) -> bool {
    meeting.encounter == Encounter::Trap && (meeting.step..meeting.step + 2).contains(&step)
}

/// Draws an encounter at moment `t`, `since` so many moments from when the party met it, on the ground and
/// under the party: `way` is the way it walks, `reached` the step of the hero, `party` how many they are.
pub fn draw(
    grid: &mut Grid,
    meeting: &Meeting,
    map: &Map,
    way: &[(i32, i32)],
    (reached, party): (usize, usize),
    since: Option<usize>,
    t: usize,
) {
    let mut put = |x: i32, y: i32, c: char, ink: Ink| grid.put(x, y, c, ink, Ink::BLACK);
    match (meeting.encounter, &meeting.cells[..]) {
        (Encounter::Merchant, &[(x, y), ..]) => {
            for (dx, c) in (0..).zip("◢█◣".chars()) {
                put(x + dx, y, c, Ink::WINE);
                put(x + dx, y + 2, '▤', Ink::WOOD);
            }
            // The gem is sold for a coin.
            let (ware, ink) = match since {
                None => ('♦', Ink::VIOLET),
                Some(since @ ..8) if since / 2 % 2 == 0 => ('♦', Ink::CREAM),
                Some(..8) => ('♦', Ink::VIOLET),
                Some(_) => ('₲', Ink::GOLD),
            };
            put(x, y + 1, ware, ink);
            put(x + 1, y + 1, '⛑', Ink::CREAM);
            put(x + 2, y + 1, '⚱', Ink::CLAY);
        }
        (Encounter::Fountain, &[(x, y), ..]) => {
            let spray = ["⋰♣⋱", "∘♠∘"][t / 6 % 2];
            for (dx, c) in (0..).zip(spray.chars()) {
                put(x + dx, y, c, Ink::ICE);
            }
            // It does good to whoever passes.
            if since.is_some_and(|since| since < CARES) {
                put(x + 1, y, '♥', Ink::PINK);
            }
            for (dx, c) in (0..).zip("╘═╛".chars()) {
                put(x + dx, y + 2, c, Ink::KHAKI);
                put(x + dx, y + 1, '⬓', Ink::BLUE);
            }
            grid.put(x + 1, y + 1, '║', Ink::ICE, Ink::BLUE);
        }
        (Encounter::Trap, cells) => {
            for &(x, y) in cells {
                let (c, ink) = match since {
                    Some(_) => ('▲', Ink::ICE),
                    None => ('⸬', Ink::KHAKI),
                };
                put(x, y + 2, c, ink);
            }
        }
        (Encounter::Secret, &[(x, y), (mid_x, mid_y), (far_x, far_y)]) => match since {
            Some(since) if since >= OPENS => {
                put(mid_x, mid_y, '₲', Ink::GOLD);
                let ink = if t / 3 % 2 == 0 {
                    Ink::CREAM
                } else {
                    Ink::VIOLET
                };
                put(far_x, far_y, '♦', ink);
                let dust = if since < OPENS + 4 { '∘' } else { ' ' };
                put(x, y, dust, Ink::KHAKI);
            }
            Some(since) => {
                let c = if map.at(x, y - 1) == Letter::Wall {
                    '║'
                } else {
                    '═'
                };
                let ink = [Ink::CREAM, Ink::STONE][since / 2 % 2];
                put(x, y, c, ink);
            }
            None => {}
        },
        (Encounter::Animal, cells @ [home, ..]) => {
            let behind = reached.saturating_sub(party * APART);
            // Its own cells, then the way: one step for each of the party.
            let left = (meeting.step + 1).saturating_sub(behind);
            let (x, y) = match left {
                0 => (way[behind].0, way[behind].1 + 1),
                _ if left <= cells.len() => cells[cells.len() - left],
                _ => *home,
            };
            put(x, y, if since.is_some() { '☝' } else { '⩌' }, Ink::CREAM);
            let is_open = [Letter::Ground, Letter::Floor, Letter::Path].contains(&map.at(x, y - 1));
            if is_open && since.is_some_and(|since| since < CARES) {
                put(x, y - 1, '♥', Ink::PINK);
            }
        }
        _ => {}
    }
}
