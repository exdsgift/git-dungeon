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
        (Encounter::Animal, _) => {
            let (x, y) = animal(meeting, way, reached as i32 - (party * APART) as i32);
            put(x, y, if since.is_some() { '☝' } else { '⩌' }, Ink::CREAM);
            let is_open = [Letter::Ground, Letter::Floor, Letter::Path].contains(&map.at(x, y - 1));
            if is_open && since.is_some_and(|since| since < CARES) {
                put(x, y - 1, '♥', Ink::PINK);
            }
        }
        _ => {}
    }
}

/// Where the animal is when whoever comes last would be at a step of the way: in its own cell, then one cell at a
/// time to the feet of that way, and along with them.
fn animal(meeting: &Meeting, way: &[(i32, i32)], behind: i32) -> (i32, i32) {
    let feet = |step: usize| (way[step].0, way[step].1 + 1);
    let mut path = meeting.cells.clone();
    // From above it goes by where the heads are.
    if path.last() == Some(&(way[meeting.step].0, way[meeting.step].1 - 1)) {
        path.push(way[meeting.step]);
    }
    match behind - meeting.step as i32 {
        after @ 0.. => feet(meeting.step + after as usize),
        left => path[(path.len() as i32 + left).max(0) as usize],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dig;
    use crate::story::room::visit;

    #[test]
    fn an_animal_goes_one_cell_at_a_time() {
        let mut from = std::collections::BTreeSet::new();
        for seed in 0..60 {
            let room = dig::room_with(Encounter::Animal, seed, seed).unwrap();
            let (meeting, way) = (room.meeting.as_ref().unwrap(), visit(&room, 0).way);
            let cells: Vec<_> = (-9..way.len() as i32)
                .map(|behind| animal(meeting, &way, behind))
                .collect();
            assert_eq!(cells[0], meeting.cells[0], "{seed}");
            for pair in cells.windows(2) {
                let far = (pair[0].0 - pair[1].0).abs() + (pair[0].1 - pair[1].1).abs();
                assert!(far < 2, "{seed}: {pair:?}");
            }
            let ((x, y), (to_x, to_y)) = (meeting.cells[0], way[meeting.step]);
            from.insert(((x - to_x).signum(), (y - to_y - 1).signum()));
        }
        // From the left, the right, above and below.
        assert_eq!(from.len(), 4, "{from:?}");
    }
}
