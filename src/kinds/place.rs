//! A project as a place seen from above.

use super::{Hero, Scene};
use crate::grid::Grid;
use crate::paint::{self, LOOP};
use crate::palette::Ink;
use crate::screen::{Letter, Place};
use crate::slots::{Pal, Scope};

/// Draws the project of `scope` as `place`. There is a skull for each open issue and one of `pals`
/// at each spot for an agent, as long as the map has spots.
pub fn draw(place: &Place, scope: &Scope, pals: &[Pal], hero: &Hero) -> Scene {
    let frames = (0..LOOP).map(|t| moment(place, scope, pals, hero, t));
    Scene {
        frames: frames.collect(),
    }
}

fn moment(place: &Place, scope: &Scope, pals: &[Pal], hero: &Hero, t: usize) -> Grid {
    let (map, seed) = (&place.map, place.seed);

    let steps = |turn, turns, late| super::steps(t, turn, turns, late);
    let mut figures = Vec::new();
    for (i, (spot, skull)) in super::skulls(map, scope).into_iter().enumerate() {
        figures.push((spot, skull, Ink::PINK, steps(i, 4, i * 4)));
    }
    for (i, (spot, pal)) in map.spots(Letter::Agent).into_iter().zip(pals).enumerate() {
        figures.push((spot, pal.glyph, pal.ink, steps(i, 2, i * 5)));
    }
    for spot in map.spots(Letter::Hero) {
        figures.push((spot, hero.glyph, hero.ink, steps(1, 2, 0)));
    }
    let shadows = figures.iter().flat_map(|&((x, y), ..)| paint::shadow(x, y));
    let shaded = shadows.chain(paint::shaded(map)).collect();

    let mut grid = Grid::new();
    paint::water(&mut grid, &super::cells(map, Letter::Water), seed, t);
    paint::wall(&mut grid, map, place.wall, seed);
    super::land(&mut grid, place, &shaded, None, t);
    for ((x, y), glyph, ink, step) in figures {
        paint::creature(&mut grid, x, y, glyph, ink, step);
    }
    // The frame comes last, over the feet of whoever stands in the bottom row.
    super::common(&mut grid, &place.common, scope, t);
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Repo, Snapshot};
    use crate::kinds::check;
    use crate::kinds::tests::{HERO, pals, repo, save, scope};
    use crate::paint::tests::cell;
    use crate::paint::{Cells, shadow};
    use crate::screen::Library;
    use std::collections::BTreeMap;
    use std::fs;

    fn places() -> BTreeMap<String, Place> {
        Library::load(None).unwrap().places
    }

    fn at(place: &Place, repo: &Repo, pals: &[Pal], t: usize) -> Grid {
        let snapshot = Snapshot::example();
        moment(place, &scope(&snapshot, repo), pals, &HERO, t)
    }

    #[test]
    fn every_shipped_place_is_pure_and_fits() {
        let snapshot = Snapshot::example();
        let long = "a-name-of-thirty-two-letters-odd";
        assert_eq!(long.len(), 32);
        let mut cases: Vec<(Repo, usize)> = Vec::new();
        cases.extend(snapshot.repos.iter().map(|repo| (repo.clone(), 3)));
        cases.push((repo("atlas", 5, 0), 3));
        cases.push((repo("atlas", 0, 9), 3));
        cases.push((repo("atlas", 11_000, 9), 0));
        cases.push((repo(long, 128, 2), 1));
        for (name, place) in places() {
            for (repo, agents) in &cases {
                let scene = draw(&place, &scope(&snapshot, repo), &pals(*agents), &HERO);
                assert_eq!(scene.frames.len(), LOOP, "{name}");
                check(&scene, &[]);
            }
        }
    }

    #[test]
    fn each_open_issue_is_a_skull_up_to_the_spots() {
        let hold = &places()["hold"];
        let spots = hold.map.spots(Letter::Foe);
        assert_eq!(spots.len(), 4);
        for (issues, skulls) in [(0, 0), (1, 1), (2, 2), (4, 4), (9, 4)] {
            let grid = at(hold, &repo("atlas", 3, issues), &[], 0);
            let is =
                |&(x, y): &(i32, i32), skull| grid.get(x, y) == cell(skull, Ink::PINK, Ink::BLACK);
            let first: Vec<_> = spots.iter().filter(|spot| is(spot, '🕱')).collect();
            let others: Vec<_> = spots.iter().filter(|spot| is(spot, '☠')).collect();
            let expected: Vec<_> = spots.iter().take(skulls).collect();
            assert_eq!([first, others].concat(), expected, "{issues}");
        }
    }

    #[test]
    fn figures_and_things_stand_where_the_map_says() {
        let arena = &places()["arena"];
        let grid = at(arena, &repo("atlas", 3, 0), &pals(2), 0);
        let hatch = cell('▒', Ink::ASH, Ink::BLACK);
        for (x, y, expected) in [
            (5, 7, cell('⌤', Ink::GOLD, Ink::BLACK)),
            (9, 7, cell('🕱', Ink::BLUE, Ink::BLACK)),
            (7, 13, cell('⚇', Ink::GREEN, Ink::BLACK)),
            (7, 7, cell('†', Ink::KHAKI, Ink::BLACK)),
            // The shadow of the first agent, and the floor next to it.
            (6, 8, Grid::new().get(6, 8)),
            (7, 9, hatch),
        ] {
            assert_eq!(grid.get(x, y), expected, "{x}, {y}");
        }
    }

    #[test]
    fn a_free_spot_leaves_no_trace() {
        let text = include_str!("../../assets/places/hold.toml");
        let text = text.replace('!', ",").replace('&', ".");
        let bare = Library::parse(&[("places/bare.toml".to_owned(), text)]).unwrap();
        let empty = repo("atlas", 3, 0);
        for t in [0, 30, 60] {
            let ours = at(&places()["hold"], &empty, &[], t);
            assert!(ours == at(&bare.places["bare"], &empty, &[], t));
        }
    }

    #[test]
    fn every_place_starts_again_without_a_jump() {
        for (name, place) in places() {
            let moment = |t| at(&place, &repo("atlas", 3, 9), &pals(3), t);
            assert!(moment(0) == moment(LOOP), "{name}");
            assert!(moment(LOOP - 1) == moment(2 * LOOP - 1), "{name}");
            assert!(moment(0) != moment(LOOP / 2), "{name}");
        }
    }

    #[test]
    fn figures_have_room_in_every_shipped_place() {
        for (name, place) in places() {
            let map = &place.map;
            let [foes, agents, heroes] =
                [Letter::Foe, Letter::Agent, Letter::Hero].map(|letter| map.spots(letter));
            assert!(foes.len() >= 2 && agents.len() >= 2, "{name}");
            assert_eq!(heroes.len(), 1, "{name}");
            for &(x, y) in foes.iter().chain(&agents) {
                let feet = map.at(x, y + 1);
                let soft = [Letter::Ground, Letter::Floor, Letter::Wood].contains(&feet);
                assert!(
                    soft && y < 14,
                    "{name}: the feet at {x}, {y} are on {feet:?}"
                );
            }
            // Nobody stands in the feet or the shadow of another.
            let figures = [foes, agents, heroes].concat();
            let taken: Cells = figures.iter().flat_map(|&(x, y)| shadow(x, y)).collect();
            assert_eq!(taken.len(), 3 * figures.len(), "{name}");
        }
    }

    /// Stars, open issues and agents are those of the approved screens; `-full` shows every spot
    /// taken.
    #[test]
    #[ignore = "draws out/places/*.ppm, to be looked at"]
    fn pictures_of_every_place() {
        fs::create_dir_all("out/places").unwrap();
        for (name, stars, issues, agents) in [
            ("hold", 3, 4, 0),
            ("arena", 5, 0, 2),
            ("ruins", 6, 0, 2),
            ("tower", 4, 0, 1),
            ("garden", 5, 2, 1),
            ("cells", 0, 0, 1),
        ] {
            let place = &places()[name];
            for (kind, issues, agents) in [("", issues, agents), ("-full", 9, 3)] {
                for t in [0, 30, 70] {
                    let grid = at(place, &repo(name, stars, issues), &pals(agents), t);
                    save(&format!("out/places/{name}{kind}-{t}"), &grid);
                }
            }
        }
    }
}
