//! A project as a room in the tunnels, which the party walks through.

use super::{Hero, Scene};
use crate::grid::Grid;
use crate::paint;
use crate::palette::Ink;
use crate::screen::{Letter, Room};
use crate::slots::{Pal, Scope};

/// How many moments the party stands by the chest.
const REST: usize = 20;

/// How many moments after they stop the chest opens.
const OPENS: usize = 3;

/// Where the minimap has its projects, in their order: the second row goes back.
const MINIMAP: [(i32, i32); 6] = [(1, 1), (2, 1), (3, 1), (3, 2), (2, 2), (1, 2)];

/// Draws the project of `scope` as `room`, with the hero and the first two of `pals` on their way
/// through it, from the moment they come in. It is the one at `place`, counted from 0, of the `of`
/// projects shown.
pub fn draw(
    room: &Room,
    scope: &Scope,
    pals: &[Pal],
    hero: &Hero,
    place: usize,
    of: usize,
) -> Scene {
    let frames = (0..way(&room.path).len() * 2 + REST).map(|t| {
        let mut grid = moment(room, scope, pals, hero, t);
        minimap(&mut grid, place, of);
        grid
    });
    Scene {
        frames: frames.collect(),
    }
}

/// The same scene as a loop of its own. The room comes out of the dark and goes back into it, which
/// hides the jump from the way out to the way in.
pub fn alone(room: &Room, mut scene: Scene) -> Scene {
    let last = scene.frames.len() - 1;
    for (t, share) in [(0, 0.65), (1, 0.3), (last, 0.5)] {
        paint::dark(&mut scene.frames[t], room.place.seed, share);
    }
    // Whoever turns animations off sees the first picture only: not the dark, but the open chest.
    let opens = stop(&way(&room.path), room.chest) * 2 + OPENS;
    scene.frames.rotate_left(opens);
    scene
}

fn moment(room: &Room, scope: &Scope, pals: &[Pal], hero: &Hero, t: usize) -> Grid {
    let place = &room.place;
    let (map, seed) = (&place.map, place.seed);
    let skulls = super::skulls(map, scope);
    let (left, top) = room.chest;
    // In the tunnels shadows fall straight down, and the party casts none.
    let shaded = skulls.iter().map(|&(spot, _)| spot).chain([room.chest]);
    let shaded = shaded.flat_map(|(x, y)| [(x, y), (x, y + 1)]).collect();

    let mut grid = Grid::new();
    paint::cave_water(&mut grid, &super::cells(map, Letter::Water), seed, t);
    paint::tunnel(&mut grid, map, seed);
    super::land(&mut grid, place, &shaded, t);

    let way = way(&room.path);
    let stop = stop(&way, room.chest);
    let stops = stop * 2;
    // Where the way ends by the chest nobody leaves.
    let is_here = t >= stops && (t < stops + REST || stop + 1 == way.len());
    let reached = match t {
        _ if is_here => stop,
        _ if t < stops => t / 2,
        _ => (t - REST) / 2,
    };
    let is_open = t >= stops + OPENS;
    let chest = if is_open { '⊔' } else { '⧇' };
    grid.put(left, top, chest, Ink::GOLD, Ink::BLACK);
    if is_open && is_here && scope.repo.is_some_and(|repo| repo.stars > 0) {
        let ink = if t % 2 == 0 { Ink::GOLD } else { Ink::CREAM };
        grid.put(left, top - 1, '★', ink, Ink::BLACK);
    }

    for (i, ((x, y), skull)) in skulls.into_iter().enumerate() {
        let step = t / 12 % 2 == i % 2 && (t + i * 4) / 5 % 2 == 0;
        paint::creature(&mut grid, x, y, skull, Ink::PINK, step);
    }
    let mut party = vec![(hero.glyph, hero.ink)];
    party.extend(pals.iter().take(2).map(|pal| (pal.glyph, pal.ink)));
    // Whoever is ahead is drawn later, over the others.
    for (i, (glyph, ink)) in party.into_iter().enumerate().rev() {
        if let Some(behind) = reached.checked_sub(i * 2) {
            let (x, y) = way[behind];
            let step = !is_here && (t + i * 3) / 5 % 2 == 0;
            paint::creature(&mut grid, x, y, glyph, ink, step);
        }
    }
    super::common(&mut grid, &place.common, scope, t);
    grid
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

/// Draws the six projects around this one: behind the party, here, and still dark.
fn minimap(grid: &mut Grid, place: usize, of: usize) {
    let (page, here) = (place / MINIMAP.len(), place % MINIMAP.len());
    let count = of.saturating_sub(page * MINIMAP.len()).min(MINIMAP.len());
    let shown = &MINIMAP[..count];
    for (x, y) in (1..=3).flat_map(|y| (1..=4).map(move |x| (x, y))) {
        // Each cell draws the lines above it and at its left; the last ones close the map.
        let (glyph, ground) = match shown.iter().position(|&cell| cell == (x, y)) {
            Some(project) if project < here => ('🭽', Ink::ASH),
            Some(project) if project == here => ('🭽', Ink::MOSS),
            Some(_) => ('🭽', Ink::BLACK),
            None if shown.contains(&(x - 1, y)) => ('▏', Ink::BLACK),
            None if shown.contains(&(x, y - 1)) => ('▔', Ink::BLACK),
            None => (' ', Ink::BLACK),
        };
        grid.put(x, y, glyph, Ink::KHAKI, ground);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Repo, Snapshot};
    use crate::encode::encode;
    use crate::kinds::check;
    use crate::kinds::tests::{HERO, pals, repo, save, scope};
    use crate::paint::tests::cell;
    use crate::paint::{Cells, shadow};
    use crate::screen::Library;
    use std::collections::BTreeMap;
    use std::fs;

    fn rooms() -> BTreeMap<String, Room> {
        Library::load(None).unwrap().rooms
    }

    fn at(room: &Room, repo: &Repo, pals: &[Pal], t: usize) -> Grid {
        let snapshot = Snapshot::example();
        moment(room, &scope(&snapshot, repo), pals, &HERO, t)
    }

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
    fn the_party_stops_at_the_chest() {
        let hold = &rooms()["hold"];
        let [closed, open] = ['⧇', '⊔'].map(|glyph| cell(glyph, Ink::GOLD, Ink::BLACK));
        let hero = cell('⚇', Ink::GREEN, Ink::BLACK);
        let feet = cell('ˆ', Ink::GREEN, Ink::BLACK);
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        for t in 0..48 {
            let [bare, starred] = [0, 3].map(|stars| at(hold, &repo("atlas", stars, 0), &[], t));
            // Two moments a step, and twenty by the chest.
            let x = match t {
                0..18 => 1 + t / 2,
                18..38 => 10,
                _ => 1 + (t - 20) / 2,
            } as i32;
            assert_eq!(bare.get(x, 7), hero, "{t}");
            if (18..38).contains(&t) {
                assert_eq!(bare.get(x, 8), feet, "{t}");
            }
            let chest = if t < 21 { closed } else { open };
            assert_eq!(bare.get(10, 5), chest, "{t}");
            assert_eq!(starred.get(10, 5), chest, "{t}");
            assert!(!stars.contains(&bare.get(10, 4)), "{t}");
            let is_out = stars.contains(&starred.get(10, 4));
            assert_eq!(is_out, (21..38).contains(&t), "{t}");
        }
    }

    #[test]
    fn nobody_leaves_where_the_way_ends_by_the_chest() {
        let cells = &rooms()["cells"];
        let last = way(&cells.path).len() * 2 + REST - 1;
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        for t in 8..=last {
            let grid = at(cells, &repo("atlas", 3, 0), &pals(2), t);
            assert_eq!(stars.contains(&grid.get(8, 5)), t >= 11, "{t}");
            for (x, ink) in [(10, Ink::GREEN), (12, Ink::GOLD), (14, Ink::BLUE)] {
                assert_eq!(grid.get(x, 8), cell('ˆ', ink, Ink::BLACK), "{t}");
            }
        }
    }

    #[test]
    fn a_loop_begins_at_the_open_chest() {
        let snapshot = Snapshot::example();
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        for (name, room) in rooms() {
            for count in [0, 3] {
                let repo = repo("atlas", count, 0);
                let scene = draw(&room, &scope(&snapshot, &repo), &pals(2), &HERO, 2, 6);
                let first = &alone(&room, scene).frames[0];
                let (x, y) = room.chest;
                assert_eq!(first.get(x, y), cell('⊔', Ink::GOLD, Ink::BLACK), "{name}");
                assert_eq!(stars.contains(&first.get(x, y - 1)), count > 0, "{name}");
                let way = way(&room.path);
                let (x, y) = way[stop(&way, room.chest)];
                assert_eq!(first.get(x, y), cell('⚇', Ink::GREEN, Ink::BLACK), "{name}");
            }
        }
    }

    #[test]
    fn a_room_shows_all_it_is_made_of() {
        let snapshot = Snapshot::example();
        let garden = &rooms()["garden"];
        let map = &garden.place.map;
        let repo = repo("atlas", 3, 9);
        let scene = draw(garden, &scope(&snapshot, &repo), &pals(2), &HERO, 1, 6);
        let grid = &scene.frames[6];
        assert_eq!(grid.get(2, 1), cell('🭽', Ink::KHAKI, Ink::MOSS));
        let (x, y) = map.spots(Letter::Foe)[0];
        assert_eq!(grid.get(x, y), cell('🕱', Ink::PINK, Ink::BLACK));
        let (x, y) = map.spots(Letter::Water)[0];
        assert_eq!(grid.get(x, y), cell('⬓', Ink::INDIGO, Ink::BLACK));
    }

    #[test]
    fn the_chest_and_the_skulls_shade_the_floor_below_them() {
        let hold = &rooms()["hold"];
        let hatch = |glyph| cell(glyph, Ink::NAVY, Ink::BLACK);
        let grid = at(hold, &repo("atlas", 3, 4), &[], 0);
        assert_eq!(grid.get(10, 6), Grid::new().get(10, 6));
        assert_eq!(grid.get(9, 6), hatch('🮌'));
        // Not to the right, as in a place: a skull stands at 8, 4.
        assert_eq!(grid.get(9, 5), hatch('🮏'));
    }

    #[test]
    fn the_agents_follow_two_steps_behind() {
        let hold = &rooms()["hold"];
        let glyphs = [('⚇', Ink::GREEN), ('⌤', Ink::GOLD), ('🕱', Ink::BLUE)];
        let looks = glyphs.map(|(glyph, ink)| cell(glyph, ink, Ink::BLACK));
        for agents in 0..=3 {
            for (t, columns) in [(0, [1, -1, -3]), (6, [4, 2, 0]), (20, [10, 8, 6])] {
                let grid = at(hold, &repo("atlas", 3, 0), &pals(agents), t);
                for (i, (x, look)) in columns.into_iter().zip(looks).enumerate() {
                    let is_there = (1..=14).filter(|&x| grid.get(x, 7) == look);
                    let expected = (i <= agents && x > 0).then_some(x);
                    assert_eq!(is_there.collect::<Vec<_>>(), Vec::from_iter(expected));
                }
            }
        }
    }

    #[test]
    fn the_minimap_shows_where_this_project_is() {
        // The ground of each cell in the order of the projects; none where there is no project.
        let shown = |place, of| {
            let mut grid = Grid::new();
            minimap(&mut grid, place, of);
            MINIMAP.map(|(x, y)| {
                let here = grid.get(x, y);
                let grounds = [Ink::ASH, Ink::MOSS, Ink::BLACK];
                grounds
                    .into_iter()
                    .find(|&ground| here == cell('🭽', Ink::KHAKI, ground))
            })
        };
        let [ash, moss, black] = [Ink::ASH, Ink::MOSS, Ink::BLACK].map(Some);
        assert_eq!(shown(2, 6), [ash, ash, moss, black, black, black]);
        assert_eq!(shown(2, 4), [ash, ash, moss, black, None, None]);
        assert_eq!(shown(0, 1), [moss, None, None, None, None, None]);
        // With more than six it turns the page.
        assert_eq!(shown(5, 8), [ash, ash, ash, ash, ash, moss]);
        assert_eq!(shown(7, 8), [ash, moss, None, None, None, None]);
        // Whoever counts wrong gets an empty map.
        assert_eq!(shown(6, 3), [None; 6]);
    }

    #[test]
    fn a_room_comes_out_of_the_dark_and_goes_back_into_it() {
        let snapshot = Snapshot::example();
        for (name, room) in rooms() {
            let repo = repo("atlas", 3, 9);
            let scene = draw(&room, &scope(&snapshot, &repo), &pals(2), &HERO, 2, 6);
            let black = |grid: &Grid| {
                let cells = (1..=14).flat_map(|x| (1..=14).map(move |y| (x, y)));
                cells
                    .filter(|&(x, y)| grid.get(x, y) == Grid::new().get(x, y))
                    .count()
            };
            let mut frames = alone(&room, scene).frames;
            // Back to the moment the party comes in.
            frames.rotate_right(stop(&way(&room.path), room.chest) * 2 + 3);
            let black: Vec<_> = frames.iter().map(black).collect();
            let last = black.len() - 1;
            assert!(
                black[0] > black[1] + 30 && black[1] > black[2] + 30,
                "{name}: {black:?}"
            );
            assert!(black[last] > black[last - 1] + 50, "{name}: {black:?}");
        }
    }

    #[test]
    fn every_shipped_room_is_pure_and_fits() {
        let snapshot = Snapshot::example();
        let long = "a-name-of-thirty-two-letters-odd";
        assert_eq!(long.len(), 32);
        let cases = [
            (repo("atlas", 5, 0), 3, 0, 1),
            (repo("atlas", 0, 9), 2, 2, 4),
            (repo("atlas", 11_000, 9), 0, 5, 6),
            (repo(long, 128, 2), 1, 11, 12),
        ];
        for (name, room) in rooms() {
            for (repo, agents, place, of) in &cases {
                let scope = scope(&snapshot, repo);
                let scene = draw(&room, &scope, &pals(*agents), &HERO, *place, *of);
                assert_eq!(
                    scene.frames.len(),
                    way(&room.path).len() * 2 + REST,
                    "{name}"
                );
                check(&alone(&room, scene), &[]);
            }
        }
    }

    #[test]
    fn nobody_is_in_the_way_in_a_shipped_room() {
        for (name, room) in rooms() {
            let map = &room.place.map;
            let foes = map.spots(Letter::Foe);
            assert!(foes.len() >= 2, "{name}");
            let party = [Letter::Agent, Letter::Hero].map(|letter| map.spots(letter).len());
            assert_eq!(party, [0, 0], "{name}");
            let open = [Letter::Ground, Letter::Floor, Letter::Path];
            // The cells the party takes on its way, feet included.
            let mut taken = Cells::new();
            for (x, y) in way(&room.path) {
                assert!(open.contains(&map.at(x, y)), "{name}: a wall at {x}, {y}");
                taken.extend([(x, y), (x, y + 1)]);
            }
            // The chest, the star above it and its shadow below.
            let (x, y) = room.chest;
            let chest = [(x, y - 1), (x, y), (x, y + 1)];
            for (x, y) in chest
                .into_iter()
                .chain(foes.iter().flat_map(|&(x, y)| shadow(x, y)))
            {
                assert!(taken.insert((x, y)), "{name}: two things at {x}, {y}");
            }
            for (x, y) in foes {
                assert!(open.contains(&map.at(x, y + 1)), "{name}: feet of {x}, {y}");
            }
        }
    }

    /// The numbers and the moments are those of the approved screens: near the entrance, at the
    /// chest and near the exit. `-full` shows every spot taken, in the first room of four.
    #[test]
    #[ignore = "draws out/rooms/*.ppm and *.gif, to be looked at"]
    fn pictures_of_every_room() {
        let snapshot = Snapshot::example();
        fs::create_dir_all("out/rooms").unwrap();
        for (place, name, stars, issues) in [
            (0, "hold", 3, 4),
            (1, "arena", 5, 0),
            (2, "ruins", 6, 0),
            (3, "tower", 4, 0),
            (4, "garden", 5, 2),
            (5, "cells", 0, 0),
        ] {
            let room = &rooms()[name];
            for (kind, issues, place, of) in [("", issues, place, 6), ("-full", 9, 0, 4)] {
                let repo = repo(name, stars, issues);
                let scene = draw(room, &scope(&snapshot, &repo), &pals(2), &HERO, place, of);
                let stop = stop(&way(&room.path), room.chest);
                for t in [6, stop * 2 + 5, scene.frames.len() - 4] {
                    save(&format!("out/rooms/{name}{kind}-{t}"), &scene.frames[t]);
                }
                let gif = encode(&[alone(room, scene).frames]).unwrap();
                println!("{name}{kind}: {} KB", gif.len() / 1024);
                fs::write(format!("out/rooms/{name}{kind}.gif"), gif).unwrap();
            }
        }
    }
}
