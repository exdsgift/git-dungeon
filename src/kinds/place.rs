//! A project as a place seen from above.

use super::{Hero, Scene, common};
use crate::grid::Grid;
use crate::paint::{self, LOOP};
use crate::palette::Ink;
use crate::screen::{Letter, Place};
use crate::slots::{Pal, Scope};
use crate::weather::Weather;

/// Draws the project of `scope` as `place`, under some weather. There is a skull for each open issue and one
/// of `pals` at each spot for an agent, as long as the map has spots.
pub fn draw(place: &Place, weather: Weather, scope: &Scope, pals: &[Pal], hero: &Hero) -> Scene {
    let frames = (0..LOOP).map(|t| moment(place, weather, scope, pals, hero, t));
    Scene {
        frames: frames.collect(),
    }
}

/// How many moments a door stays closed, and how many pass from one step to the next as it opens.
const CLOSED: usize = 8;
const STEP: usize = 3;

/// How many columns each leaf has gone at each step. The steps are few, and the door is mostly black: all that
/// changes on the screen weighs.
const GONE: [i32; 3] = [2, 5, LEAF];

/// The moment when the door has gone, for whoever turns animations off.
pub const STILL: usize = CLOSED + 2 * STEP;

/// What is written across the door.
const SIGN: [&str; 2] = ["New", " place"];
const SIGN_ROW: i32 = 6;

/// How wide each leaf of the door is.
const LEAF: i32 = 7;

/// Puts a door before the first moments of a place that nobody has seen yet. It opens in two.
pub fn open(frames: &mut [Grid]) {
    for (t, grid) in frames.iter_mut().enumerate() {
        let step = t.checked_sub(CLOSED).map(|since| since / STEP);
        let gone = step.map_or(0, |step| GONE[step.min(GONE.len() - 1)]);
        for (column, y) in (0..LEAF).flat_map(|column| (1..=14).map(move |y| (column, y))) {
            // Counted from where the leaves meet.
            let (glyph, ink) = match (column, y) {
                (1, 8 | 9) => ('⊙', Ink::GOLD),
                (0 | 6, 3 | 11) => ('⊡', Ink::STONE),
                (_, 3 | 11) => ('═', Ink::STONE),
                (0 | 6, _) => ('║', Ink::WOOD),
                _ => (' ', Ink::BLACK),
            };
            let sign = [
                SIGN[0].chars().rev().nth(column as usize),
                SIGN[1].chars().nth(column as usize),
            ];
            let leaves = [LEAF - column - gone, LEAF + 1 + column + gone];
            for (x, letter) in leaves.into_iter().zip(sign) {
                if column + gone < LEAF {
                    match letter.filter(|_| y == SIGN_ROW) {
                        Some(letter) => grid.put(x, y, letter, Ink::CREAM, Ink::BLACK),
                        None => grid.put(x, y, glyph, ink, Ink::BLACK),
                    }
                }
            }
        }
    }
}

fn moment(
    place: &Place,
    weather: Weather,
    scope: &Scope,
    pals: &[Pal],
    hero: &Hero,
    t: usize,
) -> Grid {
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
    let lamps = map.spots(Letter::Hero);
    let inks = figures.iter().map(|&(spot, _, ink, _)| (spot, ink));
    let inks: Vec<_> = inks.collect();
    paint::weather(&mut grid, map, weather, seed, &inks, &lamps, t);
    for ((x, y), glyph, ink, step) in figures {
        paint::creature(&mut grid, x, y, glyph, ink, step);
    }
    // The frame comes last, over the feet of whoever stands in the bottom row.
    common::pictures(&mut grid, &place.common, scope, t);
    if weather == Weather::Night {
        paint::dusk(&mut grid, common::pictured(&place.common, t), &lamps);
    }
    common::words(&mut grid, &place.common, scope, t);
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{AGENTS, Agent};
    use crate::data::{Repo, Snapshot};
    use crate::encode::encode;
    use crate::font::shape;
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
        moment(
            place,
            Weather::Clear,
            &scope(&snapshot, repo),
            pals,
            &HERO,
            t,
        )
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
                let scene = draw(
                    &place,
                    Weather::Clear,
                    &scope(&snapshot, repo),
                    &pals(*agents),
                    &HERO,
                );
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
            // Nor behind a picture, which is drawn over them.
            for t in 0..LOOP {
                let pictured = common::pictured(&place.common, t);
                let covered: Vec<_> = pictured.intersection(&taken).collect();
                assert!(covered.is_empty(), "{name}, {t}: {covered:?}");
            }
        }
    }

    #[test]
    fn at_night_the_houses_are_dark_and_their_windows_lit() {
        let (snapshot, repo) = (Snapshot::example(), repo("atlas", 3, 0));
        let village = &places()["village"];
        let at = |weather| moment(village, weather, &scope(&snapshot, &repo), &[], &HERO, 0);
        let (day, night) = (at(Weather::Clear), at(Weather::Night));
        for (x, y, lit, dark) in [
            // A wall and its roof, the roof of another house, and a lit window.
            (3, 12, ('█', Ink::PINE), ('█', Ink::PINE)),
            (3, 11, ('█', Ink::MOSS), ('█', Ink::PINE)),
            (12, 1, ('◣', Ink::WOOD), ('◣', Ink::DUSK)),
            (2, 13, ('□', Ink::GOLD), ('□', Ink::GOLD)),
        ] {
            let seen = [&day, &night].map(|grid| grid.get(x, y).unwrap());
            let wanted = [lit, dark].map(|(glyph, ink)| (shape(glyph).unwrap().index, ink));
            assert_eq!(seen.map(|cell| (cell.glyph, cell.ink)), wanted, "{x}, {y}");
        }
        // The title on the frame is not in the dark.
        assert!((0..16).all(|x| day.get(x, 0) == night.get(x, 0)));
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

    #[test]
    fn everybody_is_seen_in_every_weather() {
        let snapshot = Snapshot::example();
        let repo = repo("atlas", 3, 9);
        let light = |ink: Ink| {
            let [red, green, blue] = ink.rgb().map(u32::from);
            2 * red + 5 * green + blue
        };
        let pals = AGENTS.chunks(3).map(|three| {
            let pal = |(agent, pal): (&Agent, Pal)| Pal {
                glyph: agent.glyph,
                ink: agent.ink,
                ..pal
            };
            three.iter().zip(pals(3)).map(pal).collect::<Vec<Pal>>()
        });
        let pals: Vec<Vec<Pal>> = pals.collect();
        // Not what falls, which is soon elsewhere.
        let trees = ['♣', '♠'].map(|tree| shape(tree).unwrap().index);
        for (name, place) in places() {
            let map = &place.map;
            for (weather, (nth, pals)) in
                [Weather::Rain, Weather::Snow, Weather::Fog, Weather::Night]
                    .into_iter()
                    .flat_map(|weather| pals.iter().enumerate().map(move |pals| (weather, pals)))
            {
                let what = format!("{name}, {weather:?}, {nth}");
                let moment = |weather| {
                    moment(
                        &place,
                        weather,
                        &scope(&snapshot, &repo),
                        pals,
                        &HERO,
                        nth * 7,
                    )
                };
                let (grid, plain) = (moment(weather), moment(Weather::Clear));
                let figures =
                    [Letter::Foe, Letter::Agent, Letter::Hero].map(|letter| map.spots(letter));
                let figures = figures.concat();
                for (x, y) in figures {
                    let ink = grid.get(x, y).unwrap().ink;
                    for y in [y, y + 1] {
                        assert_eq!(grid.get(x, y), plain.get(x, y), "{what}: {x}, {y}");
                    }
                    for (x, y) in (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 2).map(move |y| (x, y)))
                    {
                        let around = grid.get(x, y).unwrap();
                        let is_tree = trees.contains(&around.glyph);
                        if weather == Weather::Snow && is_tree {
                            assert_ne!(around.ink, ink, "{what}: a tree at {x}, {y}");
                        }
                        if weather == Weather::Night && is_tree {
                            assert!(light(around.ink) < light(ink), "{what}: a tree at {x}, {y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_place_is_whole_and_starts_again_in_every_weather() {
        let (snapshot, repo) = (Snapshot::example(), repo("atlas", 3, 9));
        for (name, place) in places() {
            for weather in [Weather::Rain, Weather::Snow, Weather::Fog, Weather::Night] {
                let scope = scope(&snapshot, &repo);
                let moment = |t| moment(&place, weather, &scope, &pals(3), &HERO, t);
                let frames = (0..LOOP).step_by(3).map(moment).collect();
                check(&Scene { frames }, &[]);
                assert!(moment(1) == moment(LOOP + 1), "{name}, {weather:?}");
                assert!(
                    moment(1) != self::moment(&place, Weather::Clear, &scope, &pals(3), &HERO, 1)
                );
            }
        }
    }

    #[test]
    #[ignore = "draws out/weather/*.gif, to be looked at"]
    fn pictures_of_every_weather() {
        let snapshot = Snapshot::example();
        fs::create_dir_all("out/weather").unwrap();
        for (nth, (name, place)) in places().into_iter().enumerate() {
            let weather = [Weather::Rain, Weather::Snow, Weather::Fog, Weather::Night];
            // Each place has two of them.
            for weather in [weather[nth % 4], weather[(nth + 2) % 4]] {
                let repo = repo(&name, 3, 2);
                let mut scene = draw(&place, weather, &scope(&snapshot, &repo), &pals(3), &HERO);
                scene.frames.truncate(48);
                let gif = encode(&[scene.frames]).unwrap();
                println!("{name}, {weather:?}: {} KB", gif.len() / 1000);
                fs::write(format!("out/weather/{name}-{weather:?}.gif"), gif).unwrap();
            }
        }
    }

    #[test]
    fn a_door_hides_a_place_and_opens_from_the_middle() {
        let snapshot = Snapshot::example();
        let (hold, repo) = (&places()["hold"], repo("atlas", 3, 1));
        let scope = scope(&snapshot, &repo);
        let shown = || draw(hold, Weather::Clear, &scope, &pals(2), &HERO);
        let (bare, mut scene) = (shown().frames, shown());
        open(&mut scene.frames);
        check(&scene, &[]);
        let hidden = |t: usize| {
            let columns = (1..15).filter(|&x| {
                let closed = |y| scene.frames[t].get(x, y) == scene.frames[0].get(x, y);
                scene.frames[t].get(x, 1) != bare[t].get(x, 1) || (1..15).all(closed)
            });
            columns.count()
        };
        assert_eq!(hidden(CLOSED - 1), 14);
        for t in CLOSED..CLOSED + 3 * STEP {
            let (now, before) = (&scene.frames[t], &scene.frames[t - 1]);
            assert!(hidden(t) <= hidden(t - 1), "{t}");
            // The middle is never covered again.
            let is_open =
                |grid: &Grid, t: usize| (1..15).all(|y| grid.get(7, y) == bare[t].get(7, y));
            assert!(is_open(now, t) || !is_open(before, t - 1), "{t}");
        }
        assert!(
            scene.frames[STILL..] == bare[STILL..] && scene.frames[STILL - 1] != bare[STILL - 1]
        );
    }
}
