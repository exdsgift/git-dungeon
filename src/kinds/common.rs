//! What every screen says in its file: its frame and title, and pictures and texts.

use crate::grid::{Grid, SIDE, columns, letters, start};
use crate::paint::{self, Cells};
use crate::palette::Ink;
use crate::screen::{Art, Common, Text};
use crate::slots::Scope;

/// Draws the frame of a screen, then its pictures, its texts and its title over it.
pub fn common(grid: &mut Grid, common: &Common, scope: &Scope, t: usize) {
    pictures(grid, common, scope, t);
    words(grid, common, scope, t);
}

/// The frame, and the pictures over it.
pub fn pictures(grid: &mut Grid, common: &Common, scope: &Scope, t: usize) {
    paint::border(grid, (0, 0), (SIDE, SIDE), Ink::KHAKI);
    for one in &common.art {
        art(grid, one, (0, 0), scope, t);
    }
}

/// The cells that the pictures cover at a moment.
pub fn pictured(common: &Common, t: usize) -> Cells {
    let shown = common.art.iter().filter(|art| is_its_beat(art, t));
    let cells = shown.flat_map(|art| {
        let rows = (art.at.1..).zip(&art.rows);
        rows.flat_map(|(y, row)| {
            let marks = (art.at.0..).zip(row);
            let marks = marks.filter(|(_, mark)| mark.glyph != ' ');
            marks.map(move |(x, _)| (x, y))
        })
    });
    cells.collect()
}

/// The texts, and the title on the frame.
pub fn words(grid: &mut Grid, common: &Common, scope: &Scope, t: usize) {
    for one in &common.text {
        text(grid, one, (0, 0), scope, t);
    }
    let count = common.count.as_ref();
    let count = count.and_then(|count| scope.fill(count).parse().ok());
    let title = |width| scope.fill_within(&common.title, width);
    paint::header(grid, title, common.sign, count);
}

fn is_its_beat(art: &Art, t: usize) -> bool {
    let (nth, beats) = art.beat;
    t / art.every % beats == nth - 1
}

/// Draws a picture, whose place is counted from `corner`, if it is its beat.
pub fn art(grid: &mut Grid, art: &Art, corner: (i32, i32), scope: &Scope, t: usize) {
    if !is_its_beat(art, t) {
        return;
    }
    let flicker = paint::flicker(&art.flicker, t);
    let (left, top) = (corner.0 + art.at.0, corner.1 + art.at.1);
    for (y, row) in (top..).zip(&art.rows) {
        for (x, mark) in (left..).zip(row) {
            if mark.glyph != ' ' {
                let (glyph, ink) = paint::alive(mark.glyph, scope.tint(&mark.ink), t);
                let ink = flicker.filter(|_| !mark.is_steady).unwrap_or(ink);
                grid.put(x, y, glyph, ink, mark.ground);
            }
        }
    }
}

/// Writes a text, whose place is counted from `corner`. A name that does not fit is cut.
pub fn text(grid: &mut Grid, text: &Text, corner: (i32, i32), scope: &Scope, t: usize) {
    let (x, y) = (corner.0 + text.at.0, corner.1 + text.at.1);
    let whole = letters(&scope.fill(&text.say)).count() as i32;
    let Some(width) = fit(x, y, whole, text.center) else {
        return;
    };
    let say = scope.fill_within(&text.say, width as usize);
    let start = start(x, letters(&say).count() as i32, text.center);
    // Texts on different rows do not blink together.
    let blink = text
        .blink
        .as_ref()
        .filter(|_| (t + 5 * y as usize) % 12 >= 9);
    let zero = text.zero.as_ref().filter(|_| scope.is_zero(&text.say));
    let ink = scope.tint(blink.or(zero).unwrap_or(&text.ink));
    // The gleam goes on every two moments, then rests; the loop of a title holds two of its rounds.
    let gleam = t % 48 / 2;
    for ((i, c), x) in letters(&say).enumerate().zip(start..) {
        let (glyph, ink) = match blink {
            None if text.shine && i == gleam => (c, Ink::WHITE),
            // A flame whose number is zero is out.
            None if zero.is_some() && c == '⟁' => (c, ink),
            // An icon from the data may be a flame, but it only stands for a name.
            None if text.say.contains(c) => paint::alive(c, ink, t),
            _ => (c, ink),
        };
        grid.put(x, y, glyph, ink, Ink::BLACK);
    }
}

/// How many letters fit of a text of `whole` ones.
fn fit(x: i32, y: i32, whole: i32, center: bool) -> Option<i32> {
    let columns = columns(x, y);
    let fits = |&width: &i32| {
        let start = start(x, width, center);
        columns.contains(&start) && columns.contains(&(start + width - 1))
    };
    (1..=whole).rev().find(fits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Repo, Snapshot};
    use crate::grid::Cell;
    use crate::kinds::tests::{HERO, repo, scope};
    use crate::kinds::{place, room};
    use crate::paint::tests::cell;
    use crate::screen::{Library, Tint};
    use crate::story::room::visit;
    use crate::weather::Weather;

    /// What a row of the screen says at a moment, as cells.
    fn row(one: &Text, y: i32, repo: &Repo, t: usize) -> Vec<Option<Cell>> {
        let mut grid = Grid::new();
        text(
            &mut grid,
            one,
            (0, 0),
            &scope(&Snapshot::example(), repo),
            t,
        );
        (0..SIDE).map(|x| grid.get(x, y)).collect()
    }

    #[test]
    fn a_picture_shows_in_its_beat() {
        let fight = r#"
kind = "fight"
[[art]]
at = [4, 5]
glyphs = ["∘"]
ink = "navy"
every = 3
beat = [2, 3]
"#;
        let files = [("fights/x.toml".to_owned(), fight.to_owned())];
        let library = Library::parse(&files).unwrap();
        let (snapshot, repo) = (Snapshot::example(), repo("atlas", 0, 0));
        let shows = |&t: &usize| {
            let mut grid = Grid::new();
            super::common(
                &mut grid,
                &library.fights["x"].common,
                &scope(&snapshot, &repo),
                t,
            );
            grid.get(4, 5) == cell('∘', Ink::NAVY, Ink::BLACK)
        };
        let shown: Vec<_> = (0..18).filter(shows).collect();
        assert_eq!(shown, [3, 4, 5, 12, 13, 14]);
    }

    #[test]
    fn a_picture_goes_through_its_inks() {
        let fight = r#"
kind = "fight"
[[art]]
at = [4, 5]
glyphs = ["⟁◉∘"]
grounds = ["i  "]
flicker = ["wine", "pink", "cream"]
"#;
        let files = [("fights/x.toml".to_owned(), fight.to_owned())];
        let library = Library::parse(&files).unwrap();
        let (snapshot, repo) = (Snapshot::example(), repo("atlas", 0, 0));
        for t in 0..96 {
            let mut grid = Grid::new();
            super::common(
                &mut grid,
                &library.fights["x"].common,
                &scope(&snapshot, &repo),
                t,
            );
            let ink = [Ink::WINE, Ink::PINK, Ink::CREAM][t / 3 % 3];
            // The flame does not tremble towards gold, but an eye still closes.
            let eye = if (30..33).contains(&(t % 48)) {
                '─'
            } else {
                '◉'
            };
            let shown = [4, 5, 6].map(|x| grid.get(x, 5));
            let expected = [('⟁', Ink::INK), (eye, Ink::BLACK), ('∘', Ink::BLACK)];
            assert_eq!(
                shown,
                expected.map(|(c, ground)| cell(c, ink, ground)),
                "{t}"
            );
        }
    }

    /// What `say` leaves on an empty row when it is written plainly from column `x`.
    fn plain(x: i32, say: &str, ink: Ink) -> Vec<Option<Cell>> {
        let mut grid = Grid::new();
        grid.say(x, 0, say, ink, Ink::BLACK);
        (0..SIDE).map(|x| grid.get(x, 0)).collect()
    }

    fn says(at: (i32, i32), say: &str) -> Text {
        Text {
            at,
            ink: Tint::Ink(Ink::CREAM),
            say: say.to_owned(),
            center: false,
            blink: None,
            shine: false,
            zero: None,
        }
    }

    #[test]
    fn a_text_ends_before_the_frame_or_with_the_screen() {
        for (at, center, name, x, expected) in [
            ((2, 5), false, "a-dozen-odds", 2, "a-dozen-odds"),
            ((2, 5), false, "fourteen-signs", 2, "fourteen-sig…"),
            ((2, 0), false, "fourteen-signs", 2, "fourteen-signs"),
            ((2, 0), false, "fifteen-letters", 2, "fifteen-lette…"),
            ((0, 5), false, "a-name-of-seventeen", 0, "a-name-of-seven…"),
            ((8, 5), true, "octo-hero", 4, "octo-hero"),
            ((8, 5), true, "octohero", 4, "octohero"),
            ((8, 5), true, "fourteen-signs", 1, "fourteen-signs"),
            ((8, 5), true, "fifteen-letters", 1, "fifteen-lette…"),
            ((3, 5), true, "octohero", 1, "octo…"),
        ] {
            let mut one = says(at, "{repo.name}");
            one.center = center;
            let row = row(&one, at.1, &repo(name, 0, 0), 0);
            assert_eq!(row, plain(x, expected, Ink::CREAM), "{name} at {at:?}");
        }
        let nothing = row(&says((2, 5), "{repo.language}"), 5, &repo("atlas", 0, 0), 0);
        assert_eq!(nothing, plain(0, "", Ink::CREAM));
    }

    #[test]
    fn a_name_is_cut_and_what_follows_it_stays() {
        let long = "a-name-of-seventeen";
        for (at, center, say, x, expected) in [
            (
                (2, 5),
                false,
                "{repo.name} {repo.stars}",
                2,
                "a-name-o… 128",
            ),
            (
                (2, 5),
                false,
                "★{repo.stars} {repo.name}",
                2,
                "★128 a-name-…",
            ),
            (
                (8, 5),
                true,
                "{repo.name} {repo.stars}%",
                1,
                "a-name-o… 128%",
            ),
            // Two names give way together, and the short one is left alone.
            ((2, 5), false, "{repo.name} {repo.name}", 2, "a-nam… a-nam…"),
            (
                (0, 0),
                false,
                "{repo.language} {repo.name}",
                0,
                "Rust a-name-of-…",
            ),
            // With no room for any name the end goes, as in a text without names.
            ((13, 5), false, "{repo.name} {repo.stars}", 13, "a…"),
        ] {
            let mut one = says(at, say);
            one.center = center;
            let mut repo = repo(long, 128, 0);
            repo.language = Some("Rust".to_owned());
            let row = row(&one, at.1, &repo, 0);
            assert_eq!(row, plain(x, expected, Ink::CREAM), "{say}");
        }
        // So it is in a title, which leaves room for its count.
        let common = Common {
            title: "{repo.name} {repo.issues}".to_owned(),
            count: Some("{repo.stars}".to_owned()),
            sign: '★',
            art: Vec::new(),
            text: Vec::new(),
        };
        let mut grid = Grid::new();
        let (snapshot, repo) = (Snapshot::example(), repo(long, 128, 42));
        super::common(&mut grid, &common, &scope(&snapshot, &repo), 0);
        let title = plain(1, "a-name… 42★", Ink::CREAM);
        assert_eq!(
            (1..12).map(|x| grid.get(x, 0)).collect::<Vec<_>>(),
            title[1..12]
        );
    }

    #[test]
    fn the_shine_crosses_the_letters() {
        let mut one = says((4, 2), "{repo.name}");
        one.shine = true;
        let repo = repo("octohero", 0, 0);
        for t in 0..96 {
            let mut expected = plain(4, "octohero", Ink::CREAM);
            let x = 4 + t % 48 / 2;
            if x < 12 {
                expected[x] = cell(
                    "octohero".chars().nth(x - 4).unwrap(),
                    Ink::WHITE,
                    Ink::BLACK,
                );
            }
            assert_eq!(row(&one, 2, &repo, t), expected, "{t}");
        }
    }

    #[test]
    fn a_text_blinks_and_each_row_has_its_own_time() {
        let out = |y: i32, blink| {
            let mut one = says((2, y), "⟁ start");
            one.blink = Some(Tint::Ink(blink));
            one.shine = true;
            let repo = repo("atlas", 0, 0);
            let is_out = |&t: &usize| row(&one, y, &repo, t) == plain(2, "⟁ start", blink);
            (0..12).filter(is_out).collect::<Vec<_>>()
        };
        let times: Vec<_> = [2, 3, 5].map(|y| out(y, Ink::STONE)).to_vec();
        assert!(times.iter().all(|times| times.len() == 3), "{times:?}");
        assert!((1..3).all(|i| !times[..i].contains(&times[i])), "{times:?}");
        // In black there is nothing left of it.
        assert_eq!(out(2, Ink::BLACK), times[0]);
    }

    #[test]
    fn only_what_the_file_writes_is_alive() {
        let repo = repo("⟁◉", 0, 0);
        let own = |t| row(&says((2, 5), "⟁◉"), 5, &repo, t);
        let given = |t| row(&says((2, 5), "{repo.name}"), 5, &repo, t);
        assert_eq!(
            own(30)[2..4],
            [
                cell('⟁', Ink::GOLD, Ink::BLACK),
                cell('─', Ink::CREAM, Ink::BLACK)
            ]
        );
        assert_eq!(own(3), plain(2, "⟁◉", Ink::CREAM));
        assert!((0..96).all(|t| given(t) == plain(2, "⟁◉", Ink::CREAM)));
    }

    #[test]
    fn a_text_of_nothing_but_zeros_takes_its_own_ink() {
        for (say, stars, issues, ink) in [
            ("♡{repo.stars}", 0, 0, Ink::ASH),
            ("♡{repo.stars}", 10, 0, Ink::CREAM),
            ("{repo.stars}/{repo.issues}", 0, 3, Ink::CREAM),
            ("{repo.name} 0", 0, 0, Ink::CREAM),
        ] {
            let mut one = says((2, 5), say);
            one.zero = Some(Tint::Ink(Ink::ASH));
            let repo = repo("atlas", stars, issues);
            let filled = scope(&Snapshot::example(), &repo).fill(say);
            assert_eq!(row(&one, 5, &repo, 0), plain(2, &filled, ink), "{filled}");
        }
    }

    #[test]
    fn a_flame_whose_number_is_zero_is_out() {
        let mut one = says((2, 5), "⟁{repo.stars}");
        one.zero = Some(Tint::Ink(Ink::ASH));
        let inks = |stars| {
            let repo = repo("atlas", stars, 0);
            let ink = |t| row(&one, 5, &repo, t)[2].unwrap().ink;
            (0..96).map(ink).collect::<std::collections::BTreeSet<_>>()
        };
        assert_eq!(Vec::from_iter(inks(0)), [Ink::ASH]);
        assert_eq!(Vec::from_iter(inks(1)), [Ink::GOLD, Ink::CREAM]);
        // Anything else lives on.
        one.say = "◉{repo.stars}".to_owned();
        let eye = row(&one, 5, &repo("atlas", 0, 0), 30)[2];
        assert_eq!(eye, cell('─', Ink::ASH, Ink::BLACK));
    }

    #[test]
    fn places_and_rooms_show_their_pictures_and_texts() {
        let more = r#"
[[art]]
at = [0, 9]
glyphs = ["◉ ◉"]
inks = ["g y"]
grounds = ["  I"]

[[text]]
at = [1, 14]
ink = "ice"
say = "{repo.name}"

[[text]]
at = [14, 0]
ink = "pink"
say = "!"
"#;
        let files = [
            (
                "places/x.toml",
                include_str!("../../assets/places/tower.toml"),
            ),
            (
                "rooms/x.toml",
                include_str!("../../assets/rooms/tower.toml"),
            ),
        ];
        let files = files.map(|(path, text)| (path.to_owned(), text.to_owned() + more));
        let files = files.map(|(path, text)| (path, text.replace("count = ", "# ")));
        let library = Library::parse(&files).unwrap();
        let (snapshot, repo) = (Snapshot::example(), repo("atlas", 3, 0));
        let scope = scope(&snapshot, &repo);
        let room = &library.rooms["x"];
        let visit = visit(room, repo.stars);
        for scene in [
            place::draw(&library.places["x"], Weather::Clear, &scope, &[], &HERO),
            room::draw(room, &visit, &scope, &[], &HERO, 0, 1),
        ] {
            let grid = &scene.frames[5];
            for (x, y, expected) in [
                (0, 9, cell('◉', Ink::GOLD, Ink::BLACK)),
                (2, 9, cell('◉', Ink::CREAM, Ink::INDIGO)),
                (1, 14, cell('a', Ink::ICE, Ink::BLACK)),
                (14, 0, cell('!', Ink::PINK, Ink::BLACK)),
                (1, 0, cell('a', Ink::CREAM, Ink::BLACK)),
            ] {
                assert_eq!(grid.get(x, y), expected, "{x}, {y}");
            }
        }
    }
}
