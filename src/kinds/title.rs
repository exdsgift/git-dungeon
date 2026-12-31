//! The first screen: the party around a fire in the dark.

use super::{Hero, Scene};
use crate::grid::Grid;
use crate::paint::{self, Cells, LOOP};
use crate::palette::Ink;
use crate::screen::{Letter, Title};
use crate::slots::{Pal, Scope};

/// Draws the hero and one of `pals` at each spot for an agent, as long as the map has spots.
pub fn draw(title: &Title, scope: &Scope, pals: &[Pal], hero: &Hero) -> Scene {
    let frames = (0..LOOP).map(|t| moment(title, scope, pals, hero, t));
    Scene {
        frames: frames.collect(),
    }
}

fn moment(title: &Title, scope: &Scope, pals: &[Pal], hero: &Hero, t: usize) -> Grid {
    let (place, map) = (&title.place, &title.place.map);
    let hero = map
        .spots(Letter::Hero)
        .into_iter()
        .map(|spot| (spot, hero.glyph, hero.ink));
    let agents = map.spots(Letter::Agent).into_iter().zip(pals);
    let agents = agents.map(|(spot, pal)| (spot, pal.glyph, pal.ink));
    let figures: Vec<_> = hero.chain(agents).collect();
    // By the fire they cast no shadow but the one they stand in.
    let shaded = figures
        .iter()
        .flat_map(|&((x, y), ..)| [(x, y), (x, y + 1)]);
    let shaded: Cells = shaded.collect();

    let mut grid = Grid::new();
    paint::water(&mut grid, &super::cells(map, Letter::Water), place.seed, t);
    paint::wall(&mut grid, map, place.wall, place.seed);
    super::land(&mut grid, place, &(&shaded | &paint::shaded(map)), None, t);
    glow(&mut grid, title, &shaded, t);
    for (i, ((x, y), glyph, ink)) in figures.into_iter().enumerate() {
        paint::creature(&mut grid, x, y, glyph, ink, super::steps(t, i, 4, i * 5));
    }
    super::common(&mut grid, &place.common, scope, t);
    grid
}

/// Lights the ground around each fire. The light comes and goes, and where it does not reach there
/// is a dot in every cell.
fn glow(grid: &mut Grid, title: &Title, shaded: &Cells, t: usize) {
    let (place, map) = (&title.place, &title.place.map);
    let mut ground = &super::cells(map, Letter::Ground) | &super::cells(map, Letter::Path);
    let mut fires = Vec::new();
    for (&letter, thing) in &place.things {
        for spot in map.spots(Letter::Thing(letter)) {
            ground.remove(&spot);
            if thing.glyph == '⟁' {
                fires.push(spot);
            }
        }
    }
    let reach = if t / 4 % 2 == 0 { 3.0 } else { 3.4 };
    let is_lit = |&(x, y): &(i32, i32)| {
        fires.iter().any(|&(left, top)| {
            // The middle of the light is on the embers, below the flame.
            let across = (f64::from(x - left) - 0.5) / reach;
            let down = (f64::from(y - top) - 1.0) / 2.6;
            across * across + down * down < 1.25
        })
    };
    let mut lit: Cells = ground.iter().copied().filter(is_lit).collect();
    for &(x, y) in &ground {
        let dot = if lit.contains(&(x, y)) { ' ' } else { '∙' };
        grid.put(x, y, dot, Ink::NAVY, Ink::BLACK);
    }
    let shadows = fires.iter().flat_map(|&(x, y)| paint::shadow(x, y));
    for cell in shadows.chain(shaded.iter().copied()) {
        lit.remove(&cell);
    }
    paint::floor(grid, &lit, place.floor);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::kinds::check;
    use crate::kinds::tests::{HERO, looks, pals, profile, save};
    use crate::paint::tests::{cell, shipped};
    use crate::screen::Library;
    use std::fs;

    fn fire() -> Title {
        Library::load(None).unwrap().titles["fire"].clone()
    }

    fn at(pals: &[Pal], t: usize) -> Grid {
        moment(&fire(), &profile(&Snapshot::example()), pals, &HERO, t)
    }

    #[test]
    fn a_title_is_pure_and_fits() {
        let mut snapshot = Snapshot::example();
        for login in ["octo-hero", "o", "a-login-of-thirty-nine-letters-is-the-m"] {
            snapshot.login = login.to_owned();
            for agents in 0..=3 {
                let scene = draw(&fire(), &profile(&snapshot), &pals(agents), &HERO);
                assert_eq!(scene.frames.len(), LOOP);
                check(&scene, &[]);
            }
        }
        // The longest login there can be takes the whole row.
        assert_eq!(snapshot.login.len(), 39);
        let grid = moment(&fire(), &profile(&snapshot), &[], &HERO, 40);
        for (x, c) in (1..).zip("a-login-of-th…".chars()) {
            assert_eq!(grid.get(x, 2), cell(c, Ink::CREAM, Ink::BLACK), "{x}");
        }
    }

    #[test]
    fn everybody_is_by_the_fire() {
        let grid = at(&pals(3), 20);
        looks(
            &grid,
            [
                "┌──────────────┐",
                "│ ∙      ∙ ∙   │",
                "│   octo-hero  │",
                "│  ──────────  │",
                "│ ∙    ∙ ∙ ∙∙  │",
                "│♠∙∙♠      ♣♣∙∘│",
                "│♣♣∙∙∙∙∙∙∙∙∙∙\"∙│",
                "│♣∙∙∙▟🮏🮌🮏▙⌤∙∙∙♠│",
                "│∙∙∙⚇🮍🮌⟁▜🮌ˆ🮌∙∙≈│",
                "│∙∙∙ˆ▜🮌∵ 🮍▙🕱∙∙∙│",
                "│♠∙∙🮌☠🮍🮏🮏▒🮌ˆ∙∙∙│",
                "│♣∙∙∙ˆ▜🮎🮎🮎▛∙∙∙♠│",
                "│♠~∙∙∙∙∙∙∙∙∙∙∙♠│",
                "│ ► press start│",
                "│              │",
                "└──────────────┘",
            ],
        );
        for (x, y, ink) in [
            (4, 8, Ink::GREEN),
            (10, 7, Ink::GOLD),
            (11, 9, Ink::BLUE),
            (5, 10, Ink::VIOLET),
            (7, 9, Ink::WOOD),
            (9, 10, Ink::DUSK),
            (3, 6, Ink::NAVY),
            (2, 1, Ink::INK),
            (4, 2, Ink::CREAM),
            (3, 3, Ink::NAVY),
            (2, 13, Ink::GOLD),
            (4, 13, Ink::CREAM),
        ] {
            assert_eq!(grid.get(x, y).unwrap().ink, ink, "{x}, {y}");
        }
    }

    #[test]
    fn the_fire_and_the_words_change() {
        let mut seen = [(7, 8), (4, 2), (2, 13), (4, 13)].map(|_| Vec::new());
        for t in 0..LOOP {
            let grid = at(&[], t);
            let cells = [(7, 8), (4, 2), (2, 13), (4, 13)];
            for (seen, (x, y)) in seen.iter_mut().zip(cells) {
                let ink = grid.get(x, y).unwrap().ink;
                if !seen.contains(&ink) {
                    seen.push(ink);
                }
            }
        }
        let [flame, login, arrow, start] = seen;
        assert_eq!(flame, [Ink::CREAM, Ink::GOLD, Ink::PINK]);
        assert_eq!(login, [Ink::WHITE, Ink::CREAM]);
        assert_eq!(arrow, [Ink::GOLD, Ink::BLACK]);
        assert_eq!(start, [Ink::CREAM, Ink::STONE]);
    }

    #[test]
    fn a_title_may_have_walls_and_water() {
        let place = shipped("tower");
        let snapshot = Snapshot::example();
        let tower = moment(&Title { place }, &profile(&snapshot), &[], &HERO, 0);
        assert_eq!(tower.get(5, 8), cell('▄', Ink::WOOD, Ink::CLAY));
        assert_eq!(tower.get(1, 1), cell('⬓', Ink::BLUE, Ink::BLACK));
        // The light stays on the ground.
        assert_eq!(tower.get(9, 7), cell('█', Ink::CLAY, Ink::BLACK));
    }

    #[test]
    fn the_light_comes_and_goes() {
        let lit = |t| {
            let grid = at(&[], t);
            let cells = (1..=14).flat_map(|x| (1..=14).map(move |y| (x, y)));
            // Some trees have the ink of the light too, but they are always there.
            let is_lit = |&(x, y): &(i32, i32)| grid.get(x, y).unwrap().ink == Ink::DUSK;
            cells.filter(is_lit).count()
        };
        let dim = lit(0);
        for t in 0..LOOP {
            assert_eq!(lit(t) > dim, t / 4 % 2 == 1, "{t}");
        }
    }

    #[test]
    fn without_agents_the_hero_is_alone() {
        let feet = ['ˆ', '¨'].map(|feet| cell(feet, Ink::GREEN, Ink::BLACK));
        for t in 0..LOOP {
            let grid = at(&[], t);
            let cells = (1..=14).flat_map(|x| (1..=14).map(move |y| (x, y)));
            let standing = cells.filter(|&(x, y)| paint::feet(&grid, x, y));
            assert_eq!(standing.collect::<Vec<_>>(), [(4, 9)]);
            assert!(feet.contains(&grid.get(4, 9)));
        }
    }

    #[test]
    fn a_title_starts_again_without_a_jump() {
        for t in 0..LOOP {
            assert!(at(&pals(3), t) == at(&pals(3), t + LOOP), "{t}");
        }
    }

    #[test]
    #[ignore = "draws out/title/*.ppm and *.gif, to be looked at"]
    fn pictures_of_the_title() {
        fs::create_dir_all("out/title").unwrap();
        let scene = draw(&fire(), &profile(&Snapshot::example()), &pals(3), &HERO);
        for t in [0, 20, 44] {
            save(&format!("out/title/fire-{t}"), &scene.frames[t]);
        }
        let gif = crate::encode::encode(&[scene.frames]).unwrap();
        println!("fire: {} KB", gif.len() / 1024);
        fs::write("out/title/fire.gif", gif).unwrap();
    }
}
