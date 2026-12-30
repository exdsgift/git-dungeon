//! What every file written by hand goes through: its TOML, and the checks of the values that the
//! screens and the configuration have in common.

use super::Kind;
use crate::font;
use crate::grid::letters;
use crate::palette::{Ink, NAMES};
use serde::de::DeserializeOwned;
use std::{fmt, slice};

/// The first line that opens a list of blocks with single brackets, and what to say of it.
fn single_brackets(text: &str) -> Option<(usize, String)> {
    text.lines().zip(1..).find_map(|(row, line)| {
        let (name, _) = row.trim().strip_prefix('[')?.split_once(']')?;
        let one = match name.strip_prefix("item.").unwrap_or(name) {
            "text" => "a text",
            "art" => "an art",
            "pose" => "a pose",
            "picture" => "a picture",
            _ => return None,
        };
        let what = format!("write [[{name}]] with double brackets, one block {one}");
        Some((line, what))
    })
}

/// What the TOML of a file says, or the problems with it. `top` has the keys of the whole file.
pub fn parse<Raw: DeserializeOwned>(
    path: &str,
    text: &str,
    top: &[&str],
) -> Result<Raw, Vec<String>> {
    // Some editors on Windows begin a file with a byte order mark.
    let text = text.trim_start_matches('\u{feff}');
    let refused = |error| vec![format!("{path}, {}", plainly(&error, text))];
    let table = toml::from_str(text).map_err(refused)?;
    let mut lost = Vec::new();
    misplaced(&table, "", top, &mut lost);
    if !lost.is_empty() {
        return Err(lost.iter().map(|what| format!("{path}, {what}")).collect());
    }
    toml::from_str(text).map_err(refused)
}

/// The keys that a block has in common with a whole file.
const SHARED: [(&str, &str); 6] = [
    ("art", "at"),
    ("art", "every"),
    ("cursor", "at"),
    ("picture", "show"),
    ("pose", "every"),
    ("text", "at"),
];

/// Notes the keys of the whole file that are written below one of its tables: TOML gives them to it.
fn misplaced(table: &toml::Table, inside: &str, top: &[&str], found: &mut Vec<String>) {
    for (name, value) in table {
        let (blocks, header) = match value {
            toml::Value::Array(blocks) => (&blocks[..], format!("[[{inside}{name}]]")),
            one => (slice::from_ref(one), format!("[{inside}{name}]")),
        };
        for block in blocks.iter().filter_map(toml::Value::as_table) {
            for key in block.keys().map(String::as_str) {
                let what = format!("{key}: it is below {header}; move it above the first table");
                let is_lost = top.contains(&key) && !SHARED.contains(&(name, key));
                if is_lost && !found.contains(&what) {
                    found.push(what);
                }
            }
            misplaced(block, &format!("{inside}{name}."), top, found);
        }
    }
}

/// Where an error is and what to do about it, in the words of the other problems.
fn plainly(error: &toml::de::Error, text: &str) -> String {
    // toml stops past such a header, or calls its block a map: tell the cause itself.
    if let Some((line, what)) = single_brackets(text) {
        return format!("line {line}: {what}");
    }
    let span = error.span().unwrap_or_default();
    // An error at the very end belongs to the last line, not to the one after it.
    let before = &text.as_bytes()[..span.start.min(text.len().saturating_sub(1))];
    let line = 1 + before.iter().filter(|&&byte| byte == b'\n').count();
    let said = error.message().lines().next().unwrap_or_default();
    // What is said of an unknown field is about a key, and not about the value of one.
    let key = text.get(..span.start).and_then(key_at_the_end);
    let key = key.filter(|_| !said.starts_with("unknown field"));
    if let Some((at, slot)) = bare_slot(text, span.start) {
        let key = key_at_the_end(&text[..at]).map(|(key, _)| format!(", {key}"));
        let key = key.unwrap_or_default();
        return format!("line {line}{key}: write it in quotes, as {slot:?}");
    }
    // toml stops at the comma of `= (8, 10)`, where no bracket is left to see.
    let row = text.lines().nth(line - 1).unwrap_or_default();
    let round = row
        .split_once('=')
        .filter(|_| said.starts_with("unexpected key or value"));
    if let Some((key, _)) = round.filter(|(_, value)| value.trim_start().starts_with('(')) {
        return format!("line {line}, {}: {SQUARE}", key.trim());
    }
    let found = text.get(span).unwrap_or_default();
    match (in_our_words(said, found, key), key) {
        (Some(what), Some((key, _))) => format!("line {line}, {key}: {what}"),
        (Some(what), None) => format!("line {line}: {what}"),
        (None, _) => format!("line {line}: {said}"),
    }
}

const SQUARE: &str = "lists take square brackets, as in [1, 7]";

/// A `{slot}` without quotes, and where it begins: toml stops at its closing brace.
fn bare_slot(text: &str, error: usize) -> Option<(usize, &str)> {
    let at = text.get(..error)?.rfind('{')?;
    let slot = text.get(at..=error)?;
    let name = slot.strip_prefix('{')?.strip_suffix('}')?;
    let is_name = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '.');
    is_name.then_some((at, slot))
}

/// The key of the value that comes after `text`, if it is on the same line, and whether the value
/// is one of a list.
fn key_at_the_end(text: &str) -> Option<(&str, bool)> {
    let line = text.rsplit('\n').next()?;
    let (left, right) = line.rsplit_once('=')?;
    let left = left.trim_end();
    // In a table on one line others come before it, and a name in quotes may have spaces.
    let start = match left.strip_suffix('"') {
        Some(name) => name.rfind('"')?,
        None => left.rfind(['{', ',', ' ', '\t']).map_or(0, |at| at + 1),
    };
    Some((&left[start..], !right.trim().is_empty()))
}

/// What toml or serde `said` of the value `found`, told as what to write instead. None for the
/// mistakes they name well enough.
fn in_our_words(said: &str, found: &str, key: Option<(&str, bool)>) -> Option<String> {
    let (_, wanted) = said.rsplit_once("expected ")?;
    if said.starts_with("unknown field") {
        let known = wanted.replace('`', "");
        return Some(format!("{found} means nothing here; use {known}"));
    }
    let name = found.trim_matches(['[', ']']);
    let in_a_name = |c: char| c.is_alphanumeric() || "_-.".contains(c);
    if key.is_none() && found.starts_with('[') && name.chars().all(in_a_name) {
        return Some(if found.starts_with("[[") {
            format!("write [{name}] with single brackets, there is only one")
        } else {
            format!("{name} is no table; write {name} = above the first table")
        });
    }
    // Curly quotes, and the one quote of a pair that was typed.
    let plain = found.trim_matches(['“', '”', '"', '\'']);
    let in_quotes = || format!("write it in quotes, as {plain:?}");
    Some(match wanted {
        // By its first letter toml takes a word without quotes for nan, inf, true or false.
        "literal string" | "`nan`" | "`inf`" | "`true`" | "`false`" => match found.chars().next() {
            None => "its value is missing".to_owned(),
            Some('0'..='9' | '+' | '-') => format!("{found} is neither a number nor in quotes"),
            Some('(') => SQUARE.to_owned(),
            // What the key takes is not known here: this is true of every one.
            Some(_) => {
                format!("write a word in quotes, as {plain:?}; numbers, true and false go without")
            }
        },
        "a string" if found.starts_with(['[', '{']) => {
            "it is one text; write it in quotes, without brackets".to_owned()
        }
        "a string" => in_quotes(),
        "a sequence" if key.is_none_or(|(_, is_listed)| is_listed) => {
            "it is a list of points; write [[1, 7], [14, 7]]".to_owned()
        }
        "a sequence" if found.contains('\n') => "it is a list; write [...]".to_owned(),
        "a sequence" => format!("it is a list; write [{found}]"),
        "any valid TOML value" => format!("{found} is too large a number"),
        "i32" | "i64" if said.starts_with("invalid value") => {
            format!("{found} is too large a number")
        }
        "i32" | "i64" => {
            format!("{found} is no whole number; write it without quotes or decimals")
        }
        "a boolean" => {
            format!("{found} is neither true nor false; write one of them, without quotes")
        }
        "a map" => {
            let name = key.map_or("NAME", |(key, _)| key);
            format!("it is a table; write [{name}] and its lines below")
        }
        _ if said.starts_with("invalid type") => format!("it needs {wanted}"),
        _ => return None,
    })
}

/// Turns what one file says into what gets drawn, and notes all that is wrong with it. Whatever
/// cannot be understood is stood in for, as a file with a problem is refused in the end.
///
/// A `place` is where in the file a value is: its key at the top, else the table around it.
pub struct Check {
    pub(super) file: String,
    pub(super) kind: Kind,
    /// The slots that mean something in this file.
    pub(super) slots: Vec<&'static str>,
    pub(super) problems: Vec<String>,
}

impl Check {
    /// For a file that is no screen, and so has no slots.
    pub fn plain(file: String) -> Check {
        Check {
            file,
            // Matters only to what reads a screen.
            kind: Kind::Fight,
            slots: Vec::new(),
            problems: Vec::new(),
        }
    }

    pub fn into_problems(self) -> Vec<String> {
        self.problems
    }

    /// Notes a problem, unless the same is already there, as when a row repeats a letter.
    pub fn wrong(&mut self, place: &str, what: impl fmt::Display) {
        let problem = format!("{}, {place}: {what}", self.file);
        if !self.problems.contains(&problem) {
            self.problems.push(problem);
        }
    }

    /// A value that must be there.
    pub fn need<T>(&mut self, place: &str, key: &str, value: Option<T>) -> Option<T> {
        if value.is_none() {
            let what = if place == key { "it" } else { key };
            self.wrong(place, format!("{what} is missing"));
        }
        value
    }

    pub(super) fn at_least_one(&mut self, key: &str, value: i64) -> usize {
        if value < 1 {
            self.wrong(key, "it needs at least 1");
        }
        usize::try_from(value.max(1)).unwrap_or(usize::MAX)
    }

    pub(super) fn pair(
        &mut self,
        place: &str,
        key: &str,
        raw: Option<Vec<i32>>,
    ) -> Option<(i32, i32)> {
        let raw = self.need(place, key, raw)?;
        let [x, y] = raw[..] else {
            self.wrong(place, format!("{raw:?} is not a column and a row"));
            return None;
        };
        Some((x, y))
    }

    pub fn glyph(&mut self, place: &str, key: &str, raw: Option<String>) -> char {
        let Some(text) = self.need(place, key, raw) else {
            return ' ';
        };
        let Some(glyph) = only_letter(&text) else {
            self.wrong(place, format!("{text:?} is not one glyph"));
            return ' ';
        };
        self.in_font(place, glyph);
        glyph
    }

    pub(super) fn in_font(&mut self, place: &str, c: char) {
        if font::shape(c).is_none() {
            self.wrong(place, format!("the font has no {:?}", c.to_string()));
        }
    }

    pub(super) fn ink(&mut self, place: &str, key: &str, raw: Option<String>) -> Ink {
        let name = self.need(place, key, raw);
        name.map_or(Ink::BLACK, |name| self.colour(place, &name))
    }

    pub(super) fn inks(&mut self, key: &str, raw: Option<Vec<String>>) -> Option<Vec<Ink>> {
        let names = self.need(key, key, raw)?;
        Some(names.iter().map(|name| self.colour(key, name)).collect())
    }

    pub fn colour(&mut self, place: &str, name: &str) -> Ink {
        Ink::named(name).unwrap_or_else(|| {
            let what = format!("{name:?} is no colour; use one of {}", colours());
            self.wrong(place, what);
            Ink::BLACK
        })
    }

    /// The ink of a letter in `inks` or `grounds`.
    pub(super) fn letter(&mut self, place: &str, letter: char) -> Ink {
        Ink::letter(letter).unwrap_or_else(|| {
            let known = NAMES.map(|(name, letter)| format!("{letter} {name}"));
            let known = known.join(", ");
            let what = format!("\"{letter}\" is no colour letter; use one of {known}");
            self.wrong(place, what);
            Ink::BLACK
        })
    }
}

pub(super) fn colours() -> String {
    NAMES.map(|(name, _)| name).join(", ")
}

pub(super) fn only_letter(text: &str) -> Option<char> {
    let mut letters = letters(text);
    letters.next().filter(|_| letters.next().is_none())
}

#[cfg(test)]
mod tests {
    use crate::screen::tests::{
        ALTAR, BUG, COLOURS, PARTY, PLACE, ROOM, TOWER, parse, problem, problems, tower, with,
    };

    #[test]
    fn files_from_windows_read_the_same() {
        let windows = format!("\u{feff}{}", TOWER.replace('\n', "  \r\n"));
        let library = parse(&[("places/tower.toml", &windows)]).unwrap();
        assert_eq!(library.places["tower"], tower());
    }

    #[test]
    fn a_colour_must_be_in_the_palette() {
        assert_eq!(
            problem(PLACE, TOWER, "\"navy\"", "\"purple\""),
            format!("dungeon/places/x.toml, floor: \"purple\" is no colour; use one of {COLOURS}")
        );
        assert_eq!(
            problem("dungeon/foes/x.toml", BUG, "'rgP'", "'rqP'"),
            "dungeon/foes/x.toml, pose 1 row 2: \"q\" is no colour letter; use one of k black, \
             p pine, n navy, o olive, i ink, d dusk, a ash, t teal, m moss, s stone, c clay, \
             h khaki, u mauve, w wood, r wine, P pink, g gold, y cream, I indigo, b blue, \
             v violet, G green, e ice, W white"
        );
        assert_eq!(
            problem(PLACE, TOWER, "\"wood\", \"ash\"]", "\"wood\"]"),
            "dungeon/places/x.toml, wall: it needs three colours"
        );
        assert_eq!(
            problem(
                PLACE,
                TOWER,
                "[\"ink\", \"dusk\", \"moss\", \"olive\", \"ink\", \"dusk\"]",
                "[]"
            ),
            "dungeon/places/x.toml, trees: it needs at least one colour"
        );
    }

    #[test]
    fn a_glyph_must_be_in_the_font() {
        let missing = "the font has no \"漢\"";
        for (path, text, from, to, place) in [
            (PLACE, TOWER, "⧇", "漢", "things.c"),
            (PLACE, TOWER, "★", "漢", "sign"),
            (PLACE, TOWER, "{repo.name}", "漢 {repo.name}", "title"),
            ("dungeon/foes/x.toml", BUG, "◢◉◣", "◢漢◣", "pose 1 row 2"),
            ("dungeon/foes/x.toml", BUG, "Bug", "漢", "name"),
            ("dungeon/lists/x.toml", PARTY, "♡", "漢", "item text 3"),
            ("dungeon/lists/x.toml", PARTY, "►", "漢", "cursor"),
        ] {
            let expected = format!("{path}, {place}: {missing}");
            assert_eq!(problem(path, text, from, to), expected);
        }
        assert_eq!(
            problem(PLACE, TOWER, "⧇", "ab"),
            "dungeon/places/x.toml, things.c: \"ab\" is not one glyph"
        );
        // Each problem stays on its line, whatever it quotes.
        assert_eq!(
            problem(PLACE, TOWER, "{repo.name}", "a\\nb"),
            "dungeon/places/x.toml, title: the font has no \"\\n\""
        );
        // An emoji keyboard adds a sign that takes no cell.
        let emoji = with(BUG, "◢◉◣", "◢☠\u{fe0f}◣");
        parse(&[("dungeon/foes/x.toml", &emoji)]).unwrap();
    }

    #[test]
    fn what_toml_refuses_is_told_with_its_line() {
        assert_eq!(
            problem(PLACE, TOWER, "wood\", \"ash", "wood\" \"ash"),
            "dungeon/places/x.toml, line 5: missing comma between array elements, expected `,`"
        );
        // The file ends inside its map.
        let open = with(TOWER, "\"\"\"\n\n[things]", "\n[things]");
        let found = problems(PLACE, &open);
        let last = open.lines().count();
        assert!(found[0].starts_with(&format!("dungeon/places/x.toml, line {last}: ")));
    }

    #[test]
    fn what_has_the_wrong_type_is_told_in_our_words() {
        let room = "dungeon/rooms/x.toml";
        let list = "dungeon/lists/x.toml";
        let foe = "dungeon/foes/x.toml";
        let fight = "dungeon/fights/x.toml";
        let trees = "trees = [\"ink\", \"dusk\", \"moss\", \"olive\", \"ink\", \"dusk\"]";
        let chest = "c = { glyph = \"⧇\", ink = \"gold\" }";
        for (path, text, from, to, expected) in [
            (
                PLACE,
                TOWER,
                trees,
                "trees = \"ink\"",
                "line 7, trees: it is a list; write [\"ink\"]",
            ),
            (
                foe,
                BUG,
                "glyphs = [",
                "glyphs = \"\"\"\nx\n\"\"\"\ngrounds = [",
                "line 5, glyphs: it is a list; write [...]",
            ),
            (
                fight,
                ALTAR,
                "[[art]]\nat = [6, 5]",
                "[[art]]\nat = \"6, 5\"",
                "line 10, at: it is a list; write [\"6, 5\"]",
            ),
            (
                room,
                ROOM,
                "[[1, 7], [14, 7]]",
                "[1, 7]",
                "line 7, path: it is a list of points; write [[1, 7], [14, 7]]",
            ),
            // Each word stumbles on another rule of TOML.
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "navy",
                "line 6, floor: write a word in quotes, as \"navy\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "ink # dark",
                "line 6, floor: write a word in quotes, as \"ink\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "teal",
                "line 6, floor: write a word in quotes, as \"teal\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "“gold”",
                "line 6, floor: write a word in quotes, as \"gold\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "\"wood\", \"ash\"]",
                "wood, ash]",
                "line 5, wall: write a word in quotes, as \"wood\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "ink = \"gold\" }",
                "ink = gold }",
                "line 27, ink: write a word in quotes, as \"gold\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "sign = \"★\"",
                "sign = ★",
                "line 4, sign: write a word in quotes, as \"★\"; numbers, true and false go without",
            ),
            (
                PLACE,
                TOWER,
                "seed = 9075",
                "seed = 9075px",
                "line 8, seed: 9075px is neither a number nor in quotes",
            ),
            (
                PLACE,
                TOWER,
                "sign = \"★\"",
                "sign = 4",
                "line 4, sign: write it in quotes, as \"4\"",
            ),
            (
                PLACE,
                TOWER,
                "sign = \"★\"",
                "sign = [\"★\"]",
                "line 4, sign: it is one text; write it in quotes, without brackets",
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "",
                "line 6, floor: its value is missing",
            ),
            (
                PLACE,
                TOWER,
                "seed = 9075",
                "seed = \"9\"",
                "line 8, seed: \"9\" is no whole number; write it without quotes or decimals",
            ),
            (
                PLACE,
                TOWER,
                "seed = 9075",
                "seed = 99999999999999999999",
                "line 8, seed: 99999999999999999999 is too large a number",
            ),
            (
                room,
                ROOM,
                "[9, 6]",
                "[9.5, 6]",
                "line 8, chest: 9.5 is no whole number; write it without quotes or decimals",
            ),
            (
                room,
                ROOM,
                "[9, 6]",
                "[9, 6000000000]",
                "line 8, chest: 6000000000 is too large a number",
            ),
            (
                fight,
                ALTAR,
                "shine = true",
                "shine = \"yes\"",
                "line 18, shine: \"yes\" is neither true nor false; write one of them, without quotes",
            ),
            (
                PLACE,
                TOWER,
                chest,
                "c = \"⧇\"",
                "line 27, c: it needs a glyph and an ink, as in { glyph = \"⧇\", ink = \"gold\" }",
            ),
            (
                PLACE,
                TOWER,
                "sign = \"★\"",
                "sing = \"★\"",
                "line 4: sing means nothing here; use one of kind, title, count, sign, wall, floor, \
                 trees, seed, map, path, chest, things, art, text",
            ),
            (
                PLACE,
                TOWER,
                chest,
                "c = { glyph = \"⧇\", colour = \"gold\" }",
                "line 27: colour means nothing here; use one of glyph, ink, flicker",
            ),
            (
                list,
                PARTY,
                "[cursor]",
                "[[cursor]]",
                "line 20: write [cursor] with single brackets, there is only one",
            ),
            (
                list,
                PARTY,
                "of = \"agents\"",
                "of = \"agent\"",
                "of: \"agent\" is no list; a list is of \"agents\" or \"languages\"",
            ),
        ] {
            assert_eq!(problem(path, text, from, to), format!("{path}, {expected}"));
        }
        let table = "kind = \"place\"\nthings = 3";
        assert_eq!(
            problems(PLACE, table),
            [format!(
                "{PLACE}, line 2, things: it is a table; write [things] and its lines below"
            )]
        );
    }

    #[test]
    fn advice_on_brackets_and_quotes_is_true_of_every_key() {
        let room = "dungeon/rooms/x.toml";
        let fight = "dungeon/fights/x.toml";
        let thing = "c = { glyph = \"⧇\", ink = \"gold\" }";
        let word = |word: &str| {
            format!("write a word in quotes, as {word:?}; numbers, true and false go without")
        };
        let list = "lists take square brackets, as in [1, 7]";
        let shape = "it needs a glyph and an ink, as in { glyph = \"⧇\", ink = \"gold\" }";
        for (file, text, from, to, expected) in [
            (
                fight,
                ALTAR,
                "shine = true",
                "shine = yes",
                format!("line 18, shine: {}", word("yes")),
            ),
            (
                PLACE,
                TOWER,
                "9075",
                "nine",
                format!("line 8, seed: {}", word("nine")),
            ),
            (
                room,
                ROOM,
                "[[1, 7], [14, 7]]",
                "[(10, 1), [2, 3]]",
                format!("line 7, path: {list}"),
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "navy\"",
                format!("line 6, floor: {}", word("navy")),
            ),
            (
                PLACE,
                TOWER,
                "\"navy\"",
                "navy'",
                format!("line 6, floor: {}", word("navy")),
            ),
            (
                PLACE,
                TOWER,
                "\"{repo.name}\"",
                "{repo.name}",
                "line 2, title: write it in quotes, as \"{repo.name}\"".to_owned(),
            ),
            (
                fight,
                ALTAR,
                "\" {login} \"",
                "{login} # who",
                "line 17, say: write it in quotes, as \"{login}\"".to_owned(),
            ),
            (
                PLACE,
                TOWER,
                thing,
                "c = [\"⧇\", \"gold\"]",
                format!("line 27, c: {shape}"),
            ),
            (
                room,
                ROOM,
                "[9, 6]",
                "(8, 10)",
                format!("line 8, chest: {list}"),
            ),
        ] {
            assert_eq!(problem(file, text, from, to), format!("{file}, {expected}"));
        }
        // A slot that is in quotes is not blamed for what follows it.
        let found = problem(PLACE, TOWER, "\"{repo.name}\"", "\"a, {repo.name}\" x");
        assert!(!found.contains("write it in quotes"), "{found}");
    }

    #[test]
    fn a_hint_is_given_only_where_it_is_true() {
        let foe = "dungeon/foes/x.toml";
        // Art may look like a round bracket after `=`: toml's own words are the right ones.
        for (file, text, from, to) in [
            (foe, BUG, "glyphs = [", "glyphs = [\n  \"=(\\_/)=\","),
            (PLACE, TOWER, "map = \"\"\"", "map = \"\"\"\n=(o)= \\q"),
        ] {
            let found = problem(file, text, from, to);
            assert!(found.contains("escape"), "{found}");
        }
    }

    #[test]
    fn a_key_below_a_table_it_does_not_belong_to_is_told_to_move() {
        let above = "move it above the first table";
        let room = "dungeon/rooms/x.toml";
        let things = "\n[things]\nc = { glyph = \"⧇\", ink = \"gold\" }\n";
        let path = "path = [[1, 7], [14, 7]]\nchest = [9, 6]\n";
        let below = format!("{}{things}{path}", with(ROOM, path, ""));
        assert_eq!(
            problems(room, &below),
            ["chest", "path"].map(|key| format!("{room}, {key}: it is below [things]; {above}"))
        );
        let list = "dungeon/lists/x.toml";
        for (path, text, more, expected) in [
            (
                PLACE,
                TOWER,
                "floor = \"navy\"",
                "floor: it is below [things]",
            ),
            (list, PARTY, "every = 22", "every: it is below [cursor]"),
            (
                list,
                PARTY,
                "[[text]]\nper_page = 3",
                "per_page: it is below [[text]]",
            ),
            (
                list,
                PARTY,
                "[[item.art]]\nstep = [0, 4]",
                "step: it is below [[item.art]]",
            ),
            (
                "dungeon/foes/x.toml",
                BUG,
                "name = \"Bug\"",
                "name: it is below [[pose]]",
            ),
        ] {
            assert_eq!(
                problems(path, &format!("{text}\n{more}")),
                [format!("{path}, {expected}; {above}")]
            );
        }
        // The first item table takes what follows it too.
        let item = with(PARTY, "[item]\n", "[item]\nat = [1, 3]\n");
        assert_eq!(
            problems(list, &item),
            [format!("{list}, at: it is below [item]; {above}")]
        );
    }

    #[test]
    fn what_a_file_says_never_reaches_the_terminal_raw() {
        let escape = "\\u001b[31m";
        let list = "dungeon/lists/x.toml";
        for (path, text, from, to) in [
            (
                PLACE,
                TOWER,
                "[things]",
                format!("[things]\n\"{escape}\" = {{}}"),
            ),
            (
                PLACE,
                TOWER,
                "\"{repo.stars}\"",
                format!("\"{{{escape}}}\""),
            ),
            (PLACE, TOWER, "{repo.name}", format!("{{{escape}}}")),
            (list, PARTY, "\"khaki\"", format!("\"{{{escape}}}\"")),
            (
                "dungeon/foes/x.toml",
                BUG,
                "inks   = ['u u'",
                "inks   = [\"\\u001b u\"".to_owned(),
            ),
        ] {
            let found = parse(&[(path, &with(text, from, &to))]).unwrap_err();
            let told = found.to_string();
            assert!(told.contains("\\u{1b}"), "{told}");
            assert!(!told.contains('\u{1b}'), "{told:?}");
            assert_eq!(told.lines().count(), found.0.len(), "{told}");
        }
    }

    #[test]
    fn single_brackets_are_told_apart_from_double_ones() {
        let fight = "dungeon/fights/x.toml";
        let foe = "dungeon/foes/x.toml";
        let list = "dungeon/lists/x.toml";
        for (path, text, name, one) in [
            // toml would stop at the block after it, which is as it should be.
            (
                fight,
                "kind = \"fight\"\n[text]\nat = [2, 1]\n\n[[text]]\n",
                "text",
                "a text",
            ),
            (
                fight,
                "kind = \"fight\"\n[text]\nat = [2, 1]",
                "text",
                "a text",
            ),
            (fight, "kind = \"fight\"\n[art] # sky\n", "art", "an art"),
            (fight, "[[text]]\n[text]\n", "text", "a text"),
            (foe, "name = \"Bug\"\n[pose]\n", "pose", "a pose"),
            (list, "[item]\n[item.art]\n", "item.art", "an art"),
            (list, "[item]\n[item.text]\n", "item.text", "a text"),
        ] {
            assert_eq!(
                problems(path, text),
                [format!(
                    "{path}, line 2: write [[{name}]] with double brackets, one block {one}"
                )]
            );
        }
    }
}
