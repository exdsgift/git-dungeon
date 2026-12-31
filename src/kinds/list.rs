//! The agents or the languages, a page at a time, with a cursor that goes from one to the next.

use super::Scene;
use super::common::{art, text};
use crate::grid::Grid;
use crate::paint;
use crate::palette::Ink;
use crate::screen::List;
use crate::slots::{Pal, Scope, Tongue};

/// What a list lists: the kind that its `of` names.
pub enum Items {
    Agents(Vec<Pal>),
    Languages(Vec<Tongue>),
}

impl Items {
    fn len(&self) -> usize {
        match self {
            Items::Agents(agents) => agents.len(),
            Items::Languages(languages) => languages.len(),
        }
    }

    /// `scope` when its slots speak of one of the items.
    fn scope<'a>(&'a self, scope: &Scope<'a>, item: usize) -> Scope<'a> {
        let mut scope = *scope;
        match self {
            Items::Agents(agents) => scope.agent = agents.get(item),
            Items::Languages(languages) => scope.language = languages.get(item),
        }
        scope
    }
}

/// Draws `items`, each of them active in its turn. Nothing when there are none.
pub fn draw(list: &List, scope: &Scope, items: &Items) -> Option<Scene> {
    let frames = (0..items.len() * list.every).map(|t| moment(list, scope, items, t));
    let frames: Vec<Grid> = frames.collect();
    (!frames.is_empty()).then_some(Scene { frames })
}

fn moment(list: &List, scope: &Scope, items: &Items, t: usize) -> Grid {
    let active = t / list.every;
    let page = active / list.per_page;
    let pages = items.len().div_ceil(list.per_page);
    let about = |item| Scope {
        page: (page + 1, pages),
        ..items.scope(scope, item)
    };

    let mut grid = Grid::new();
    super::common(&mut grid, &list.common, &about(active), t);
    let shown = (page * list.per_page..items.len()).take(list.per_page);
    for (item, nth) in shown.zip(0..) {
        let corner = (list.at.0 + list.step.0 * nth, list.at.1 + list.step.1 * nth);
        let (scope, is_active) = (about(item), item == active);
        let ink = if is_active {
            &list.item.box_active
        } else {
            &list.item.box_ink
        };
        for one in &list.item.art {
            art(&mut grid, one, corner, &scope, t);
        }
        paint::border(&mut grid, corner, list.item.box_size, scope.tint(ink));
        for one in &list.item.text {
            text(&mut grid, one, corner, &scope, t);
        }
        // The cursor winks, to be seen.
        if is_active && t % 6 < 5 {
            let cursor = &list.cursor;
            let (x, y) = (corner.0 + cursor.at.0, corner.1 + cursor.at.1);
            grid.put(x, y, cursor.glyph, scope.tint(&cursor.ink), Ink::BLACK);
        }
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::choose;
    use crate::data::Snapshot;
    use crate::encode::encode;
    use crate::grid::Cell;
    use crate::kinds::check;
    use crate::kinds::tests::{looks, profile, save, says};
    use crate::paint::tests::cell;
    use crate::screen::Library;
    use std::fs;

    /// The agents of the approved screens.
    fn agents(count: usize) -> Items {
        let all = [
            ("Claude", '⌤', Ink::GOLD, 5, 296),
            ("Copilot", '🕱', Ink::BLUE, 4, 56),
            ("Devin", '☠', Ink::VIOLET, 1, 1),
            ("Codex", '⩌', Ink::ICE, 0, 0),
            ("Cursor", '⭦', Ink::KHAKI, 0, 0),
            ("Mistral", '⫙', Ink::GOLD, 0, 0),
            ("OpenCode", '⊙', Ink::WHITE, 0, 0),
            ("Pi", '⊤', Ink::GREEN, 0, 0),
        ];
        let pal = |(name, glyph, ink, hearts, merged): (&str, _, _, _, _)| Pal {
            id: "",
            name: name.to_owned(),
            glyph,
            ink,
            hearts,
            merged,
        };
        Items::Agents(all.map(pal).into_iter().take(count).collect())
    }

    /// The languages of the approved screen.
    fn languages(count: usize) -> Items {
        let all = [
            ("Python", 61, '%', Ink::GREEN),
            ("JS", 14, '⟁', Ink::PINK),
            ("TS", 13, '♦', Ink::BLUE),
            ("Rust", 9, '⊡', Ink::GOLD),
        ];
        let tongue = |(name, percent, glyph, ink): (&str, _, _, _)| Tongue {
            name: name.to_owned(),
            glyph,
            ink,
            percent,
        };
        Items::Languages(all.map(tongue).into_iter().take(count).collect())
    }

    fn shipped(name: &str) -> List {
        Library::load(None).unwrap().lists[name].clone()
    }

    fn scene(name: &str, items: &Items) -> Scene {
        draw(&shipped(name), &profile(&Snapshot::example()), items).unwrap()
    }

    /// The rows where the cursor of the party is.
    fn cursors(grid: &Grid) -> Vec<i32> {
        let cursor = cell('►', Ink::CREAM, Ink::BLACK);
        (0..16).filter(|&y| grid.get(0, y) == cursor).collect()
    }

    const NOTHING: Option<Cell> = Some(Cell {
        glyph: 0,
        ink: Ink::BLACK,
        ground: Ink::BLACK,
    });

    #[test]
    fn a_list_turns_its_pages() {
        let Scene { frames } = scene("party", &agents(8));
        assert_eq!(frames.len(), 8 * 12);
        for (t, grid) in frames.iter().enumerate() {
            let (item, page) = (t / 12, t / 36);
            assert!(
                says(grid, 12, 0, &(page + 1).to_string(), Ink::CREAM),
                "{t}"
            );
            assert!(says(grid, 13, 0, "/3", Ink::STONE), "{t}");
            let first = ["Claude", "Codex", "OpenCode"][page];
            let ink = [Ink::GOLD, Ink::ICE, Ink::WHITE][page];
            assert!(says(grid, 5, 3, first, ink), "{t}");
            // The cursor goes with the active item, and winks.
            let row = 4 + 4 * (item % 3) as i32;
            let there = if t % 6 < 5 { vec![row] } else { vec![] };
            assert_eq!(cursors(grid), there, "{t}");
            for nth in 0..3 {
                let y = 3 + 4 * nth;
                let expected = match () {
                    _ if page == 2 && nth == 2 => NOTHING,
                    _ => cell('┌', Ink::ASH, Ink::BLACK),
                };
                assert_eq!(grid.get(1, y), expected, "{t}, {nth}");
            }
        }
        // The last page has two items, and nothing where the third would be.
        let empty = (1..=14).flat_map(|x| (11..=14).map(move |y| (x, y)));
        assert!(empty.clone().all(|(x, y)| frames[95].get(x, y) == NOTHING));
        assert!(!empty.clone().all(|(x, y)| frames[0].get(x, y) == NOTHING));
    }

    #[test]
    fn numbers_at_zero_take_their_own_ink() {
        let Scene { frames } = scene("party", &agents(4));
        let old = &frames[0];
        assert!(says(old, 9, 4, "♡5", Ink::WINE));
        assert!(says(old, 5, 5, "†", Ink::GOLD));
        assert!(says(old, 6, 5, "296", Ink::CREAM));
        let new = &frames[36];
        assert!(says(new, 9, 4, "♡0", Ink::DUSK));
        assert!(says(new, 5, 5, "†0", Ink::ASH));
    }

    #[test]
    fn the_party_shows_its_ranks_and_the_streak() {
        let mut snapshot = Snapshot::example();
        let party = |snapshot: &Snapshot| {
            // At the levels 15, 8 and 2.
            let pals = choose("claude, codex, gemini", &snapshot.agents).unwrap();
            let items = Items::Agents(pals);
            draw(&shipped("party"), &profile(snapshot), &items).unwrap()
        };
        let star = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        let torch = |ink| cell('⟁', ink, Ink::BLACK);
        let mut lit = Vec::new();
        for (t, grid) in party(&snapshot).frames.iter().enumerate() {
            // Whichever is active.
            for (y, level, ink) in [
                (3, "Ŀ15", Ink::GOLD),
                (7, "Ŀ8", Ink::WOOD),
                (11, "Ŀ2", Ink::ASH),
            ] {
                assert_eq!(grid.get(1, y), cell('┌', ink, Ink::BLACK), "{t}, {y}");
                assert!(says(grid, 5, y + 1, level, Ink::CREAM), "{t}, {y}");
                assert_eq!(star.contains(&grid.get(4, y)), y == 3, "{t}, {y}");
            }
            assert!(says(grid, 7, 0, "276", Ink::CREAM), "{t}");
            lit.push(grid.get(6, 0));
        }
        assert!(lit.contains(&torch(Ink::GOLD)) && lit.contains(&torch(Ink::PINK)));

        let mut come = snapshot.come();
        // Four digits still leave a cell to the frame before the page.
        come.streak = 1_276;
        snapshot.progress = Some(come.clone());
        let grid = &party(&snapshot).frames[0];
        assert!(says(grid, 7, 0, "1276", Ink::CREAM));
        assert_eq!(grid.get(11, 0), cell('─', Ink::KHAKI, Ink::BLACK));
        come.streak = 0;
        snapshot.progress = Some(come);
        let Scene { frames } = party(&snapshot);
        assert!(frames.iter().all(|grid| says(grid, 6, 0, "⟁0", Ink::ASH)));
    }

    #[test]
    fn art_follows_the_active_item() {
        let Scene { frames } = scene("spells", &languages(4));
        assert_eq!(frames.len(), 4 * 22);
        for (item, words, x, ink) in [
            (0, "Python 61%", 3, Ink::GREEN),
            (1, "JS 14%", 5, Ink::PINK),
            (2, "TS 13%", 5, Ink::BLUE),
            (3, "Rust 9%", 5, Ink::GOLD),
        ] {
            let grid = &frames[item * 22 + 5];
            assert!(says(grid, x, 13, words, Ink::CREAM), "{words}");
            assert!(says(grid, 6, 5, "◉", ink) && says(grid, 9, 5, "◉", ink));
        }
        // The eyes close now and then.
        assert!(says(&frames[30], 6, 5, "─", Ink::PINK));
    }

    #[test]
    fn the_party_has_its_boxes_and_hatches() {
        let Scene { frames } = scene("party", &agents(8));
        looks(
            &frames[4],
            [
                "┌Ŀ79──⟁276──1/3┐",
                "│♦ octo-hero ♦♦│",
                "│──────────────│",
                "│┌─┐ Claude ▟🮏▙│",
                "►│⌤│ Ŀ1  ♡5▟▒▒🮌│",
                "│└─┘ †296  ▜🮎🮎▛│",
                "│──────────────│",
                "│┌─┐ Copilot▟🮏▙│",
                "││🕱│ Ŀ1  ♡4▟▒▒🮌│",
                "│└─┘ †56   ▜🮎🮎▛│",
                "│──────────────│",
                "│┌─┐ Devin  ▟🮏▙│",
                "││☠│ Ŀ1  ♡1▟▒▒🮌│",
                "│└─┘ †1    ▜🮎🮎▛│",
                "│              │",
                "└──────────────┘",
            ],
        );
        // A name takes the cells of its letters from the hatch, and no more.
        looks(
            &frames[78],
            [
                "┌Ŀ79──⟁276──3/3┐",
                "│♦ octo-hero ♦♦│",
                "│──────────────│",
                "│┌─┐ OpenCode🮏▙│",
                "►│⊙│ Ŀ1  ♡0▟▒▒🮌│",
                "│└─┘ †0    ▜🮎🮎▛│",
                "│──────────────│",
                "│┌─┐ Pi     ▟🮏▙│",
                "││⊤│ Ŀ1  ♡0▟▒▒🮌│",
                "│└─┘ †0    ▜🮎🮎▛│",
                "│──────────────│",
                "│              │",
                "│              │",
                "│              │",
                "│              │",
                "└──────────────┘",
            ],
        );
        for (x, y, ink) in [
            (1, 1, Ink::NAVY),
            (3, 1, Ink::CREAM),
            (1, 6, Ink::NAVY),
            (2, 4, Ink::GOLD),
            (2, 8, Ink::BLUE),
            (5, 11, Ink::VIOLET),
            (12, 4, Ink::NAVY),
        ] {
            assert_eq!(frames[4].get(x, y).unwrap().ink, ink, "{x}, {y}");
        }
    }

    #[test]
    fn the_spells_have_their_hood_and_its_sparks() {
        let Scene { frames } = scene("spells", &languages(4));
        let grid = &frames[27];
        looks(
            grid,
            [
                "┌──────────────┐",
                "│ your spells. │",
                "│           ⟁  │",
                "│ ⟁   ╱⋰⋱╲   ⟁ │",
                "│   ╱⋰    ⋱╲   │",
                "│⟁  │ ◉∙∙◉ │  ⟁│",
                "│   │ ∿∿∿∿ │   │",
                "│─╱⋰        ⋱╲─│",
                "│┌─▼▼──────▼▼─┐│",
                "││┌─┐┌─┐┌─┐┌─┐││",
                "│││%││⟁││♦││⊡│││",
                "││└─┘└☝┘└─┘└─┘││",
                "││            ││",
                "││   JS 14%   ││",
                "│└────────────┘│",
                "└──────────────┘",
            ],
        );
        for (x, y, ink) in [
            (2, 1, Ink::INDIGO),
            (7, 1, Ink::GOLD),
            (6, 3, Ink::INDIGO),
            (8, 3, Ink::VIOLET),
            (4, 5, Ink::INK),
            (7, 6, Ink::VIOLET),
            (1, 8, Ink::GOLD),
            (3, 8, Ink::VIOLET),
            (1, 9, Ink::INDIGO),
            (2, 9, Ink::ASH),
            (5, 9, Ink::CREAM),
            (6, 11, Ink::WHITE),
        ] {
            assert_eq!(grid.get(x, y).unwrap().ink, ink, "{x}, {y}");
        }
        for (item, glyph, own) in [(0, '%', Ink::GREEN), (1, '⟁', Ink::PINK)] {
            let frames = &frames[item * 22..][..22];
            for (x, y, ink) in [
                (12, 2, Ink::NAVY),
                (2, 3, Ink::NAVY),
                (13, 3, Ink::INK),
                (1, 5, Ink::NAVY),
                (14, 5, Ink::INK),
            ] {
                let looks = [ink, Ink::BLACK].map(|ink| cell(glyph, ink, Ink::BLACK));
                let seen: Vec<_> = frames.iter().map(|grid| grid.get(x, y)).collect();
                assert!(seen.iter().all(|cell| looks.contains(cell)), "{x}, {y}");
                assert!(looks.iter().all(|look| seen.contains(look)), "{x}, {y}");
            }
            let x = 3 + 3 * item as i32;
            assert!(
                frames
                    .iter()
                    .all(|grid| grid.get(x, 10) == cell(glyph, own, Ink::BLACK))
            );
        }
    }

    #[test]
    fn a_long_name_stays_between_the_walls_of_the_spells() {
        let spoken = |name: &str, percent| {
            Items::Languages(vec![Tongue {
                name: name.to_owned(),
                glyph: '✕',
                ink: Ink::KHAKI,
                percent,
            }])
        };
        for (name, percent, words) in [
            ("C", 5, "││    C 5%    ││"),
            ("Dockerfile", 5, "││Dockerfi… 5%││"),
            ("PowerShell", 15, "││PowerSh… 15%││"),
            ("Jupyter Notebook", 100, "││Jupyte… 100%││"),
        ] {
            let grid = &scene("spells", &spoken(name, percent)).frames[0];
            for (x, c) in (0..).zip(words.chars()) {
                let ink = match x {
                    0 | 15 => Ink::KHAKI,
                    1 | 14 => Ink::INDIGO,
                    _ => Ink::CREAM,
                };
                let shown = grid.get(x, 13);
                assert!(shown == cell(c, ink, Ink::BLACK) || c == ' ', "{name}: {x}");
            }
        }
        // A list of one's own has the room it gives itself.
        let mut own = shipped("spells");
        own.common.text.retain(|text| text.at.1 != 13);
        own.item.text[0].say = "{language.name}".to_owned();
        let items = spoken("PowerShell", 15);
        let own = draw(&own, &profile(&Snapshot::example()), &items).unwrap();
        assert!(says(&own.frames[0], 3, 10, "PowerShell", Ink::KHAKI));
    }

    #[test]
    fn fewer_languages_have_fewer_boxes() {
        for count in 1..=4 {
            let Scene { frames } = scene("spells", &languages(count));
            assert_eq!(frames.len(), count * 22);
            let boxes = |grid: &Grid| (2..=13).filter(|&x| grid.get(x, 9) != NOTHING).count();
            assert!(
                frames.iter().all(|grid| boxes(grid) == count * 3),
                "{count}"
            );
        }
    }

    #[test]
    fn an_empty_list_draws_nothing() {
        let snapshot = Snapshot::example();
        for (name, items) in [("party", agents(0)), ("spells", languages(0))] {
            assert!(draw(&shipped(name), &profile(&snapshot), &items).is_none());
        }
    }

    #[test]
    fn lists_are_pure_and_fit() {
        let mut snapshot = Snapshot::example();
        let spots = [(0, 4), (0, 8), (0, 12), (12, 0), (13, 0), (14, 0)];
        for login in ["o", "a-login-of-thirty-nine-letters-is-the-m"] {
            snapshot.login = login.to_owned();
            for count in 1..=8 {
                let party = draw(&shipped("party"), &profile(&snapshot), &agents(count));
                check(&party.unwrap(), &spots);
            }
        }
        for count in 1..=4 {
            check(&scene("spells", &languages(count)), &[]);
        }
        // Whatever the data say, no word touches the frame.
        let long = Items::Agents(vec![Pal {
            id: "",
            name: "a-name-far-too-long".to_owned(),
            glyph: '⌤',
            ink: Ink::GOLD,
            hearts: 5,
            merged: 4_294_967_295,
        }]);
        check(&scene("party", &long), &spots);
        let long = Items::Languages(vec![Tongue {
            name: "Jupyter Notebook".to_owned(),
            glyph: '✕',
            ink: Ink::KHAKI,
            percent: 100,
        }]);
        check(&scene("spells", &long), &[]);
    }

    /// The first moments are those of the approved screens.
    #[test]
    #[ignore = "draws out/lists/*.ppm and *.gif, to be looked at"]
    fn pictures_of_every_list() {
        fs::create_dir_all("out/lists").unwrap();
        for (name, items, moments) in [
            ("party", agents(8), [5, 42, 78, 90]),
            ("spells", languages(4), [5, 27, 71, 44]),
        ] {
            let Scene { frames } = scene(name, &items);
            for t in moments {
                save(&format!("out/lists/{name}-{t}"), &frames[t]);
            }
            let gif = encode(&[frames]).unwrap();
            println!("{name}: {} KB", gif.len() / 1024);
            fs::write(format!("out/lists/{name}.gif"), gif).unwrap();
        }
    }
}
