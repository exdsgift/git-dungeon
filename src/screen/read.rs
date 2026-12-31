//! Reading a screen file: what the TOML says becomes plain data, or a list of what to fix.

use super::check::{Check, colours, only_letter, parse};
use super::raw::{RawArt, RawCommon, RawFoe, RawItem, RawList, RawPlace, RawText, RawThing, keys};
use super::{
    Art, Common, Cursor, Fight, Foe, Item, Kind, Letter, List, MAP, Map, Mark, Of, Place, Room,
    Text, Thing, Tint, Title,
};
use crate::grid::{SIDE, columns, letters, start};
use crate::palette::Ink;
use crate::slots;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

/// The trees of a room that does not name its own.
const TREES: [&str; 6] = ["ink", "dusk", "moss", "olive", "ink", "dusk"];

/// How long an item, a pose or a beat lasts when its file does not say, and at most.
const MOMENTS: i64 = 12;
const MOST_MOMENTS: i64 = 600;

/// Where a foe is fought when its file does not say.
const ARENA: &str = "altar";

/// How far the party walks through a room at most.
const MOST_STEPS: i32 = 120;

/// Puts what `build` makes of a file into `screens`, or adds to `found` what is wrong with it.
pub fn read<Raw: DeserializeOwned, T>(
    (path, text): &(String, String),
    kind: Kind,
    screens: &mut BTreeMap<String, T>,
    found: &mut Vec<String>,
    build: fn(&mut Check, Raw) -> T,
) {
    let file = path.rsplit('/').next();
    let Some(name) = file.and_then(|file| file.strip_suffix(".toml")) else {
        return;
    };
    let raw = match parse(path, text, keys(kind)) {
        Ok(raw) => raw,
        Err(mut problems) => return found.append(&mut problems),
    };
    let mut check = Check {
        file: path.clone(),
        kind,
        slots: slots::allowed(kind).to_vec(),
        problems: Vec::new(),
    };
    let built = build(&mut check, raw);
    if check.problems.is_empty() {
        screens.insert(name.to_owned(), built);
    }
    found.append(&mut check.problems);
}

impl Check {
    pub fn title(&mut self, raw: RawPlace) -> Title {
        let place = self.place(raw);
        self.refuse(&place.map, '!', "a title has no issues to show");
        Title { place }
    }

    pub fn room(&mut self, mut raw: RawPlace) -> Room {
        let (path, chest) = (raw.path.take(), raw.chest.take());
        raw.trees
            .get_or_insert_with(|| TREES.map(str::to_owned).to_vec());
        let place = self.place(raw);
        for y in 1..=3 {
            if (1..=4).any(|x| place.map.at(x, y) != Letter::Rock) {
                self.wrong(
                    &format!("map row {y}"),
                    "the four by three corner at the top left holds the minimap and must be \">\"",
                );
            }
        }
        for letter in ['&', '@'] {
            self.refuse(&place.map, letter, "the party walks along path by itself");
        }
        let path = self.need("path", "path", path).map(|points| {
            if points.len() < 2 {
                self.wrong("path", "it needs at least two points");
            }
            let spot = |point| self.spot("path", "path", Some(point), ON_MAP);
            let points: Vec<_> = points.into_iter().filter_map(spot).collect();
            let far =
                |ends: &[(i32, i32)]| (ends[0].0 - ends[1].0).abs() + (ends[0].1 - ends[1].1).abs();
            let steps: i32 = points.windows(2).map(far).sum();
            if steps > MOST_STEPS {
                let what = format!("{steps} steps, it takes at most {MOST_STEPS}");
                self.wrong("path", what);
            }
            points
        });
        Room {
            place,
            path: path.unwrap_or_default(),
            chest: self
                .spot("chest", "chest", chest, ON_MAP)
                .unwrap_or_default(),
            meeting: None,
        }
    }

    /// Notes each row of a map with a letter that this kind of screen never draws.
    fn refuse(&mut self, map: &Map, letter: char, why: &str) {
        for (_, y) in map.spots(Letter::of(letter)) {
            let what = format!("{why}, leave \"{letter}\" out");
            self.wrong(&format!("map row {y}"), what);
        }
    }

    pub fn place(&mut self, raw: RawPlace) -> Place {
        let common = self.common(RawCommon {
            kind: raw.kind,
            title: raw.title,
            count: raw.count,
            sign: raw.sign,
            art: raw.art,
            text: raw.text,
        });
        let has_walls = raw.map.as_ref().is_none_or(|map| map.contains('#'));
        let wall = if self.kind == Kind::Room {
            if raw.wall.is_some() {
                self.wrong("wall", "a room draws its walls by itself, leave it out");
            }
            None
        } else if raw.wall.is_some() || has_walls {
            self.inks("wall", raw.wall).map(<[Ink; 3]>::try_from)
        } else {
            None
        };
        if let Some(Err(_)) = wall {
            self.wrong("wall", "it needs three colours");
        }
        let floor = self.ink("floor", "floor", raw.floor);
        let trees = self.inks("trees", raw.trees);
        if trees.as_ref().is_some_and(Vec::is_empty) {
            self.wrong("trees", "it needs at least one colour");
        }
        // A room has taken its own away.
        for (key, given) in [("path", raw.path.is_some()), ("chest", raw.chest.is_some())] {
            if given {
                self.wrong(key, "only a room has one");
            }
        }
        let seed = self.need("seed", "seed", raw.seed).unwrap_or_default();
        let things = self.things(raw.things);
        Place {
            common,
            map: self.map(raw.map, &things),
            wall: wall.and_then(Result::ok).unwrap_or([Ink::BLACK; 3]),
            floor,
            trees: trees.unwrap_or_default(),
            seed,
            things,
        }
    }

    fn things(&mut self, raw: BTreeMap<String, RawThing>) -> BTreeMap<char, Thing> {
        let mut things = BTreeMap::new();
        for (key, raw) in raw {
            let place = format!("things.{key}");
            let thing = Thing {
                glyph: self.glyph(&place, "glyph", raw.glyph),
                ink: self.ink(&place, "ink", raw.ink),
                flicker: raw
                    .flicker
                    .iter()
                    .map(|name| self.colour(&place, name))
                    .collect(),
            };
            let Some(letter) = only_letter(&key) else {
                self.wrong(&place, "a thing is named by one letter");
                continue;
            };
            if Letter::of(letter) != Letter::Thing(letter) {
                let what = format!("\"{letter}\" is a letter of every map; choose another");
                self.wrong(&place, what);
            }
            things.insert(letter, thing);
        }
        things
    }

    fn map(&mut self, raw: Option<String>, things: &BTreeMap<char, Thing>) -> Map {
        let Some(text) = self.need("map", "map", raw) else {
            return Map::new(&[]);
        };
        // Spaces after the opening quotes make a first row of nothing.
        let rows = text.trim_end().lines().map(str::trim_end);
        let mut rows: Vec<Vec<char>> = rows
            .skip_while(|row| row.is_empty())
            .map(|row| letters(row).collect())
            .collect();
        // Indented rows would be wrong in every way at once, so only the cause is told.
        let indented = |row: &Vec<char>| row.len() > MAP as usize && row[0].is_whitespace();
        if !rows.is_empty() && rows.iter().all(indented) {
            let what = "its rows begin with spaces; start each one at the left margin";
            self.wrong("map", what);
            return Map::new(&[]);
        }
        for (row, y) in rows.iter_mut().zip(1..) {
            if indented(row) {
                let what = "it begins with spaces; start it at the left margin";
                self.wrong(&format!("map row {y}"), what);
                // What else is wrong with it shows without them.
                row.drain(..row.iter().take_while(|c| c.is_whitespace()).count());
            }
        }
        if rows.len() != MAP as usize {
            self.wrong("map", format!("{} rows, it needs {MAP}", rows.len()));
        }
        for (row, y) in rows.iter().zip(1..) {
            let place = format!("map row {y}");
            if row.len() != MAP as usize {
                self.wrong(&place, format!("{} letters, it needs {MAP}", row.len()));
            }
            for c in row {
                if matches!(Letter::of(*c), Letter::Thing(_)) && !things.contains_key(c) {
                    let what = "is no map letter and [things] does not define it";
                    self.wrong(&place, format!("{:?} {what}", c.to_string()));
                }
            }
        }
        Map::new(&rows)
    }

    pub fn list(&mut self, raw: RawList) -> List {
        let of = match raw.of.as_deref() {
            Some("agents") => Some(Of::Agents),
            Some("languages") => Some(Of::Languages),
            other => {
                let what = other.map_or("it is missing".to_owned(), |of| {
                    format!("{of:?} is no list")
                });
                let what = format!("{what}; a list is of \"agents\" or \"languages\"");
                self.wrong("of", what);
                None
            }
        };
        // Until the file says which, the slots of both are fine.
        let kinds = match of {
            Some(of) => vec![of],
            None => vec![Of::Agents, Of::Languages],
        };
        let slots = kinds.into_iter().map(|of| slots::allowed(Kind::List(of)));
        self.slots = slots.collect::<Vec<_>>().concat();

        let common = self.common(RawCommon {
            kind: raw.kind,
            title: raw.title,
            count: raw.count,
            sign: raw.sign,
            art: raw.art,
            text: raw.text,
        });
        let per_page = self.need("per_page", "per_page", raw.per_page);
        let per_page = self.at_least_one("per_page", per_page.unwrap_or(1));
        let at = self.spot("at", "at", raw.at, ON_SCREEN);
        let step = self.pair("step", "step", raw.step).unwrap_or_default();
        let every = self.moments("every", raw.every);
        let item = self.item(raw.item);
        let cursor = Cursor {
            at: self.pair("cursor", "at", raw.cursor.at).unwrap_or_default(),
            glyph: self.glyph("cursor", "glyph", raw.cursor.glyph),
            ink: self.tint("cursor", "ink", raw.cursor.ink),
        };

        if let Some(at) = at {
            // Items go in a straight line: when the first and the last fit, so do the others.
            let steps = i32::try_from(per_page - 1).unwrap_or(i32::MAX);
            let last = add(
                at,
                (step.0.saturating_mul(steps), step.1.saturating_mul(steps)),
            );
            let corners = [(1, at), (per_page, last)];
            let (columns, rows) = item.box_size;
            // What follows would only say again that the items are out of place.
            if self.fits("step", corners, (0, 0))
                && self.fits("item", corners, (columns - 1, rows - 1))
            {
                for (art, n) in item.art.iter().zip(1..) {
                    let place = format!("item art {n}");
                    let columns = art.rows.iter().map(Vec::len).max().unwrap_or(0);
                    let last = |count: usize| count.max(1) as i32 - 1;
                    let end = add(art.at, (last(columns), last(art.rows.len())));
                    let _ = self.fits(&place, corners, art.at) && self.fits(&place, corners, end);
                }
                for (text, n) in item.text.iter().zip(1..) {
                    let place = format!("item text {n}");
                    if !self.fits(&place, corners, text.at) {
                        continue;
                    }
                    // One item may be on the frame and the next inside it, so each has its turn. If
                    // there are more than the screen has rows, they are all in the same place.
                    for nth in 0..per_page.min(SIDE as usize) as i32 {
                        let corner = (at.0 + step.0 * nth, at.1 + step.1 * nth);
                        if let Some(what) = spill(text, add(corner, text.at)) {
                            self.wrong(&place, format!("item {} {what}", nth + 1));
                            break;
                        }
                    }
                }
                self.fits("cursor", corners, cursor.at);
            }
        }
        List {
            common,
            of: of.unwrap_or(Of::Agents),
            per_page,
            at: at.unwrap_or_default(),
            step,
            every,
            item,
            cursor,
        }
    }

    fn item(&mut self, raw: RawItem) -> Item {
        let size = self.pair("item", "box", raw.size);
        let box_size = size.unwrap_or((2, 2));
        if box_size.0 < 2 || box_size.1 < 2 {
            self.wrong("item", "a box needs at least two columns and two rows");
        }
        let mut art = Vec::new();
        for (mut raw, n) in raw.art.into_iter().zip(1..) {
            let place = format!("item art {n}");
            let at = self.pair(&place, "at", raw.at.take()).unwrap_or_default();
            art.push(self.picture(&place, at, raw));
        }
        let mut text = Vec::new();
        for (mut raw, n) in raw.text.into_iter().zip(1..) {
            let place = format!("item text {n}");
            let at = self.pair(&place, "at", raw.at.take()).unwrap_or_default();
            text.push(self.text(&place, at, raw));
        }
        Item {
            box_size: (box_size.0.max(2), box_size.1.max(2)),
            box_ink: self.tint("item", "box_ink", raw.box_ink),
            box_active: self.tint("item", "box_active", raw.box_active),
            art,
            text,
        }
    }

    /// Whether a cell counted from the corner of an item is on the screen for all of them.
    fn fits(&mut self, place: &str, corners: [(usize, (i32, i32)); 2], cell: (i32, i32)) -> bool {
        for (item, corner) in corners {
            let (x, y) = add(corner, cell);
            if !within((x, y), ON_SCREEN) {
                let what = format!("item {item} reaches [{x}, {y}], outside the screen");
                self.wrong(place, what);
                return false;
            }
        }
        true
    }

    pub fn fight(&mut self, raw: RawCommon) -> Fight {
        Fight {
            common: self.common(raw),
        }
    }

    pub fn foe(&mut self, raw: RawFoe) -> Foe {
        let name = self.need("name", "name", raw.name).unwrap_or_default();
        let long = letters(&name).count();
        if long > 7 {
            self.wrong("name", format!("{long} letters, 7 fit"));
        }
        letters(&name).for_each(|c| self.in_font("name", c));
        let ink = self.ink("ink", "ink", raw.ink);
        let every = self.moments("every", raw.every);
        if raw.pose.is_empty() {
            self.wrong("pose", "it is missing");
        }
        let mut poses = Vec::new();
        for (mut raw, n) in raw.pose.into_iter().zip(1..) {
            let place = format!("pose {n}");
            for (key, given) in [
                ("at", raw.at.take().is_some()),
                ("every", raw.every.take().is_some()),
                ("beat", raw.beat.take().is_some()),
            ] {
                if given {
                    self.wrong(&place, format!("a pose takes no {key}"));
                }
            }
            let pose = self.picture(&place, (0, 0), raw);
            let (columns, rows) = pose.size();
            if columns > 5 || rows > 4 {
                self.wrong(&place, format!("{columns} by {rows} cells, 5 by 4 fit"));
            }
            poses.push(pose);
        }
        Foe {
            name,
            ink,
            every,
            arena: raw.arena.unwrap_or_else(|| ARENA.to_owned()),
            poses,
            art: self.art(raw.art),
        }
    }

    fn common(&mut self, raw: RawCommon) -> Common {
        let kind = self.kind.name();
        if raw.kind.as_deref() != Some(kind) {
            self.wrong("kind", format!("this folder needs \"{kind}\""));
        }
        // The other screens say nothing of a project, and may go without.
        if matches!(self.kind, Kind::Place | Kind::Room) {
            self.need("title", "title", raw.title.as_ref());
        }
        let title = raw.title.unwrap_or_default();
        self.words("title", &title, |slot| {
            !slot.ends_with(".ink") && !slot.ends_with(".glyph")
        });
        if let Some(count) = &raw.count {
            self.count(count);
        }
        let sign = raw.sign.map(|sign| self.glyph("sign", "sign", Some(sign)));
        let art = self.art(raw.art);
        let mut text = Vec::new();
        for (mut raw, n) in raw.text.into_iter().zip(1..) {
            let place = format!("text {n}");
            let at = self.spot(&place, "at", raw.at.take(), ON_SCREEN);
            let at = at.unwrap_or_default();
            let read = self.text(&place, at, raw);
            if let Some(what) = spill(&read, at) {
                self.wrong(&place, format!("it {what}"));
            }
            text.push(read);
        }
        Common {
            title,
            count: raw.count,
            sign: sign.unwrap_or('★'),
            art,
            text,
        }
    }

    fn count(&mut self, text: &str) {
        let slot = slot_of(text);
        let known = |slot: &str| self.slots.contains(&slot) && slots::is_number(slot);
        if slot.is_some_and(known) || text.parse::<u32>().is_ok() {
            return;
        }
        let what = match slot {
            Some(_) => format!("{text} means nothing here"),
            None => format!("{text:?} is no number"),
        };
        let known = self.listed(slots::is_number);
        self.wrong("count", format!("{what}; use one of {known}"));
    }

    fn text(&mut self, place: &str, at: (i32, i32), raw: RawText) -> Text {
        let ink = self.tint(place, "ink", raw.ink);
        let say = self.need(place, "say", raw.say).unwrap_or_default();
        self.words(place, &say, |slot| !slot.ends_with(".ink"));
        Text {
            at,
            ink,
            say,
            center: raw.center,
            blink: raw
                .blink
                .map(|blink| self.tint(place, "blink", Some(blink))),
            shine: raw.shine,
            zero: raw.zero.map(|zero| self.tint(place, "zero", Some(zero))),
        }
    }

    fn art(&mut self, raw: Vec<RawArt>) -> Vec<Art> {
        let mut all = Vec::new();
        for (mut raw, n) in raw.into_iter().zip(1..) {
            let place = format!("art {n}");
            let at = self.spot(&place, "at", raw.at.take(), ON_SCREEN);
            let at = at.unwrap_or_default();
            let read = self.picture(&place, at, raw);
            for (row, y) in read.rows.iter().zip(0..) {
                let place = format!("{place} row {}", y + 1);
                if at.0 + row.len() as i32 > SIDE {
                    self.wrong(&place, "it runs past column 15");
                }
                if at.1 + y >= SIDE {
                    self.wrong(&place, "it runs past row 15");
                }
            }
            all.push(read);
        }
        all
    }

    /// A picture that goes to `at`.
    fn picture(&mut self, place: &str, at: (i32, i32), mut raw: RawArt) -> Art {
        let every = raw.every.take();
        let beat = raw.beat.take();
        if every.is_some() && beat.is_none() {
            let what = "every says how long a beat lasts, and beat is missing";
            self.wrong(place, what);
        }
        let beat = beat.and_then(|beat| {
            let known = nth_of(&beat);
            if known.is_none() {
                let what = format!("{beat} is no beat; the first of two is [1, 2]");
                self.wrong(place, what);
            }
            known
        });
        let flicker = raw.flicker.iter().map(|name| self.colour(place, name));
        let flicker = flicker.collect();
        if let Some(first) = raw.flicker.first() {
            let inks = raw.inks.take().is_some();
            let ink = raw.ink.replace(first.clone()).is_some();
            for (key, given) in [("ink", ink), ("inks", inks)] {
                if given {
                    self.wrong(place, format!("flicker and {key} together, keep one"));
                }
            }
        }
        Art {
            at,
            rows: self.rows(place, raw),
            flicker,
            every: self.moments(&format!("{place} every"), every),
            beat: beat.unwrap_or((1, 1)),
        }
    }

    /// The rows of a picture or a pose.
    fn rows(&mut self, place: &str, raw: RawArt) -> Vec<Vec<Mark>> {
        let split = |rows: Vec<String>| -> Vec<Vec<char>> {
            rows.iter().map(|row| letters(row).collect()).collect()
        };
        let glyphs = raw.glyphs.filter(|rows| !rows.is_empty());
        let glyphs = split(self.need(place, "glyphs", glyphs).unwrap_or_default());
        let single = raw.ink.map(|ink| self.tint(place, "ink", Some(ink)));
        let inks = match (&single, raw.inks) {
            (Some(_), None) => None,
            (Some(_), Some(_)) => {
                self.wrong(place, "ink and inks together, keep one");
                None
            }
            (None, inks) => self.need(place, "inks", inks),
        };
        let inks = self.beside(place, "inks", inks.map(split), &glyphs);
        let grounds = self.beside(place, "grounds", raw.grounds.map(split), &glyphs);

        let mut rows = Vec::new();
        for (y, glyphs) in glyphs.iter().enumerate() {
            let place = format!("{place} row {}", y + 1);
            let mut row = Vec::new();
            for (x, &glyph) in glyphs.iter().enumerate() {
                self.in_font(&place, glyph);
                // Nothing is drawn for a space, whatever `inks` says there.
                let ink = if glyph == ' ' { 'k' } else { inks[y][x] };
                let ground = Some(grounds[y][x]).filter(|&ground| ground != ' ');
                row.push(Mark {
                    glyph,
                    ink: single
                        .clone()
                        .unwrap_or_else(|| Tint::Ink(self.letter(&place, ink))),
                    ground: self.letter(&place, ground.unwrap_or('k')),
                    is_steady: false,
                });
            }
            rows.push(row);
        }
        rows
    }

    /// The letters that go with `glyphs`, one for each; black where they are missing.
    fn beside(
        &mut self,
        place: &str,
        key: &str,
        rows: Option<Vec<Vec<char>>>,
        glyphs: &[Vec<char>],
    ) -> Vec<Vec<char>> {
        // With no glyphs at all, that they are missing has been said.
        if let Some(rows) = &rows
            && !glyphs.is_empty()
            && rows.len() != glyphs.len()
        {
            let count = format!("{} rows of glyphs but {}", glyphs.len(), rows.len());
            self.wrong(place, format!("{count} of {key}"));
        }
        let mut rows = rows.unwrap_or_default().into_iter();
        let mut all = Vec::new();
        for (glyphs, y) in glyphs.iter().zip(1..) {
            let mut row = rows.next().unwrap_or_else(|| vec!['k'; glyphs.len()]);
            if row.len() != glyphs.len() {
                let count = format!("{} glyphs but {}", glyphs.len(), row.len());
                self.wrong(&format!("{place} row {y}"), format!("{count} {key}"));
                row.resize(glyphs.len(), 'k');
            }
            all.push(row);
        }
        all
    }

    /// How many moments something lasts. With more of them a picture would be too heavy.
    fn moments(&mut self, key: &str, value: Option<i64>) -> usize {
        let value = value.unwrap_or(MOMENTS);
        if value > MOST_MOMENTS {
            let what = format!("{value} moments, it takes at most {MOST_MOMENTS}");
            self.wrong(key, what);
        }
        self.at_least_one(key, value)
    }

    /// A pair that is a cell of the map or of the screen.
    fn spot(
        &mut self,
        place: &str,
        key: &str,
        raw: Option<Vec<i32>>,
        area: Area,
    ) -> Option<(i32, i32)> {
        let (x, y) = self.pair(place, key, raw)?;
        if !within((x, y), area) {
            self.wrong(place, format!("[{x}, {y}] is outside the {}", area.2));
            return None;
        }
        Some((x, y))
    }

    /// Checks a text: its slots, which must also `fit` where it is, and its letters.
    fn words(&mut self, place: &str, text: &str, fit: fn(&str) -> bool) {
        let fixed = slots::swap(text, |slot| {
            if !(self.slots.contains(&slot) && fit(slot)) {
                let known = self.listed(fit);
                let what = format!("{{{slot}}} means nothing here; use one of {known}");
                self.wrong(place, what);
            }
            String::new()
        });
        for c in letters(&fixed) {
            if matches!(c, '{' | '}') {
                self.wrong(place, "a slot opens with \"{\" and closes with \"}\"");
            } else {
                self.in_font(place, c);
            }
        }
    }

    /// The slots of this file that `fit`, for a message.
    fn listed(&self, fit: fn(&str) -> bool) -> String {
        let fitting = self.slots.iter().filter(|slot| fit(slot));
        let names: Vec<_> = fitting.map(|slot| format!("{{{slot}}}")).collect();
        names.join(", ")
    }

    /// An ink that the data may give.
    fn tint(&mut self, place: &str, key: &str, raw: Option<String>) -> Tint {
        let Some(text) = self.need(place, key, raw) else {
            return Tint::Ink(Ink::BLACK);
        };
        let Some(slot) = slot_of(&text) else {
            return Tint::Ink(self.colour(place, &text));
        };
        let fit = |slot: &str| slot.ends_with(".ink");
        if !(self.slots.contains(&slot) && fit(slot)) {
            let mut known = colours();
            for slot in self.slots.iter().filter(|slot| fit(slot)) {
                known += &format!(", {{{slot}}}");
            }
            let what = format!("{text} means nothing here; use one of {known}");
            self.wrong(place, what);
        }
        Tint::Slot(slot.to_owned())
    }
}

/// The first and the last cell each way, and what the area is called.
type Area = (i32, i32, &'static str);
const ON_MAP: Area = (1, MAP, "map");
const ON_SCREEN: Area = (0, SIDE - 1, "screen");

fn within((x, y): (i32, i32), (first, last, _): Area) -> bool {
    (first..=last).contains(&x) && (first..=last).contains(&y)
}

/// Files may hold any number, so this must not overflow.
fn add(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0.saturating_add(b.0), a.1.saturating_add(b.1))
}

/// The beat that `[1, 2]` stands for, the first of two.
fn nth_of(beat: &toml::Value) -> Option<(usize, usize)> {
    let [nth, of] = beat.as_array()?.as_slice() else {
        return None;
    };
    let count = |value: &toml::Value| usize::try_from(value.as_integer()?).ok();
    let (nth, of) = (count(nth)?, count(of)?);
    (1..=of).contains(&nth).then_some((nth, of))
}

/// The name of the slot, when a text is one slot and nothing else.
fn slot_of(text: &str) -> Option<&str> {
    text.strip_prefix('{')?.strip_suffix('}')
}

/// How a text with its place in this cell leaves the columns it may take, if it does. It would be
/// cut when it is drawn.
fn spill(text: &Text, (x, y): (i32, i32)) -> Option<String> {
    let (first, last) = columns(x, y).into_inner();
    let width = width(&text.say);
    let start = start(x, width, text.center);
    let how = if start < first {
        format!("starts before column {first}")
    } else if start + width - 1 > last {
        format!("runs past column {last}")
    } else {
        return None;
    };
    let frame = if first > 0 {
        ", where the frame is"
    } else {
        ""
    };
    Some(how + frame)
}

/// The cells a text is sure to take: its letters outside the slots, and one at least.
fn width(text: &str) -> i32 {
    let fixed = slots::swap(text, |_| String::new());
    // With a slot left open there is no telling, and that has been said.
    if fixed.contains(['{', '}']) {
        return 1;
    }
    letters(&fixed).count().max(1) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::tests::{
        ALTAR, BUG, COLOURS, PARTY, PLACE, ROOM, TOWER, parse, problem, problems, with,
    };

    const FIRE: &str = include_str!("../../assets/titles/fire.toml");
    const REPO_SLOTS: &str = "{login}, {level}, {streak}, {floor}, {stars}, {year}, {repo.name}, \
        {repo.stars}, {repo.issues}, {repo.language}";

    #[test]
    fn a_map_must_be_fourteen_by_fourteen() {
        assert_eq!(
            problem(PLACE, TOWER, "~t..#,,,#..t~~", "~t..#,,,#..t~"),
            "dungeon/places/x.toml, map row 7: 13 letters, it needs 14"
        );
        assert_eq!(
            problem(PLACE, TOWER, "~~~~tttt~~~~~~\n", ""),
            "dungeon/places/x.toml, map: 13 rows, it needs 14"
        );
    }

    #[test]
    fn a_letter_must_mean_something() {
        assert_eq!(
            problem(PLACE, TOWER, "~~tt....tt~~~~", "~~tt.qq.tt~~~~"),
            "dungeon/places/x.toml, map row 3: \"q\" is no map letter and [things] does not \
             define it"
        );
        assert_eq!(
            problem(
                PLACE,
                TOWER,
                "[things]",
                "[things]\nt = { glyph = \"♣\", ink = \"moss\" }"
            ),
            "dungeon/places/x.toml, things.t: \"t\" is a letter of every map; choose another"
        );
        assert_eq!(
            problem(
                PLACE,
                TOWER,
                "[things]",
                "[things]\nlamp = { glyph = \"♣\", ink = \"moss\" }"
            ),
            "dungeon/places/x.toml, things.lamp: a thing is named by one letter"
        );
    }

    #[test]
    fn a_slot_must_mean_something_where_it_is() {
        assert_eq!(
            problem(PLACE, TOWER, "{repo.name}", "{agent.name}"),
            format!(
                "dungeon/places/x.toml, title: {{agent.name}} means nothing here; use one of \
                 {REPO_SLOTS}"
            )
        );
        let list = "dungeon/lists/x.toml";
        let in_say = "{login}, {level}, {streak}, {floor}, {stars}, {year}, {agent.name}, \
            {agent.glyph}, {agent.level}, {agent.rank.glyph}, {agent.hearts}, {agent.merged}, {page}, {pages}";
        let in_title = in_say.replace("{agent.glyph}, ", "");
        let in_title = in_title.replace("{agent.rank.glyph}, ", "");
        assert_eq!(
            problem(list, PARTY, "♡{agent.hearts}", "{agent.ink}"),
            format!("{list}, item text 3: {{agent.ink}} means nothing here; use one of {in_say}")
        );
        assert_eq!(
            problem(list, PARTY, "Ŀ{level}", "{agent.glyph}"),
            format!("{list}, title: {{agent.glyph}} means nothing here; use one of {in_title}")
        );
        assert_eq!(
            problem(
                list,
                PARTY,
                "ink = \"{agent.ink}\"",
                "ink = \"{agent.name}\""
            ),
            format!(
                "{list}, item text 1: {{agent.name}} means nothing here; use one of {COLOURS}, \
                 {{agent.ink}}, {{agent.rank.ink}}"
            )
        );
        let languages = PARTY.replace("agent", "language");
        let found = problems(list, &languages);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("item text 3: {language.hearts} means nothing here"));
        assert!(found[1].contains("item text 4: {language.merged} means nothing here"));
    }

    #[test]
    fn a_count_must_be_a_number() {
        let numbers = "{level}, {streak}, {floor}, {stars}, {repo.stars}, {repo.issues}";
        assert_eq!(
            problem(PLACE, TOWER, "{repo.stars}", "{repo.name}"),
            format!("{PLACE}, count: {{repo.name}} means nothing here; use one of {numbers}")
        );
        assert_eq!(
            problem(PLACE, TOWER, "{repo.stars}", "many"),
            format!("{PLACE}, count: \"many\" is no number; use one of {numbers}")
        );
        assert_eq!(
            problem(PLACE, TOWER, "{repo.stars}", "{year}"),
            format!("{PLACE}, count: {{year}} means nothing here; use one of {numbers}")
        );
        let fixed = with(TOWER, "{repo.stars}", "21");
        parse(&[(PLACE, &fixed)]).unwrap();
    }

    #[test]
    fn a_room_keeps_a_corner_for_the_minimap() {
        let room = parse(&[("dungeon/rooms/x.toml", ROOM)]).unwrap().rooms["x"].clone();
        assert_eq!((room.path, room.chest), (vec![(1, 7), (14, 7)], (9, 6)));
        assert_eq!(room.place.common.sign, '★');
        let text = with(ROOM, ">>>>>>>>>>>>>>\n>>>>", ">>>>>>>>>>>>>>\n>>>.");
        assert_eq!(
            problems("dungeon/rooms/x.toml", &text),
            [
                "dungeon/rooms/x.toml, map row 2: the four by three corner at the top left holds \
                 the minimap and must be \">\""
            ]
        );
    }

    #[test]
    fn a_room_draws_its_walls_by_itself() {
        let path = "dungeon/rooms/x.toml";
        let floor = "floor = \"navy\"";
        assert_eq!(
            problem(
                path,
                ROOM,
                floor,
                &format!("{floor}\nwall = [\"clay\", \"wood\", \"ash\"]")
            ),
            format!("{path}, wall: a room draws its walls by itself, leave it out")
        );
        // It may choose its trees, and has some if it does not.
        let trees = |text: &str| {
            let library = parse(&[(path, text)]).unwrap();
            library.rooms["x"].place.trees.clone()
        };
        let (ink, dusk) = (Ink::INK, Ink::DUSK);
        assert_eq!(trees(ROOM), [ink, dusk, Ink::MOSS, Ink::OLIVE, ink, dusk]);
        let own = with(ROOM, floor, &format!("{floor}\ntrees = [\"wine\"]"));
        assert_eq!(trees(&own), [Ink::WINE]);
        let none = format!("{floor}\ntrees = []");
        assert_eq!(
            problem(path, ROOM, floor, &none),
            format!("{path}, trees: it needs at least one colour")
        );
    }

    #[test]
    fn the_party_and_the_chest_stay_on_the_map() {
        let path = "dungeon/rooms/x.toml";
        for (from, to, expected) in [
            ("[9, 6]", "[15, 3]", "chest: [15, 3] is outside the map"),
            ("[14, 7]", "[14, 0]", "path: [14, 0] is outside the map"),
            ("[9, 6]", "[9]", "chest: [9] is not a column and a row"),
            (
                "[9, 6]",
                "[9, 6, 1]",
                "chest: [9, 6, 1] is not a column and a row",
            ),
            (", [14, 7]]", "]", "path: it needs at least two points"),
        ] {
            assert_eq!(problem(path, ROOM, from, to), format!("{path}, {expected}"));
        }
        for letter in ['&', '@'] {
            assert_eq!(
                problem(
                    path,
                    ROOM,
                    "\n......,,,.....",
                    &format!("\n..{letter}...,,,.....")
                ),
                format!(
                    "{path}, map row 6: the party walks along path by itself, leave \"{letter}\" out"
                )
            );
        }
        assert_eq!(
            problem(PLACE, TOWER, "seed = 9075", "seed = 9075\nchest = [2, 2]"),
            "dungeon/places/x.toml, chest: only a room has one"
        );
    }

    #[test]
    fn a_foe_is_read_as_the_design_writes_it() {
        let own = "\nevery = 6\n\n[[art]]\nat = [4, 5]\nglyphs = [\"∘\"]\ninks = [\"n\"]\n";
        let text = with(BUG, "ink = \"wine\"\n", &format!("ink = \"wine\"{own}"));
        let foe = parse(&[("foes/bug.toml", &text)]).unwrap().foes["bug"].clone();
        assert_eq!(
            (foe.name.as_str(), foe.ink, foe.every),
            ("Bug", Ink::WINE, 6)
        );
        let eye = Mark {
            glyph: '◉',
            ink: Tint::Ink(Ink::GOLD),
            ground: Ink::BLACK,
            is_steady: false,
        };
        assert_eq!(foe.poses.len(), 1);
        assert_eq!(foe.poses[0].rows[1][1], eye);
        assert_eq!((foe.art[0].at, foe.art[0].rows[0][0].glyph), ((4, 5), '∘'));
    }

    #[test]
    fn a_picture_may_wait_for_its_beat() {
        let path = "dungeon/fights/x.toml";
        let gold = "ink = \"gold\"\n";
        let timed = |more: &str| with(ALTAR, gold, &format!("{gold}{more}\n"));
        let times = |text: &str| {
            let library = parse(&[(path, text)]).unwrap();
            let art = &library.fights["x"].common.art;
            art.iter().map(|a| (a.every, a.beat)).collect::<Vec<_>>()
        };
        let always = (12, (1, 1));
        assert_eq!(times(ALTAR), [always, always]);
        assert_eq!(times(&timed("beat = [2, 3]")), [always, (12, (2, 3))]);
        let slow = timed("beat = [2, 2]\nevery = 10");
        assert_eq!(times(&slow), [always, (10, (2, 2))]);
        for (more, expected) in [
            (
                "beat = [3, 2]",
                "art 2: [3, 2] is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = [0, 2]",
                "art 2: [0, 2] is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = [1]",
                "art 2: [1] is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = [-1, 2]",
                "art 2: [-1, 2] is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = 1",
                "art 2: 1 is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = [\"a\", 2]",
                "art 2: [\"a\", 2] is no beat; the first of two is [1, 2]",
            ),
            (
                "beat = [1, 2]\nevery = 0",
                "art 2 every: it needs at least 1",
            ),
            (
                "beat = [1, 2]\nevery = -3",
                "art 2 every: it needs at least 1",
            ),
            (
                "every = 6",
                "art 2: every says how long a beat lasts, and beat is missing",
            ),
        ] {
            assert_eq!(
                problems(path, &timed(more)),
                [format!("{path}, {expected}")]
            );
        }
    }

    #[test]
    fn a_picture_may_have_inks_that_change() {
        let path = "dungeon/fights/x.toml";
        let gold = "ink = \"gold\"";
        let fire = with(ALTAR, gold, "flicker = [\"wine\", \"pink\"]");
        let library = parse(&[(path, &fire)]).unwrap();
        let art = &library.fights["x"].common.art;
        assert_eq!(art[0].flicker, []);
        assert_eq!(art[1].flicker, [Ink::WINE, Ink::PINK]);
        for (to, expected) in [
            (
                "ink = \"gold\"\nflicker = [\"wine\"]",
                "art 2: flicker and ink together, keep one".to_owned(),
            ),
            (
                "inks = [\"g  g\"]\nflicker = [\"wine\"]",
                "art 2: flicker and inks together, keep one".to_owned(),
            ),
            (
                "flicker = [\"wine\", \"purple\"]",
                format!("art 2: \"purple\" is no colour; use one of {COLOURS}"),
            ),
            ("flicker = []", "art 2: inks is missing".to_owned()),
        ] {
            assert_eq!(
                problem(path, ALTAR, gold, to),
                format!("{path}, {expected}")
            );
        }
    }

    #[test]
    fn a_foe_has_a_short_name_and_whole_rows() {
        let path = "dungeon/foes/x.toml";
        for (from, to, expected) in [
            ("Bug", "Monolith", "name: 8 letters, 7 fit"),
            ("'rgP'", "'rg'", "pose 1 row 2: 3 glyphs but 2 inks"),
            (", 'rrP']", "]", "pose 1: 4 rows of glyphs but 3 of inks"),
            (
                "inks ",
                "grounds = ['   ', '  ', '   ', '   ']\ninks ",
                "pose 1 row 2: 3 glyphs but 2 grounds",
            ),
            (
                "[[pose]]",
                "[[pose]]\nat = [1, 1]",
                "pose 1: a pose takes no at",
            ),
            (
                "[[pose]]",
                "[[pose]]\nbeat = [1, 2]",
                "pose 1: a pose takes no beat",
            ),
            (
                "[[pose]]",
                "[[pose]]\nevery = 6",
                "pose 1: a pose takes no every",
            ),
            ("[[pose]]", "[[art]]\nat = [1, 1]", "pose: it is missing"),
            (
                "ink = \"wine\"",
                "ink = \"wine\"\nevery = 0",
                "every: it needs at least 1",
            ),
            (
                "ink = \"wine\"",
                "ink = \"wine\"\nevery = -3",
                "every: it needs at least 1",
            ),
        ] {
            assert_eq!(problem(path, BUG, from, to), format!("{path}, {expected}"));
        }
        let wide = with(BUG, "'\\ /'", "'\\ // /'");
        assert_eq!(
            problem(path, &wide, "'u u'", "'u uu u'"),
            format!("{path}, pose 1: 6 by 4 cells, 5 by 4 fit")
        );
    }

    #[test]
    fn a_loop_has_an_end() {
        let list = "dungeon/lists/x.toml";
        let foe = "dungeon/foes/x.toml";
        let fight = "dungeon/fights/x.toml";
        for (path, text, from, to, place) in [
            (
                list,
                PARTY,
                "per_page = 3",
                "per_page = 3\nevery = N",
                "every",
            ),
            (
                foe,
                BUG,
                "ink = \"wine\"",
                "ink = \"wine\"\nevery = N",
                "every",
            ),
            (
                fight,
                ALTAR,
                "ink = \"gold\"",
                "ink = \"gold\"\nbeat = [1, 2]\nevery = N",
                "art 2 every",
            ),
        ] {
            parse(&[(path, &with(text, from, &to.replace('N', "600")))]).unwrap();
            for many in [
                "601",
                "100000",
                "2305843009213693952",
                "9223372036854775807",
            ] {
                assert_eq!(
                    problem(path, text, from, &to.replace('N', many)),
                    format!("{path}, {place}: {many} moments, it takes at most 600")
                );
            }
        }
        // Across the map and back, from the first point to the last.
        let room = "dungeon/rooms/x.toml";
        let walk = |points: usize| {
            let points: Vec<_> = (0..points).map(|n| [1 + n % 2 * 12, 7]).collect();
            with(ROOM, "[[1, 7], [14, 7]]", &format!("{points:?}"))
        };
        parse(&[(room, &walk(11))]).unwrap();
        for (points, steps) in [(12, 132), (400, 4788)] {
            assert_eq!(
                problems(room, &walk(points)),
                [format!("{room}, path: {steps} steps, it takes at most 120")]
            );
        }
    }

    #[test]
    fn all_problems_are_listed_in_the_order_of_the_files() {
        let text = with(TOWER, "\"navy\"", "\"purple\"");
        let text = with(&text, "~~~~tttt~~~~~~", "~~~~tttt~~~~~");
        let text = with(&text, "⧇", "漢");
        let files = [
            (PLACE, text.as_str()),
            ("dungeon/foes/y.toml", "ink = \"wine\""),
        ];
        assert_eq!(
            parse(&files).unwrap_err().0,
            [
                &format!("{PLACE}, floor: \"purple\" is no colour; use one of {COLOURS}"),
                "dungeon/places/x.toml, things.c: the font has no \"漢\"",
                "dungeon/places/x.toml, map row 2: 13 letters, it needs 14",
                "dungeon/foes/y.toml, name: it is missing",
                "dungeon/foes/y.toml, pose: it is missing",
            ]
        );
    }

    #[test]
    fn what_a_file_leaves_out_is_named() {
        assert_eq!(
            problems(
                PLACE,
                "[things]\nc = { ink = \"gold\" }\n[[text]]\nat = [2, 1]"
            ),
            [
                "kind: this folder needs \"place\"",
                "title: it is missing",
                "text 1: ink is missing",
                "text 1: say is missing",
                "wall: it is missing",
                "floor: it is missing",
                "trees: it is missing",
                "seed: it is missing",
                "things.c: glyph is missing",
                "map: it is missing",
            ]
            .map(|problem| format!("{PLACE}, {problem}"))
        );
        assert_eq!(
            problem(PLACE, TOWER, "\"place\"", "\"room\""),
            "dungeon/places/x.toml, kind: this folder needs \"place\""
        );
        assert_eq!(
            problem("dungeon/lists/x.toml", PARTY, "of = \"agents\"", ""),
            "dungeon/lists/x.toml, of: it is missing; a list is of \"agents\" or \"languages\""
        );
    }

    #[test]
    fn a_list_is_read_as_the_design_writes_it() {
        let list = parse(&[("lists/party.toml", PARTY)]).unwrap().lists["party"].clone();
        assert_eq!((list.of, list.per_page, list.every), (Of::Agents, 3, 12));
        assert_eq!((list.at, list.step), ((1, 3), (0, 4)));
        assert_eq!(list.item.box_size, (3, 3));
        assert_eq!(list.item.box_active, Tint::Ink(Ink::KHAKI));
        assert_eq!(list.item.text[0].ink, Tint::Slot("agent.ink".to_owned()));
        assert_eq!(list.item.text[2].zero, Some(Tint::Ink(Ink::DUSK)));
        assert_eq!((list.cursor.at, list.cursor.glyph), ((-1, 1), '►'));
    }

    #[test]
    fn an_item_has_pictures_of_its_own() {
        let path = "dungeon/lists/x.toml";
        let art = |at| {
            let art = "glyphs = [\"▟▙\", \"▜▛\"]\nink = \"{agent.ink}\"";
            format!("[[item.art]]\nat = {at}\n{art}\n\n[cursor]")
        };
        let list = parse(&[(path, &with(PARTY, "[cursor]", &art("[12, 1]")))]).unwrap();
        let list = &list.lists["x"];
        assert_eq!(
            (list.item.art[0].at, list.item.art[0].rows.len()),
            ((12, 1), 2)
        );
        let ink = Tint::Slot("agent.ink".to_owned());
        assert_eq!(list.item.art[0].rows[1][0].ink, ink);
        for (at, expected) in [
            ("[14, 1]", "item 1 reaches [16, 5], outside the screen"),
            ("[-2, 1]", "item 1 reaches [-1, 4], outside the screen"),
            ("[12, 4]", "item 3 reaches [14, 16], outside the screen"),
        ] {
            assert_eq!(
                problem(path, PARTY, "[cursor]", &art(at)),
                format!("{path}, item art 1: {expected}")
            );
        }
        let short = art("[12, 1]").replace("ink = \"{agent.ink}\"", "");
        assert_eq!(
            problem(path, PARTY, "[cursor]", &short),
            format!("{path}, item art 1: inks is missing")
        );
    }

    #[test]
    fn every_item_of_a_list_stays_on_the_screen() {
        let path = "dungeon/lists/x.toml";
        for (from, to, expected) in [
            (
                "at = [1, 3]",
                "at = [16, 3]",
                "at: [16, 3] is outside the screen",
            ),
            (
                "step = [0, 4]",
                "step = [0, 7]",
                "step: item 3 reaches [1, 17], outside the screen",
            ),
            (
                "step = [0, 4]",
                "step = [0, 6]",
                "item: item 3 reaches [3, 17], outside the screen",
            ),
            (
                "at = [-1, 1]",
                "at = [-2, 1]",
                "cursor: item 1 reaches [-1, 4], outside the screen",
            ),
            (
                "\"{agent.name}\"",
                "\"all of them\"",
                "item text 2: item 1 runs past column 14, where the frame is",
            ),
            (
                "at = [4, 0], ink = \"{agent.ink}\", say = \"{agent.name}\"",
                "at = [15, 0], ink = \"{agent.ink}\", say = \"{agent.name}\"",
                "item text 2: item 1 reaches [16, 3], outside the screen",
            ),
            (
                "say = \"{agent.name}\"",
                "say = \"all the agents\", center = true",
                "item text 2: item 1 starts before column 1, where the frame is",
            ),
            (
                "per_page = 3",
                "per_page = 0",
                "per_page: it needs at least 1",
            ),
            (
                "per_page = 3",
                "per_page = 3\nevery = -3",
                "every: it needs at least 1",
            ),
            (
                "box = [3, 3]",
                "box = [1, 3]",
                "item: a box needs at least two columns and two rows",
            ),
            (
                "per_page = 3",
                "per_page = 4000000000",
                "step: item 4000000000 reaches [1, 2147483647], outside the screen",
            ),
        ] {
            let text = with(PARTY, from, to);
            assert_eq!(problems(path, &text), [format!("{path}, {expected}")]);
        }
        // Ten letters end by the frame. On the first row of the screen there is room for one more,
        // but the next item is inside.
        parse(&[(path, &with(PARTY, "{agent.name}", "all agents"))]).unwrap();
        let high = with(PARTY, "at = [1, 3]", "at = [1, 0]");
        assert_eq!(
            problem(path, &high, "{agent.name}", "all of them"),
            format!("{path}, item text 2: item 2 runs past column 14, where the frame is")
        );
    }

    #[test]
    fn a_text_that_would_be_cut_is_refused() {
        let path = "dungeon/titles/x.toml";
        assert_eq!(
            problem(path, FIRE, "at = [4, 13]", "at = [5, 13]"),
            format!("{path}, text 3: it runs past column 14, where the frame is")
        );
        let centred = |say: &str| with(FIRE, "\"{login}\"", &format!("\"{say}\""));
        parse(&[(path, &centred("fourteen-signs"))]).unwrap();
        for (say, expected) in [
            ("fifteen-letters", "it runs past column 14"),
            ("sixteen-letters!", "it starts before column 1"),
        ] {
            assert_eq!(
                problems(path, &centred(say)),
                [format!("{path}, text 1: {expected}, where the frame is")]
            );
        }
    }

    #[test]
    fn the_fixed_letters_of_a_text_with_a_slot_must_fit() {
        assert_eq!(
            problem(
                "dungeon/fights/x.toml",
                ALTAR,
                " {login} ",
                "a very very long text indeed {login}"
            ),
            "dungeon/fights/x.toml, text 1: it runs past column 14, where the frame is"
        );
    }

    #[test]
    fn a_text_without_say_gets_one_line() {
        let path = "dungeon/lists/x.toml";
        for at in ["[-1, 1]", "[0, 0]", "[13, 0]"] {
            let from = "at = [4, 0], ink = \"{agent.ink}\", say = \"{agent.name}\"";
            let to = format!("at = {at}, ink = \"{{agent.ink}}\", center = true");
            assert_eq!(
                problem(path, PARTY, from, &to),
                format!("{path}, item text 2: say is missing")
            );
        }
    }

    #[test]
    fn a_picture_without_glyphs_gets_one_line() {
        let path = "dungeon/foes/x.toml";
        assert_eq!(
            problem(path, BUG, "glyphs = ['\\ /', '◢◉◣', '─█─', '◥▓◤']", ""),
            format!("{path}, pose 1: glyphs is missing")
        );
        let path = "dungeon/fights/x.toml";
        assert_eq!(
            problem(path, ALTAR, "glyphs  = [\"──────────────\"]", ""),
            format!("{path}, art 1: glyphs is missing")
        );
    }

    #[test]
    fn a_slot_left_open_is_not_blamed_on_the_font() {
        for (from, to) in [("{repo.name}", "{repo.name"), ("{repo.name}", "repo.name}")] {
            assert_eq!(
                problem(PLACE, TOWER, from, to),
                format!("{PLACE}, title: a slot opens with \"{{\" and closes with \"}}\"")
            );
        }
    }

    #[test]
    fn an_indented_map_gets_one_line() {
        let (head, rest) = ROOM.split_once("map = \"\"\"\n").unwrap();
        let (map, tail) = rest.split_once("\"\"\"").unwrap();
        let indented: String = map.lines().map(|row| format!("  {row}\n")).collect();
        let text = format!("{head}map = \"\"\"\n{indented}\"\"\"{tail}");
        let path = "dungeon/rooms/x.toml";
        assert_eq!(
            problems(path, &text),
            [format!(
                "{path}, map: its rows begin with spaces; start each one at the left margin"
            )]
        );
    }

    #[test]
    fn a_map_indented_with_tabs_gets_one_line() {
        let (head, rest) = TOWER.split_once("map = \"\"\"\n").unwrap();
        let (map, tail) = rest.split_once("\"\"\"").unwrap();
        let indented: String = map.lines().map(|row| format!("\t{row}\n")).collect();
        assert_eq!(
            problems(
                PLACE,
                &format!("{head}map = \"\"\"\n{indented}\"\"\"{tail}")
            ),
            [format!(
                "{PLACE}, map: its rows begin with spaces; start each one at the left margin"
            )]
        );
    }

    #[test]
    fn an_indented_row_is_named_and_hides_nothing() {
        let text = with(TOWER, "~t..#,,,#..t~~", "  ~t..#,,,#..t~~");
        let text = with(&text, "~~tt....tt~~~~", "~~tt.qq.tt~~~~");
        assert_eq!(
            problems(PLACE, &text),
            [
                "map row 7: it begins with spaces; start it at the left margin",
                "map row 3: \"q\" is no map letter and [things] does not define it",
            ]
            .map(|problem| format!("{PLACE}, {problem}"))
        );
    }

    #[test]
    fn a_slot_left_open_is_all_that_is_said_of_its_text() {
        let path = "dungeon/fights/x.toml";
        assert_eq!(
            problem(path, ALTAR, " {login} ", "a long open one {login"),
            format!("{path}, text 1: a slot opens with \"{{\" and closes with \"}}\"")
        );
    }

    #[test]
    fn a_title_has_no_skulls() {
        let path = "dungeon/titles/x.toml";
        assert_eq!(
            problem(path, FIRE, "\nt..@..f", "\nt!.@..f"),
            format!("{path}, map row 8: a title has no issues to show, leave \"!\" out")
        );
    }

    #[test]
    fn only_a_map_with_walls_needs_their_colours() {
        let wall = "wall = [\"clay\", \"wood\", \"ash\"]";
        assert_eq!(
            problem(PLACE, TOWER, wall, ""),
            format!("{PLACE}, wall: it is missing")
        );
        // The title has none; a place may do without too.
        let title = parse(&[("titles/x.toml", FIRE)]).unwrap().titles["x"].clone();
        let place = with(FIRE, "\"title\"", "\"place\"\ntitle = \"{repo.name}\"");
        let place = parse(&[(PLACE, &place)]).unwrap().places["x"].clone();
        assert_eq!([title.place.wall, place.wall], [[Ink::BLACK; 3]; 2]);
    }

    #[test]
    fn pictures_and_texts_are_read_as_the_design_writes_them() {
        let fight = parse(&[("fights/altar.toml", ALTAR)]).unwrap().fights["altar"].clone();
        let Common {
            title, art, text, ..
        } = fight.common;
        assert_eq!(title, "");
        let line = |ground| Mark {
            glyph: '─',
            ink: Tint::Ink(Ink::NAVY),
            ground,
            is_steady: false,
        };
        assert_eq!((art[0].at, art[0].rows[0].len()), ((1, 2), 14));
        assert_eq!(art[0].rows[0][0], line(Ink::BLACK));
        assert_eq!(art[0].rows[0][13], line(Ink::CREAM));
        assert_eq!(art[1].rows[0][3].ink, Tint::Ink(Ink::GOLD));
        assert_eq!((text[0].say.as_str(), text[0].shine), (" {login} ", true));
        assert_eq!((&text[0].zero, &text[0].blink), (&None, &None));
        assert!(!text[0].center);

        let path = "dungeon/fights/x.toml";
        let start = "at = [8, 13]\ncenter = true\nblink = \"stone\"";
        let text = with(ALTAR, "at = [2, 1]", start);
        let fight = parse(&[(path, &text)]).unwrap().fights["x"].clone();
        let text = &fight.common.text[0];
        assert_eq!((text.at, text.center), ((8, 13), true));
        assert_eq!(text.blink, Some(Tint::Ink(Ink::STONE)));
        assert_eq!(
            problem(path, ALTAR, "shine = true", "shine = true\nblink = \"off\""),
            format!("{path}, text 1: \"off\" is no colour; use one of {COLOURS}")
        );

        let eyes = "[[art]]\nat = [6, 5]\nglyphs = [\"◉  ◉\"]\nink = \"{agent.ink}\"\n\n[item]";
        let text = with(PARTY, "[item]", eyes);
        let list = parse(&[("lists/x.toml", &text)]).unwrap().lists["x"].clone();
        let eye = &list.common.art[0].rows[0][0];
        assert_eq!(eye.ink, Tint::Slot("agent.ink".to_owned()));
    }

    #[test]
    fn pictures_and_texts_stay_on_the_screen() {
        let path = "dungeon/fights/x.toml";
        for (from, to, expected) in [
            (
                "at = [1, 2]",
                "at = [3, 2]",
                "art 1 row 1: it runs past column 15",
            ),
            (
                "at = [1, 2]",
                "at = [1, 16]",
                "art 1: [1, 16] is outside the screen",
            ),
            (
                "at = [2, 1]",
                "at = [-1, 1]",
                "text 1: [-1, 1] is outside the screen",
            ),
            (
                "\" {login} \"",
                "\"far too long a text\"",
                "text 1: it runs past column 14, where the frame is",
            ),
            (
                "at = [2, 1]\nink = \"cream\"\nsay = \" {login} \"",
                "at = [5, 1]\nink = \"cream\"\nsay = \"twelve signs\"\ncenter = true",
                "text 1: it starts before column 1, where the frame is",
            ),
            (
                "at = [2, 1]\nink = \"cream\"\nsay = \" {login} \"",
                "at = [10, 1]\nink = \"cream\"\nsay = \"twelve signs\"\ncenter = true",
                "text 1: it runs past column 14, where the frame is",
            ),
            (
                "at = [2, 1]\nink = \"cream\"\nsay = \" {login} \"",
                "at = [5, 0]\nink = \"cream\"\nsay = \"twelve signs\"",
                "text 1: it runs past column 15",
            ),
            (
                "at = [2, 1]\nink = \"cream\"\nsay = \" {login} \"",
                "at = [5, 15]\nink = \"cream\"\nsay = \"twelve signs\"\ncenter = true",
                "text 1: it starts before column 0",
            ),
            (
                "ink = \"gold\"",
                "ink = \"gold\"\ninks = [\"gggg\"]",
                "art 2: ink and inks together, keep one",
            ),
            ("ink = \"gold\"", "", "art 2: inks is missing"),
        ] {
            assert_eq!(
                problem(path, ALTAR, from, to),
                format!("{path}, {expected}")
            );
        }
        let low = with(
            ALTAR,
            "at = [6, 5]\nglyphs = [\"◉  ◉\"]",
            "at = [6, 15]\nglyphs = [\"◉\", \"◉\"]",
        );
        assert_eq!(
            problems(path, &low),
            [format!("{path}, art 2 row 2: it runs past row 15")]
        );
        // The frame belongs to the screen, and a slot may be short.
        let edge = with(ALTAR, "at = [1, 2]", "at = [2, 15]");
        parse(&[(path, &with(&edge, "at = [2, 1]", "at = [14, 0]"))]).unwrap();
    }
}
