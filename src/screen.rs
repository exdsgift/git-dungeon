//! The screens, as plain data, and the files they come from.

mod check;
mod raw;
mod read;

use crate::encounter::Meeting;
use crate::palette::Ink;
pub use check::{Check, parse};
pub(crate) use raw::table_only;
use read::read;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{self, Write as _};
use std::path::Path;
use std::{fs, io};

/// The screens that come with the program, by their path in `assets/`.
const SHIPPED: &[(&str, &str)] = &[
    (
        "places/hold.toml",
        include_str!("../assets/places/hold.toml"),
    ),
    (
        "places/arena.toml",
        include_str!("../assets/places/arena.toml"),
    ),
    (
        "places/ruins.toml",
        include_str!("../assets/places/ruins.toml"),
    ),
    (
        "places/tower.toml",
        include_str!("../assets/places/tower.toml"),
    ),
    (
        "places/garden.toml",
        include_str!("../assets/places/garden.toml"),
    ),
    (
        "places/cells.toml",
        include_str!("../assets/places/cells.toml"),
    ),
    (
        "places/lighthouse.toml",
        include_str!("../assets/places/lighthouse.toml"),
    ),
    (
        "places/mine.toml",
        include_str!("../assets/places/mine.toml"),
    ),
    (
        "places/village.toml",
        include_str!("../assets/places/village.toml"),
    ),
    ("rooms/hold.toml", include_str!("../assets/rooms/hold.toml")),
    (
        "rooms/arena.toml",
        include_str!("../assets/rooms/arena.toml"),
    ),
    (
        "rooms/ruins.toml",
        include_str!("../assets/rooms/ruins.toml"),
    ),
    (
        "rooms/tower.toml",
        include_str!("../assets/rooms/tower.toml"),
    ),
    (
        "rooms/garden.toml",
        include_str!("../assets/rooms/garden.toml"),
    ),
    (
        "rooms/cells.toml",
        include_str!("../assets/rooms/cells.toml"),
    ),
    (
        "rooms/lighthouse.toml",
        include_str!("../assets/rooms/lighthouse.toml"),
    ),
    ("rooms/mine.toml", include_str!("../assets/rooms/mine.toml")),
    (
        "rooms/village.toml",
        include_str!("../assets/rooms/village.toml"),
    ),
    (
        "titles/fire.toml",
        include_str!("../assets/titles/fire.toml"),
    ),
    (
        "lists/party.toml",
        include_str!("../assets/lists/party.toml"),
    ),
    (
        "lists/spells.toml",
        include_str!("../assets/lists/spells.toml"),
    ),
    (
        "fights/altar.toml",
        include_str!("../assets/fights/altar.toml"),
    ),
    (
        "fights/forge.toml",
        include_str!("../assets/fights/forge.toml"),
    ),
    (
        "fights/crypt.toml",
        include_str!("../assets/fights/crypt.toml"),
    ),
    (
        "foes/legacy.toml",
        include_str!("../assets/foes/legacy.toml"),
    ),
    ("foes/bug.toml", include_str!("../assets/foes/bug.toml")),
    ("foes/flaky.toml", include_str!("../assets/foes/flaky.toml")),
    (
        "foes/overdue.toml",
        include_str!("../assets/foes/overdue.toml"),
    ),
    ("foes/leak.toml", include_str!("../assets/foes/leak.toml")),
    (
        "foes/tangle.toml",
        include_str!("../assets/foes/tangle.toml"),
    ),
    (
        "foes/depends.toml",
        include_str!("../assets/foes/depends.toml"),
    ),
    (
        "foes/relapse.toml",
        include_str!("../assets/foes/relapse.toml"),
    ),
    ("foes/clash.toml", include_str!("../assets/foes/clash.toml")),
    (
        "foes/backlog.toml",
        include_str!("../assets/foes/backlog.toml"),
    ),
    (
        "foes/timeout.toml",
        include_str!("../assets/foes/timeout.toml"),
    ),
    ("foes/null.toml", include_str!("../assets/foes/null.toml")),
    ("foes/loop.toml", include_str!("../assets/foes/loop.toml")),
    (
        "foes/zombie.toml",
        include_str!("../assets/foes/zombie.toml"),
    ),
    ("rests/camp.toml", include_str!("../assets/rests/camp.toml")),
    ("rests/dawn.toml", include_str!("../assets/rests/dawn.toml")),
    ("rests/lake.toml", include_str!("../assets/rests/lake.toml")),
    (
        "rests/meadow.toml",
        include_str!("../assets/rests/meadow.toml"),
    ),
    (
        "rests/night.toml",
        include_str!("../assets/rests/night.toml"),
    ),
    ("rests/snow.toml", include_str!("../assets/rests/snow.toml")),
];

/// The folders a file of one's own can be in, one for each kind. The rests are not among them: what moves
/// in each is written in the program.
const FOLDERS: [&str; 6] = ["titles", "places", "rooms", "lists", "fights", "foes"];

/// The names in a `show` that stand for something else than a list.
pub const NOT_LISTS: [&str; 6] = ["title", "project", "place", "room", "chart", "fight"];

/// Rows and columns of a map.
const MAP: i32 = 14;

/// Every screen there is, by the name of its file.
#[derive(Clone, Debug, PartialEq)]
pub struct Library {
    pub(crate) titles: BTreeMap<String, Title>,
    pub(crate) places: BTreeMap<String, Place>,
    pub(crate) rooms: BTreeMap<String, Room>,
    /// Which of the rooms are files of one's own, and not shipped.
    pub(crate) own_rooms: BTreeSet<String>,
    pub(crate) lists: BTreeMap<String, List>,
    pub(crate) fights: BTreeMap<String, Fight>,
    pub(crate) foes: BTreeMap<String, Foe>,
    /// What stands still in a week of rest, written as the room of a fight.
    pub(crate) rests: BTreeMap<String, Fight>,
}

/// What is wrong with the files, a line for each problem.
#[derive(Clone, Debug, PartialEq)]
pub struct Problems(pub(crate) Vec<String>);

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (nth, problem) in self.0.iter().enumerate() {
            if nth > 0 {
                f.write_char('\n')?;
            }
            for c in problem.chars() {
                // A problem quotes its file, which may hold orders for the terminal.
                if c.is_control() {
                    write!(f, "{}", c.escape_debug())?;
                } else {
                    f.write_char(c)?;
                }
            }
        }
        Ok(())
    }
}

impl Error for Problems {}

/// What a file describes, which decides the slots it can use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Title,
    Place,
    Room,
    List(Of),
    Fight,
    Foe,
}

/// What a list lists.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Of {
    Agents,
    Languages,
}

/// What every screen has: the header, and pictures and texts that stand still.
#[derive(Clone, Debug, PartialEq)]
pub struct Common {
    pub title: String,
    /// A number, or the slot of one.
    pub count: Option<String>,
    pub sign: char,
    pub art: Vec<Art>,
    pub text: Vec<Text>,
}

/// An ink, or the slot it comes from, without its braces.
#[derive(Clone, Debug, PartialEq)]
pub enum Tint {
    Ink(Ink),
    Slot(String),
}

/// A picture made of glyphs, row by row. A space lets what is under it show.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    /// Where its top left corner goes, on the screen or from the corner of its item in a list;
    /// (0, 0) for the pose of a foe, which has no place of its own.
    pub at: (i32, i32),
    pub rows: Vec<Vec<Mark>>,
    /// The inks its glyphs take in turn, instead of their own, if it changes.
    pub flicker: Vec<Ink>,
    /// How many moments a beat lasts.
    pub every: usize,
    /// The beat it shows in, counted from 1, and how many there are.
    pub beat: (usize, usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub glyph: char,
    pub ink: Tint,
    pub ground: Ink,
    /// Whether it keeps its ink in a picture that changes. No file says so.
    pub is_steady: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// On the screen, or from the corner of its item in a list.
    pub at: (i32, i32),
    pub ink: Tint,
    pub say: String,
    /// Whether the column of `at` is the middle of the text and not its start.
    pub center: bool,
    /// The ink it takes for a moment, again and again.
    pub blink: Option<Tint>,
    /// Whether a gleam runs over the letters.
    pub shine: bool,
    /// The ink for when its number is zero.
    pub zero: Option<Tint>,
}

/// What a letter of a map stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Letter {
    Ground,
    Path,
    Wood,
    Wall,
    Floor,
    Water,
    Plank,
    Door,
    Rock,
    Foe,
    Agent,
    Hero,
    /// Something the file defines in `[things]`.
    Thing(char),
}

/// The 14 by 14 cells inside the frame, counted from 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// The letter of each cell and what lies under it, row by row. Only figures and things
    /// stand on something else.
    cells: Vec<(Letter, Letter)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub glyph: char,
    pub ink: Ink,
    /// The inks it takes in turn, if it changes.
    pub flicker: Vec<Ink>,
}

/// A project seen from above.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub common: Common,
    pub map: Map,
    /// The top of a wall, its front in the shade, its shadow on the floor. Black in a room, which
    /// draws its walls by itself, and where the file names none because there is no wall.
    pub wall: [Ink; 3],
    pub floor: Ink,
    pub trees: Vec<Ink>,
    pub seed: i64,
    pub things: BTreeMap<char, Thing>,
}

/// A project as a room in the tunnels.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub place: Place,
    /// The points the party walks between.
    pub path: Vec<(i32, i32)>,
    pub chest: (i32, i32),
    /// What the party meets there in this game. No file says it.
    pub meeting: Option<Meeting>,
}

/// The first screen, drawn on a map as a place is.
#[derive(Clone, Debug, PartialEq)]
pub struct Title {
    pub place: Place,
}

/// Agents or languages, a page at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub common: Common,
    pub of: Of,
    pub per_page: usize,
    /// The corner of the first item.
    pub at: (i32, i32),
    /// From one item to the next.
    pub step: (i32, i32),
    /// How many moments an item stays active.
    pub every: usize,
    pub item: Item,
    pub cursor: Cursor,
}

/// What is drawn for each item of a list, from its corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Columns and rows of the box around it.
    pub box_size: (i32, i32),
    pub box_ink: Tint,
    /// The ink of the box of the active item.
    pub box_active: Tint,
    pub art: Vec<Art>,
    pub text: Vec<Text>,
}

/// The mark beside the active item, from its corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Cursor {
    pub at: (i32, i32),
    pub glyph: char,
    pub ink: Tint,
}

/// The room a foe is fought in.
#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    pub common: Common,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Foe {
    pub name: String,
    pub ink: Ink,
    /// How many moments a pose lasts.
    pub every: usize,
    /// The file in `fights/` of the room it is fought in.
    pub arena: String,
    pub poses: Vec<Art>,
    /// What it brings into the room.
    pub art: Vec<Art>,
}

impl Library {
    /// The screens that come with the program and those in `custom`, where a file takes the place
    /// of the one of the same name. Whatever else is in that folder is left alone.
    pub fn load(custom: Option<&Path>) -> Result<Library, Problems> {
        let shipped = |&(path, text): &(&str, &str)| (format!("assets/{path}"), text.to_owned());
        let mut files: Vec<_> = SHIPPED.iter().map(shipped).collect();
        let mut found = Vec::new();
        if let Some(dir) = custom {
            let given = dir.display().to_string();
            let given = given.trim_end_matches(['/', '\\']);
            for folder in FOLDERS {
                let names = toml_files(&dir.join(folder)).unwrap_or_else(|error| {
                    found.push(format!("{given}/{folder}: it cannot be read, {error}"));
                    Vec::new()
                });
                for name in names {
                    let path = format!("{given}/{folder}/{name}");
                    if let Some(name) = name.strip_suffix(".toml")
                        && folder == "lists"
                        && NOT_LISTS.contains(&name)
                    {
                        found.push(format!(
                            "{path}: nothing would show it; {name} is another screen in show, call \
                             the list something else"
                        ));
                    }
                    match fs::read_to_string(dir.join(folder).join(&name)) {
                        Ok(text) => files.push((path, text)),
                        Err(error) => found.push(unreadable(&path, &error)),
                    }
                }
            }
        }
        let mut library = Library::read(&files, &mut found);
        let own = files[SHIPPED.len()..].iter();
        let rooms = own.filter_map(|(path, _)| path.strip_suffix(".toml")?.rsplit_once("/rooms/"));
        library.own_rooms = rooms.map(|(_, name)| name.to_owned()).collect();
        let misplaced = library.misplaced(&files[SHIPPED.len()..], &found);
        found.extend(misplaced);
        if found.is_empty() {
            Ok(library)
        } else {
            Err(Problems(found))
        }
    }

    /// Reads files given as path and text, as if there were no others.
    #[cfg(test)]
    pub fn parse(files: &[(String, String)]) -> Result<Library, Problems> {
        let mut found = Vec::new();
        let library = Library::read(files, &mut found);
        if found.is_empty() {
            Ok(library)
        } else {
            Err(Problems(found))
        }
    }

    /// Reads files given as path and text. The folder a file is in tells its kind. One with problems
    /// is left out, and they are added to `found`.
    fn read(files: &[(String, String)], found: &mut Vec<String>) -> Library {
        let mut library = Library {
            titles: BTreeMap::new(),
            places: BTreeMap::new(),
            rooms: BTreeMap::new(),
            own_rooms: BTreeSet::new(),
            lists: BTreeMap::new(),
            fights: BTreeMap::new(),
            foes: BTreeMap::new(),
            rests: BTreeMap::new(),
        };
        for file in files {
            // `of` in the file has the last word on what a list lists.
            let list = Kind::List(Of::Agents);
            match file.0.rsplit('/').nth(1) {
                Some("titles") => read(file, Kind::Title, &mut library.titles, found, Check::title),
                Some("places") => read(file, Kind::Place, &mut library.places, found, Check::place),
                Some("rooms") => read(file, Kind::Room, &mut library.rooms, found, Check::room),
                Some("lists") => read(file, list, &mut library.lists, found, Check::list),
                Some("fights") => read(file, Kind::Fight, &mut library.fights, found, Check::fight),
                Some("rests") => read(file, Kind::Fight, &mut library.rests, found, Check::fight),
                Some("foes") => read(file, Kind::Foe, &mut library.foes, found, Check::foe),
                _ => unreachable!("{}: no kind of screen is in that folder", file.0),
            }
        }
        library
    }

    /// What is wrong between the files of one's `own`: an arena where no foe is fought, or a foe whose
    /// arena is not there. What a file with problems among those `found` would have said is not known,
    /// so nothing is told that it could make untrue.
    fn misplaced(&self, own: &[(String, String)], found: &[String]) -> Vec<String> {
        // A problem begins with the file or the folder it is about.
        let is_wrong = |path: String| found.iter().any(|problem| problem.starts_with(&path));
        let problem = |(path, _): &(String, String)| {
            let (folder, file) = path.rsplit_once('/')?;
            let name = file.strip_suffix(".toml")?;
            if let Some(dir) = folder.strip_suffix("fights") {
                let is_named = self.foes.values().any(|foe| foe.arena == name);
                (!is_named && !is_wrong(format!("{dir}foes"))).then(|| {
                    format!(
                        "{path}: nothing would show it; write arena = {name:?} in the file of a foe"
                    )
                })
            } else if let Some(dir) = folder.strip_suffix("foes")
                && !is_wrong(path.clone())
            {
                let arena = &self.foes[name].arena;
                let is_there = self.fights.contains_key(arena)
                    || is_wrong(format!("{dir}fights/{arena}.toml"))
                    || is_wrong(format!("{dir}fights:"));
                let arenas: Vec<_> = self.fights.keys().map(String::as_str).collect();
                let arenas = arenas.join(", ");
                (!is_there).then(|| format!("{path}, arena: {arena:?} is no arena; use {arenas}"))
            } else {
                None
            }
        };
        own.iter().filter_map(problem).collect()
    }
}

/// The names of the screens in a folder that come with the program.
pub fn shipped(folder: &str) -> Vec<&'static str> {
    let paths = SHIPPED.iter().filter_map(|(path, _)| path.split_once('/'));
    let names = paths.filter(|&(of, _)| of == folder);
    names
        .filter_map(|(_, file)| file.strip_suffix(".toml"))
        .collect()
}

/// The problem with a file that is there but gives no text.
pub fn unreadable(path: &str, error: &io::Error) -> String {
    // PowerShell 5 writes UTF-16 unless told otherwise.
    let why = match error.kind() {
        io::ErrorKind::InvalidData => "it is not UTF-8; save it as UTF-8".to_owned(),
        _ => error.to_string(),
    };
    format!("{path}: it cannot be read, {why}")
}

/// The names of the TOML files in a folder, in order; none when there is no such folder. Those that
/// begin with a dot are the system's.
fn toml_files(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut names = Vec::new();
    for entry in entries {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(".toml") && !name.starts_with('.') {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

impl Art {
    /// Its columns and its rows.
    pub fn size(&self) -> (usize, usize) {
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        (columns, self.rows.len())
    }
}

impl Letter {
    fn of(c: char) -> Letter {
        match c {
            '.' => Letter::Ground,
            ':' => Letter::Path,
            't' => Letter::Wood,
            '#' => Letter::Wall,
            ',' => Letter::Floor,
            '~' => Letter::Water,
            '=' => Letter::Plank,
            'D' => Letter::Door,
            '>' => Letter::Rock,
            '!' => Letter::Foe,
            '&' => Letter::Agent,
            '@' => Letter::Hero,
            _ => Letter::Thing(c),
        }
    }
}

impl Map {
    /// Cells that `rows` lacks become rock: the file is refused, and rock causes no more problems.
    pub fn new(rows: &[Vec<char>]) -> Map {
        let letter = |x: i32, y: i32| {
            let row = usize::try_from(y).ok().and_then(|y| rows.get(y));
            let c = usize::try_from(x).ok().and_then(|x| row?.get(x));
            c.map_or(Letter::Rock, |&c| Letter::of(c))
        };
        let cell = |x, y| {
            let on_top = letter(x, y);
            let under = match on_top {
                Letter::Foe | Letter::Agent | Letter::Hero | Letter::Thing(_) => {
                    let around = [(x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y)];
                    if around.iter().any(|&(x, y)| letter(x, y) == Letter::Floor) {
                        Letter::Floor
                    } else {
                        Letter::Ground
                    }
                }
                _ => on_top,
            };
            (on_top, under)
        };
        Map {
            cells: (0..MAP * MAP).map(|at| cell(at % MAP, at / MAP)).collect(),
        }
    }

    /// The letter of a cell; outside the map there is only ground.
    pub fn at(&self, x: i32, y: i32) -> Letter {
        if (1..=MAP).contains(&x) && (1..=MAP).contains(&y) {
            self.cells[((y - 1) * MAP + x - 1) as usize].0
        } else {
            Letter::Ground
        }
    }

    /// The cells made of `letter`, also where a figure or a thing stands on it, row by row.
    pub fn cells(&self, letter: Letter) -> Vec<(i32, i32)> {
        self.places(|&(_, under)| under == letter)
    }

    /// The cells where the map says `letter` itself, row by row: the spots of its figures.
    pub fn spots(&self, letter: Letter) -> Vec<(i32, i32)> {
        self.places(|&(on_top, _)| on_top == letter)
    }

    /// Digs or fills a cell: whatever stood on it goes.
    pub fn put(&mut self, x: i32, y: i32, letter: Letter) {
        if (1..=MAP).contains(&x) && (1..=MAP).contains(&y) {
            self.cells[((y - 1) * MAP + x - 1) as usize] = (letter, letter);
        }
    }

    /// Lets somebody stand on a cell.
    pub fn stand(&mut self, x: i32, y: i32, letter: Letter) {
        if (1..=MAP).contains(&x) && (1..=MAP).contains(&y) {
            self.cells[((y - 1) * MAP + x - 1) as usize].0 = letter;
        }
    }

    /// Takes away what stands on a cell.
    pub fn bare(&mut self, x: i32, y: i32) {
        if (1..=MAP).contains(&x) && (1..=MAP).contains(&y) {
            let cell = &mut self.cells[((y - 1) * MAP + x - 1) as usize];
            cell.0 = cell.1;
        }
    }

    fn places(&self, wanted: impl Fn(&(Letter, Letter)) -> bool) -> Vec<(i32, i32)> {
        let all = (0..).zip(&self.cells).filter(|(_, cell)| wanted(cell));
        all.map(|(at, _)| (at % MAP + 1, at / MAP + 1)).collect()
    }
}

impl Kind {
    /// What a file of this kind says in `kind`.
    fn name(self) -> &'static str {
        match self {
            Kind::Title => "title",
            Kind::Place => "place",
            Kind::Room => "room",
            Kind::List(_) => "list",
            Kind::Fight => "fight",
            Kind::Foe => "foe",
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::scratch::{scratch, write};

    pub(super) const TOWER: &str = include_str!("../assets/places/tower.toml");
    pub(super) const BUG: &str = include_str!("../assets/foes/bug.toml");
    pub(super) const PLACE: &str = "dungeon/places/x.toml";

    pub(super) const ROOM: &str = r#"
kind = "room"
title = "{repo.name}"
count = "{repo.stars}"
floor = "navy"
seed = 1
path = [[1, 7], [14, 7]]
chest = [9, 6]
map = """
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
>>>>#######>>>
#####..,..####
......,,,.....
.......,......
#####.....####
>>>>#######>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
>>>>>>>>>>>>>>
"""
"#;

    /// A list with little on it.
    pub(super) const PARTY: &str = r#"
kind = "list"
title = "Ŀ{level}"
of = "agents"
per_page = 3
at = [1, 3]
step = [0, 4]

[item]
box = [3, 3]
box_ink = "ash"
box_active = "khaki"
text = [
  { at = [1, 1], ink = "{agent.ink}", say = "{agent.glyph}" },
  { at = [4, 0], ink = "{agent.ink}", say = "{agent.name}" },
  { at = [4, 1], ink = "wine", say = "♡{agent.hearts}", zero = "dusk" },
  { at = [4, 2], ink = "cream", say = "†{agent.merged}", zero = "ash" },
]

[cursor]
at = [-1, 1]
glyph = "►"
ink = "cream"
"#;

    /// The pictures and texts a file may hold, and one that takes its ink from the data.
    pub(super) const ALTAR: &str = r#"
kind = "fight"
[[art]]
at = [1, 2]
glyphs  = ["──────────────"]
inks    = ["nnnnnnnnnnnnnn"]
grounds = ["             y"]

[[art]]
at = [6, 5]
glyphs = ["◉  ◉"]
ink = "gold"

[[text]]
at = [2, 1]
ink = "cream"
say = " {login} "
shine = true
"#;

    pub(super) const COLOURS: &str = "black, pine, navy, olive, ink, dusk, ash, teal, moss, stone, clay, \
        khaki, mauve, wood, wine, pink, gold, cream, indigo, blue, violet, green, ice, white";

    pub(super) fn parse(files: &[(&str, &str)]) -> Result<Library, Problems> {
        let owned = |&(path, text): &(&str, &str)| (path.to_owned(), text.to_owned());
        Library::parse(&files.iter().map(owned).collect::<Vec<_>>())
    }

    /// `text` with one thing changed, which must be there.
    pub(super) fn with(text: &str, from: &str, to: &str) -> String {
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1)
    }

    pub(super) fn tower() -> Place {
        parse(&[("places/tower.toml", TOWER)]).unwrap().places["tower"].clone()
    }

    pub(super) fn problems(path: &str, text: &str) -> Vec<String> {
        parse(&[(path, text)]).unwrap_err().0
    }

    /// The problems of `text` after one change to it, which are one.
    pub(super) fn problem(path: &str, text: &str, from: &str, to: &str) -> String {
        let found = problems(path, &with(text, from, to));
        assert_eq!(found.len(), 1, "{found:?}");
        found[0].clone()
    }

    #[test]
    fn every_shipped_file_is_compiled_in() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let mut on_disk = Vec::new();
        for folder in FOLDERS.into_iter().chain(["rests"]) {
            for name in toml_files(&assets.join(folder)).unwrap() {
                let text = fs::read_to_string(assets.join(folder).join(&name)).unwrap();
                on_disk.push((format!("{folder}/{name}"), text));
            }
        }
        let own = |&(path, text): &(&str, &str)| (path.to_owned(), text.to_owned());
        let mut shipped: Vec<_> = SHIPPED.iter().map(own).collect();
        on_disk.sort();
        shipped.sort();
        assert_eq!(shipped, on_disk);
        let library = Library::load(None).unwrap();
        assert_eq!(library.misplaced(&shipped, &[]), Vec::<String>::new());
    }

    #[test]
    fn a_place_is_read_from_plain_letters() {
        let place = tower();
        assert_eq!(place.map.spots(Letter::Hero), [(7, 10)]);
        assert_eq!(place.map.spots(Letter::Agent), [(9, 10), (5, 13)]);
        assert_eq!(place.map.spots(Letter::Thing('c')), [(7, 6)]);
        assert_eq!(place.map.at(1, 1), Letter::Water);
        assert_eq!(place.map.at(14, 14), Letter::Wood);
        assert_eq!(place.map.at(7, 5), Letter::Door);
        assert_eq!(place.map.cells(Letter::Plank), [(7, 11), (7, 12)]);
        for (x, y) in [(0, 1), (1, 0), (15, 1), (1, 15)] {
            assert_eq!(place.map.at(x, y), Letter::Ground);
        }
        let chest = Thing {
            glyph: '⧇',
            ink: Ink::GOLD,
            flicker: Vec::new(),
        };
        assert_eq!(place.things[&'c'], chest);
        let gate = "ink = \"gold\", flicker = [\"violet\", \"indigo\"]";
        let gate = with(TOWER, "ink = \"gold\"", gate);
        let gate = parse(&[("places/x.toml", &gate)]).unwrap().places["x"].clone();
        assert_eq!(gate.things[&'c'].flicker, [Ink::VIOLET, Ink::INDIGO]);
        assert_eq!(place.common.title, "{repo.name}");
        assert_eq!(place.common.count.as_deref(), Some("{repo.stars}"));
        assert_eq!(place.wall, [Ink::CLAY, Ink::WOOD, Ink::ASH]);
        let trees = [
            Ink::INK,
            Ink::DUSK,
            Ink::MOSS,
            Ink::OLIVE,
            Ink::INK,
            Ink::DUSK,
        ];
        assert_eq!(place.trees, trees);
        assert_eq!((place.floor, place.seed), (Ink::NAVY, 9075));
    }

    #[test]
    fn ground_under_a_figure_follows_its_neighbours() {
        let map = tower().map;
        let floor = map.cells(Letter::Floor);
        assert!(floor.contains(&(7, 6)));
        assert!(!map.spots(Letter::Floor).contains(&(7, 6)));
        // The flame, the thing by the path, the hero and the agent are out in the open.
        for cell in [(10, 8), (10, 9), (7, 10), (9, 10)] {
            assert!(map.cells(Letter::Ground).contains(&cell), "{cell:?}");
            assert!(!floor.contains(&cell), "{cell:?}");
        }
    }

    #[test]
    fn only_toml_in_known_folders_counts() {
        let shipped = Library::load(None).unwrap();
        let dir = scratch("strangers");
        assert_eq!(Library::load(Some(&dir.join("none"))).unwrap(), shipped);
        write(&dir, "README.md", "hello");
        write(&dir, ".DS_Store", [0xff, 0xfe]);
        write(&dir, "places/notes.txt", "hello");
        write(&dir, "places/.DS_Store", [0xff, 0xfe]);
        // What a Mac leaves beside a file on a disk that is not its own.
        write(&dir, "places/._tower.toml", [0xff, 0xfe]);
        write(&dir, "places/.toml", "hello");
        write(&dir, "drafts/x.toml", "hello");
        assert_eq!(Library::load(Some(&dir)).unwrap(), shipped);
        write(&dir, "places/harbour.toml", TOWER);
        let library = Library::load(Some(&dir)).unwrap();
        assert_eq!(library.places["harbour"], library.places["tower"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_custom_file_replaces_the_shipped_one_of_the_same_name() {
        let dir = scratch("replace");
        write(
            &dir,
            "places/tower.toml",
            with(TOWER, "seed = 9075", "seed = 6"),
        );
        let library = Library::load(Some(&dir)).unwrap();
        assert_eq!(library.places["tower"].seed, 6);
        assert_eq!(library.foes["bug"].name, "Bug");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_file_nothing_would_show_is_a_mistake() {
        let dir = scratch("unshown");
        let shipped = |name: &str| {
            let found = SHIPPED.iter().find(|(path, _)| *path == name);
            found.unwrap().1
        };
        write(&dir, "titles/camp.toml", shipped("titles/fire.toml"));
        write(&dir, "fights/altar.toml", shipped("fights/altar.toml"));
        write(&dir, "lists/crew.toml", shipped("lists/party.toml"));
        Library::load(Some(&dir)).unwrap();
        for name in NOT_LISTS {
            write(
                &dir,
                &format!("lists/{name}.toml"),
                shipped("lists/party.toml"),
            );
        }
        let Problems(found) = Library::load(Some(&dir)).unwrap_err();
        assert_eq!(found.len(), NOT_LISTS.len(), "{found:?}");
        let start = format!("{}/lists/chart.toml: ", dir.display());
        assert!(found[0].starts_with(&start), "{}", found[0]);
        assert!(found[0].contains("something else"), "{}", found[0]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_foe_is_fought_in_the_arena_it_names() {
        let dir = scratch("arenas");
        let in_a = |arena: &str| with(BUG, "ink = ", &format!("arena = \"{arena}\"\nink = "));
        write(&dir, "fights/bridge.toml", ALTAR);
        let problems = |dir: &Path| {
            let found = Library::load(Some(dir)).unwrap_err().to_string();
            found.replace(&dir.display().to_string(), "dungeon")
        };
        let unnamed = "dungeon/fights/bridge.toml: nothing would show it; write arena = \"bridge\" in \
                       the file of a foe";
        assert_eq!(problems(&dir), unnamed);
        write(&dir, "foes/typo.toml", in_a("bridje"));
        let unknown = "dungeon/foes/typo.toml, arena: \"bridje\" is no arena; use altar, bridge, crypt, \
                       forge";
        assert_eq!(problems(&dir), format!("{unnamed}\n{unknown}"));
        write(&dir, "foes/typo.toml", in_a("bridge"));
        let library = Library::load(Some(&dir)).unwrap();
        assert_eq!(library.foes["typo"].arena, "bridge");
        // Whoever names none is fought where everybody was.
        assert_eq!(library.foes["bug"].arena, "altar");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn mistakes_about_arenas_are_told_with_all_the_others() {
        let dir = scratch("all-at-once");
        let in_a = |arena: &str| with(BUG, "ink = ", &format!("arena = \"{arena}\"\nink = "));
        let told = || {
            let found = Library::load(Some(&dir)).unwrap_err().to_string();
            found.replace(&dir.display().to_string(), "dungeon")
        };
        let bad_ink = "dungeon/foes/b.toml, ink: \"sea\" is no colour";
        let unknown =
            |arenas| format!("dungeon/foes/a.toml, arena: \"bridje\" is no arena; use {arenas}");
        write(&dir, "foes/a.toml", in_a("bridje"));
        write(
            &dir,
            "foes/b.toml",
            with(&in_a("bridge"), "\"wine\"", "\"sea\""),
        );
        assert!(told().starts_with(bad_ink), "{}", told());
        assert!(
            told().ends_with(&unknown("altar, crypt, forge")),
            "{}",
            told()
        );
        // The foe that cannot be read may be the one that names it.
        write(&dir, "fights/bridge.toml", ALTAR);
        assert!(
            told().ends_with(&unknown("altar, bridge, crypt, forge")),
            "{}",
            told()
        );
        assert!(!told().contains("nothing would show it"), "{}", told());
        write(&dir, "foes/b.toml", [0xff, 0xfe]);
        assert!(!told().contains("nothing would show it"), "{}", told());
        // Nor is an arena missing because its own file is wrong.
        write(&dir, "foes/a.toml", in_a("bridge"));
        write(&dir, "foes/b.toml", in_a("bridge"));
        for wrong in [&b"kind = 1"[..], &[0xff, 0xfe]] {
            write(&dir, "fights/bridge.toml", wrong);
            assert_eq!(told().lines().count(), 1, "{}", told());
            assert!(
                told().starts_with("dungeon/fights/bridge.toml"),
                "{}",
                told()
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_shipped_arena_may_be_left_without_foes() {
        let dir = scratch("no-altar");
        write(&dir, "fights/bridge.toml", ALTAR);
        for name in shipped("foes") {
            let foe = with(BUG, "ink = ", "arena = \"bridge\"\nink = ");
            write(&dir, &format!("foes/{name}.toml"), foe);
        }
        Library::load(Some(&dir)).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn problems_name_the_file_as_the_person_knows_it() {
        let dir = scratch("names");
        write(&dir, "rooms/b.toml", "x");
        write(&dir, "places/b.toml", with(TOWER, "\"navy\"", "\"sea\""));
        write(&dir, "places/a.toml", [0xff, 0xfe]);
        let given = format!("{}/", dir.display());
        let found = Library::load(Some(Path::new(&given))).unwrap_err();
        let start = |path: &str| format!("{}/{path}", dir.display());
        let lines: Vec<_> = found.0.iter().map(String::as_str).collect();
        assert_eq!(lines.len(), 3, "{found}");
        assert!(lines[0].starts_with(&start("places/a.toml: it cannot be read, ")));
        assert!(lines[1].starts_with(&start("places/b.toml, floor: \"sea\" is no colour")));
        assert!(lines[2].starts_with(&start("rooms/b.toml, line 1: ")));
        assert_eq!(found.to_string(), lines.join("\n"));
        fs::remove_dir_all(dir).unwrap();
    }
}
