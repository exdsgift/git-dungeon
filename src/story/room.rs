//! The visit of a room: the party walks in, stops by the chest and goes on.

use crate::screen::Room;

/// What the party does in a room.
#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    /// The cells it walks on, one step at a time.
    pub way: Vec<(i32, i32)>,
    /// The step where it stops by the chest.
    pub stop: usize,
    /// Whether it goes on after that. Where the way ends by the chest nobody leaves.
    pub leaves: bool,
    /// Whether a star comes out of the chest.
    pub star: bool,
    /// How many the project had, when a new one falls from above.
    pub falls: Option<u32>,
    /// Whether the party beats a skull, which stood for an issue that was closed.
    pub beats: bool,
}

/// The visit of `room` for a project with so many stars.
pub fn visit(room: &Room, stars: u32) -> Visit {
    let way = way(&room.path);
    let stop = stop(&way, room.chest);
    Visit {
        stop,
        leaves: stop + 1 < way.len(),
        star: stars > 0,
        falls: None,
        beats: false,
        way,
    }
}

/// The cells from the first point to the last, one step at a time. Between two points that are not
/// in line the way goes along the row first.
fn way(points: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut way = Vec::from_iter(points.first().copied());
    for &(to_x, to_y) in points {
        while let Some(&(x, y)) = way.last()
            && (x, y) != (to_x, to_y)
        {
            way.push(if x != to_x {
                (x + (to_x - x).signum(), y)
            } else {
                (x, y + (to_y - y).signum())
            });
        }
    }
    way
}

/// The step nearest to the chest, the first one among equals.
fn stop(way: &[(i32, i32)], (left, top): (i32, i32)) -> usize {
    let far = |&(_, &(x, y)): &(usize, &(i32, i32))| (x - left).abs() + (y - top).abs();
    way.iter()
        .enumerate()
        .min_by_key(far)
        .map_or(0, |(step, _)| step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Library;

    #[test]
    fn the_path_goes_straight_between_its_points() {
        let cells = way(&[(1, 7), (10, 7), (10, 14)]);
        let across = (1..=10).map(|x| (x, 7));
        let down = (8..=14).map(|y| (10, y));
        assert_eq!(cells, across.chain(down).collect::<Vec<_>>());
        // Out of line it goes along the row first, also backwards.
        let cells = way(&[(3, 9), (1, 7), (1, 7)]);
        assert_eq!(cells, [(3, 9), (2, 9), (1, 9), (1, 8), (1, 7)]);
    }

    #[test]
    fn the_party_stops_by_the_chest_and_goes_on_if_the_way_does() {
        let mut room = Library::load(None).unwrap().rooms["hold"].clone();
        room.path = vec![(1, 7), (14, 7)];
        // Two cells are as near: it stops at the first.
        room.chest = (5, 6);
        room.path.push((5, 7));
        let one = visit(&room, 0);
        assert_eq!((one.way[one.stop], one.stop, one.leaves), ((5, 7), 4, true));
        room.path = vec![(1, 7), (5, 7)];
        let one = visit(&room, 0);
        assert_eq!((one.stop, one.leaves), (4, false));
    }

    #[test]
    fn a_star_comes_out_only_if_the_project_has_some() {
        let room = &Library::load(None).unwrap().rooms["hold"];
        assert_eq!(
            [0, 1, 9].map(|stars| visit(room, stars).star),
            [false, true, true]
        );
    }
}
