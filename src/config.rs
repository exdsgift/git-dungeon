//! `dungeon.toml`, which people write by hand.

use crate::agents::{self, AUTO};
use crate::data::Snapshot;
use crate::kinds::Hero;
use crate::names;
use crate::palette::Ink;
use crate::screen::{Check, Library, Problems, parse, table_only, unreadable};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::{fs, io};

/// What a person can choose. All of it may be left to the program.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `owner/name`, or `auto`.
    pub projects: Vec<String>,
    pub(crate) agents: String,
    pub(crate) hero: Hero,
    /// Languages that are not counted: notebooks and HTML, when the file does not say.
    pub(crate) skip_languages: Vec<String>,
    /// The place of a project, by its name as written: match it in any case.
    pub(crate) places: BTreeMap<String, String>,
    pub(crate) languages: BTreeMap<String, Icon>,
    /// At least one.
    pub pictures: Vec<Picture>,
    /// Whether places and rooms are shown without weather and encounters, to whoever looks at a file.
    pub(crate) is_plain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub glyph: char,
    pub ink: Ink,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub file: String,
    /// The screens of a game by name, in their order.
    pub show: Vec<String>,
}

/// The picture there is when the file names none.
pub const GIF_FILE: &str = "dungeon.gif";

/// The game there is when the file does not say.
const SHOW: [&str; 7] = [
    "title", "party", "project", "fight", "project", "spells", "chart",
];

impl Default for Config {
    fn default() -> Config {
        Config {
            projects: vec![AUTO.to_owned()],
            agents: AUTO.to_owned(),
            hero: Hero {
                glyph: '⚇',
                ink: Ink::GREEN,
            },
            skip_languages: ["Jupyter Notebook", "HTML"].map(str::to_owned).to_vec(),
            places: BTreeMap::new(),
            languages: BTreeMap::new(),
            pictures: vec![Picture {
                file: GIF_FILE.to_owned(),
                show: SHOW.map(str::to_owned).to_vec(),
            }],
            is_plain: false,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    show: Option<Vec<String>>,
    projects: Option<Vec<String>>,
    agents: Option<String>,
    hero: Option<RawIcon>,
    skip_languages: Option<Vec<String>>,
    #[serde(default)]
    places: BTreeMap<String, String>,
    #[serde(default)]
    languages: BTreeMap<String, RawIcon>,
    #[serde(default)]
    picture: Vec<RawPicture>,
}

#[derive(Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
struct RawIcon {
    glyph: Option<String>,
    ink: Option<String>,
}

table_only!(
    RawIcon,
    "a glyph and an ink, as in { glyph = \"⚇\", ink = \"green\" }"
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, expecting = "a table with file and show")]
struct RawPicture {
    file: Option<String>,
    show: Option<Vec<String>>,
}

impl Config {
    /// What `path` says; a file that is not there says nothing. The places and screens it
    /// names must be in `library`.
    pub fn load(path: &Path, library: &Library) -> Result<Config, Problems> {
        let name = path.display().to_string();
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
            Err(error) => return Err(Problems(vec![unreadable(&name, &error)])),
        };
        let raw: Raw = parse(&name, &text, &TOP).map_err(|problems| {
            let quoting = |problem| with_hint(problem, &name, &text);
            Problems(problems.into_iter().map(quoting).collect())
        })?;
        let mut check = Check::plain(name);
        let config = read(&mut check, raw, library);
        let found = check.into_problems();
        if found.is_empty() {
            Ok(config)
        } else {
            Err(Problems(found))
        }
    }

    /// The same choices, but for one picture that shows a screen alone, by one of the names a `show`
    /// can have. Nothing is there by chance: whoever draws a place sees what they drew.
    pub fn only(self, name: &str, library: &Library) -> Result<Config, String> {
        names::find(name, library)?;
        Ok(Config {
            pictures: vec![Picture {
                file: GIF_FILE.to_owned(),
                show: vec![name.to_owned()],
            }],
            is_plain: true,
            ..self
        })
    }

    /// Gives each project shown its place: the one the file names for it, in whatever case, or else
    /// one that the program chooses.
    pub fn settle(&self, library: &Library, snapshot: &mut Snapshot) {
        let fixed = snapshot.repos.iter().filter_map(|repo| {
            let mut places = self.places.iter();
            let (_, place) = places.find(|(name, _)| name.eq_ignore_ascii_case(&repo.name))?;
            Some((repo.name.clone(), place.clone()))
        });
        let fixed = fixed.collect();
        let places: Vec<&str> = library.places.keys().map(String::as_str).collect();
        snapshot.assign(&places, &fixed);
    }
}

/// The keys of the whole file.
const TOP: [&str; 5] = ["show", "projects", "agents", "hero", "skip_languages"];

/// Adds to what toml says of a line that its name lacks quotes, when it does.
fn with_hint(problem: String, name: &str, text: &str) -> String {
    let line = problem
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(", line "))
        .and_then(|rest| rest.split_once(':')?.0.parse::<usize>().ok())
        .and_then(|n| text.lines().nth(n - 1));
    let bare = line.is_some_and(|line| {
        let line = line.trim_start_matches('\u{feff}').trim_start();
        // In a header the name comes after the table's: [languages.NAME].
        let key = match line.strip_prefix('[') {
            Some(header) => header
                .rsplit_once(']')
                .map_or(header, |(inside, _)| inside)
                .split_once('.')
                .map(|(_, name)| name),
            None => line.split_once('=').map(|(key, _)| key),
        };
        key.map(str::trim).is_some_and(|key| {
            !key.starts_with(['"', '\'', '#'])
                && (key.contains(|c: char| c.is_whitespace() || "#+/".contains(c))
                    // A dot makes a table of the name: only then is its end an unknown key.
                    || !key.starts_with("hero.")
                        // Only a value in braces was meant to be a language of that name.
                        && line.split_once('=').is_none_or(|(_, v)| v.trim_start().starts_with('{'))
                        && key.rsplit_once('.').is_some_and(|(_, end)| {
                            problem.contains(&format!(": {end} means nothing here"))
                        }))
        })
    });
    if bare {
        format!("{problem}; a name with spaces or signs needs quotes, as in \"C#\"")
    } else {
        problem
    }
}

fn read(check: &mut Check, raw: Raw, library: &Library) -> Config {
    let default = Config::default();
    let show = raw.show;
    let show = show.unwrap_or_else(|| default.pictures[0].show.clone());
    screens(check, "show", &show, library);
    let projects = raw.projects.unwrap_or(default.projects);
    if projects.is_empty() {
        let what = "it names no project; write at least one, or leave it out";
        check.wrong("projects", what);
    }
    for project in &projects {
        if !project.eq_ignore_ascii_case(AUTO) && !is_project(project) {
            let what = format!("{project:?} is no project; write {AUTO:?} or owner/name");
            check.wrong("projects", what);
        }
    }
    let agents = raw.agents.unwrap_or(default.agents);
    // One at a time, as `choose` stops at the first it does not know.
    for agent in agents.split(',') {
        if let Err(what) = agents::choose(agent, &[]) {
            check.wrong("agents", what);
        }
    }
    let hero = raw.hero.map_or(default.hero, |raw| {
        let Icon { glyph, ink } = icon(check, "hero", raw);
        Hero { glyph, ink }
    });
    once(check, "places", raw.places.keys());
    for (project, place) in &raw.places {
        let key = format!("places.{project:?}");
        if !is_project(project) {
            check.wrong(&key, "a project is written owner/name");
        }
        if !library.places.contains_key(place) {
            let known: Vec<_> = library.places.keys().map(String::as_str).collect();
            let what = format!("{place:?} is no place; use {}", known.join(", "));
            check.wrong(&key, what);
        }
    }
    once(check, "languages", raw.languages.keys());
    let languages = raw.languages.into_iter().map(|(language, raw)| {
        let icon = icon(check, &format!("languages.{language:?}"), raw);
        (language, icon)
    });
    let languages = languages.collect();
    let pictures = pictures(check, raw.picture, &show, library);
    Config {
        projects,
        agents,
        hero,
        skip_languages: raw.skip_languages.unwrap_or(default.skip_languages),
        places: raw.places,
        languages,
        pictures,
        is_plain: false,
    }
}

fn icon(check: &mut Check, place: &str, raw: RawIcon) -> Icon {
    let glyph = check.glyph(place, "glyph", raw.glyph);
    let ink = check.need(place, "ink", raw.ink);
    let ink = ink.map_or(Ink::BLACK, |name| check.colour(place, &name));
    Icon { glyph, ink }
}

/// Names that differ only in case would be the same one.
fn once<'a>(check: &mut Check, table: &str, names: impl Iterator<Item = &'a String>) {
    let mut seen = Vec::new();
    for name in names {
        let lower = name.to_lowercase();
        if seen.contains(&lower) {
            let what = "it is there twice, in two cases; keep one";
            check.wrong(&format!("{table}.{name:?}"), what);
        }
        seen.push(lower);
    }
}

fn is_project(name: &str) -> bool {
    let parts: Vec<_> = name.split('/').collect();
    parts.len() == 2
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(in_a_name))
}

/// The characters of the names of owners, projects and files.
fn in_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-_.".contains(c)
}

/// Checks the names of a `show`.
fn screens(check: &mut Check, key: &str, names: &[String], library: &Library) {
    if names.is_empty() {
        check.wrong(
            key,
            "it names no screen; write at least one, or leave it out",
        );
    }
    for name in names {
        if let Err(what) = names::find(name, library) {
            check.wrong(key, what);
        }
    }
}

fn pictures(
    check: &mut Check,
    raw: Vec<RawPicture>,
    show: &[String],
    library: &Library,
) -> Vec<Picture> {
    let mut pictures: Vec<Picture> = Vec::new();
    for (raw, n) in raw.into_iter().zip(1..) {
        let place = format!("picture {n}");
        let given = check.need(&place, "file", raw.file);
        if let Some(file) = &given {
            let begins = file.starts_with(|c: char| c.is_ascii_alphanumeric());
            let ends = file.to_lowercase().ends_with(".gif");
            if !(begins && ends && file.chars().all(in_a_name)) {
                let what = format!(
                    "{file:?} is no file name; use letters, digits, \"-\", \"_\" and \".\", \
                     beginning with a letter or digit and ending in .gif"
                );
                check.wrong(&place, what);
            }
            // Some file systems take two cases for one file.
            let same = |other: &Picture| other.file.to_lowercase() == file.to_lowercase();
            // A picture with no file is stored with an empty name.
            if !file.is_empty() && pictures.iter().any(same) {
                let what = format!("{file:?} is written by another picture; choose another name");
                check.wrong(&place, what);
            }
        }
        if let Some(own) = &raw.show {
            screens(check, &format!("{place}, show"), own, library);
        }
        pictures.push(Picture {
            file: given.unwrap_or_default(),
            show: raw.show.unwrap_or_else(|| show.to_vec()),
        });
    }
    if pictures.is_empty() {
        pictures.push(Picture {
            file: GIF_FILE.to_owned(),
            show: show.to_vec(),
        });
    }
    pictures
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn library() -> Library {
        Library::load(None).unwrap()
    }

    /// `text` read as a `dungeon.toml` of this name, so that messages can be compared whole.
    pub fn load(test: &str, text: impl AsRef<[u8]>) -> Result<Config, Problems> {
        let dir = std::env::temp_dir().join(format!("git-dungeon-{}-{test}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path: PathBuf = dir.join("dungeon.toml");
        fs::write(&path, text).unwrap();
        let loaded = Config::load(&path, &library());
        fs::remove_dir_all(&dir).unwrap();
        let cut = format!("{}", path.display());
        loaded.map_err(|Problems(found)| {
            Problems(
                found
                    .iter()
                    .map(|p| p.replace(&cut, "dungeon.toml"))
                    .collect(),
            )
        })
    }

    /// The names of the screens there are, as a message lists them.
    fn list<'a>(known: impl Iterator<Item = &'a String>) -> String {
        let known: BTreeSet<&str> = known.map(String::as_str).collect();
        Vec::from_iter(known).join(", ")
    }

    pub fn icon(glyph: char, ink: Ink) -> Icon {
        Icon { glyph, ink }
    }

    #[test]
    fn everything_is_optional() {
        let missing = Path::new("no/such/dungeon.toml");
        assert_eq!(
            Config::load(missing, &library()).unwrap(),
            Config::default()
        );
        assert_eq!(load("empty", "").unwrap(), Config::default());
        assert_eq!(
            load("bom", "\u{feff}# nothing\r\n").unwrap(),
            Config::default()
        );
        assert_eq!(Config::default().pictures[0].file, "dungeon.gif");
        let one = load("one", "show = [\"chart\"]").unwrap();
        assert_eq!(one.pictures[0].show, ["chart"]);
        let inherits = "show = [\"fight\"]\n[[picture]]\nfile = \"a.gif\"";
        assert_eq!(
            load("inherits", inherits).unwrap().pictures[0].show,
            ["fight"]
        );
    }

    #[test]
    fn the_example_with_every_key_is_read() {
        let page = include_str!("../docs/configuration.md");
        let (_, after) = page.split_once("```toml dungeon.toml\n").unwrap();
        let config = load("every-key", after.split("```").next().unwrap()).unwrap();
        let words = |words: &[&str]| words.iter().map(|&w| w.to_owned()).collect::<Vec<_>>();
        let picture = |file: &str, show: Vec<String>| Picture {
            file: file.to_owned(),
            show,
        };
        let icons = [
            ("Zig".to_owned(), icon('⟁', Ink::GOLD)),
            ("C#".to_owned(), icon('♣', Ink::VIOLET)),
        ];
        let usual = Config::default().pictures[0].show.clone();
        let expected = Config {
            projects: words(&["octo-hero/lantern", "auto"]),
            agents: "auto, codex, cursor".to_owned(),
            places: [("octo-hero/lantern".to_owned(), "tower".to_owned())].into(),
            languages: icons.into(),
            pictures: vec![
                picture("dungeon.gif", usual),
                picture("dungeon-2.gif", words(&["chart"])),
            ],
            ..Config::default()
        };
        assert_eq!(config, expected);
        // GitHub does not tell two cases apart, nor does the program.
        let shouted = load("case", "projects = [\"Auto\"]\nagents = \"AUTO\"").unwrap();
        assert_eq!(
            (shouted.projects, shouted.agents),
            (words(&["Auto"]), "AUTO".to_owned())
        );
        let single = "show = [\"places/tower\", \"rooms/cells\"]";
        assert_eq!(
            load("single", single).unwrap().pictures[0].show,
            ["places/tower", "rooms/cells"]
        );
    }

    #[test]
    fn a_show_takes_whatever_one_screen_can_be_asked_by() {
        let names = [
            "tower",
            "rooms/cells",
            "bug",
            "foes/leak",
            "party",
            "project",
        ];
        let config = load("short", format!("show = {names:?}")).unwrap();
        assert_eq!(config.pictures[0].show, names);
    }

    #[test]
    fn mistakes_are_named() {
        let text = r#"
show = ["potions", "places/swamp", "rooms"]
projects = ["atlas", "@octo/map", "octo/a b"]
agents = "auto, clod, Claude Code, hal"
hero = { glyph = "漢" }
[places]
"atlas" = "swamp"
"Octo/Map" = "ruins"
"octo/map" = "ruins"
[languages]
Zig = { glyph = "ab", ink = "purple" }
[[picture]]
file = "out/a.gif"
show = ["nothing"]
[[picture]]
file = "b.png"
show = []
[[picture]]
file = "c.gif"
[[picture]]
file = "C.gif"
[[picture]]
[[picture]]
file = ""
[[picture]]
file = "a b?.gif"
[[picture]]
file = "..gif"
"#;
        let found = load("mistakes", text).unwrap_err().to_string();
        let screen = |name: &str| names::find(name, &library()).unwrap_err();
        let places = list(library().places.keys());
        let colours = crate::palette::NAMES.map(|n| n.0).join(", ");
        let agents = agents::AGENTS.each_ref().map(|a| a.id).join(", ");
        let name = "is no file name; use letters, digits, \"-\", \"_\" and \".\", \
                    beginning with a letter or digit and ending in .gif";
        let expected = [
            format!("show: {}", screen("potions")),
            format!("show: {}", screen("places/swamp")),
            format!("show: {}", screen("rooms")),
            "projects: \"atlas\" is no project; write \"auto\" or owner/name".to_owned(),
            "projects: \"@octo/map\" is no project; write \"auto\" or owner/name".to_owned(),
            "projects: \"octo/a b\" is no project; write \"auto\" or owner/name".to_owned(),
            format!("agents: no agent is called \"clod\"; use auto or any of {agents}"),
            format!("agents: no agent is called \"hal\"; use auto or any of {agents}"),
            "hero: the font has no \"漢\"".to_owned(),
            "hero: ink is missing".to_owned(),
            "places.\"octo/map\": it is there twice, in two cases; keep one".to_owned(),
            "places.\"atlas\": a project is written owner/name".to_owned(),
            format!("places.\"atlas\": \"swamp\" is no place; use {places}"),
            "languages.\"Zig\": \"ab\" is not one glyph".to_owned(),
            format!("languages.\"Zig\": \"purple\" is no colour; use one of {colours}"),
            format!("picture 1: \"out/a.gif\" {name}"),
            format!("picture 1, show: {}", screen("nothing")),
            format!("picture 2: \"b.png\" {name}"),
            "picture 2, show: it names no screen; write at least one, or leave it out".to_owned(),
            "picture 4: \"C.gif\" is written by another picture; choose another name".to_owned(),
            "picture 5: file is missing".to_owned(),
            format!("picture 6: \"\" {name}"),
            format!("picture 7: \"a b?.gif\" {name}"),
            format!("picture 8: \"..gif\" {name}"),
        ];
        let expected = expected.map(|what| format!("dungeon.toml, {what}"));
        assert_eq!(found, expected.join("\n"));

        for (test, text, start) in [
            (
                "key",
                "turns = 3",
                "line 1: turns means nothing here; use one of show, projects, ",
            ),
            (
                "flicker",
                "hero = { flicker = [] }",
                "line 1: flicker means nothing here; use glyph or ink",
            ),
            ("syntax", "show = [", "line 1: "),
        ] {
            let found = load(test, text).unwrap_err().to_string();
            assert!(
                found.starts_with(&format!("dungeon.toml, {start}")),
                "{found}"
            );
        }
    }

    #[test]
    fn mistakes_that_toml_would_put_badly_are_put_in_our_words() {
        let above = "move it above the first table";
        let cased = names::find("rooms/Tower", &library()).unwrap_err();
        let quotes = "a name with spaces or signs needs quotes, as in \"C#\"";
        for (test, text, what) in [
            (
                "below-places",
                "[places]\nshow = [\"chart\"]",
                format!("show: it is below [places]; {above}"),
            ),
            (
                "below-languages",
                "[languages]\nskip_languages = [\"HTML\"]",
                format!("skip_languages: it is below [languages]; {above}"),
            ),
            (
                "string",
                "show = \"chart\"",
                "line 1, show: it is a list; write [\"chart\"]".to_owned(),
            ),
            (
                "in-picture",
                "[[picture]]\nfile = \"a.gif\"\nshow = \"fight\"",
                "line 3, show: it is a list; write [\"fight\"]".to_owned(),
            ),
            (
                "table",
                "[picture]\nfile = \"a.gif\"",
                "line 1: write [[picture]] with double brackets, one block a picture".to_owned(),
            ),
            (
                "below-picture",
                "[[picture]]\nfile = \"a.gif\"\nshow = [\"fight\"]\nagents = \"auto\"",
                format!("agents: it is below [[picture]]; {above}"),
            ),
            (
                "header",
                "[show]",
                "line 1: show is no table; write show = above the first table".to_owned(),
            ),
            (
                "unquoted",
                "[places]\n\"octo/map\" = ruins",
                "line 2, \"octo/map\": write a word in quotes, as \"ruins\"; numbers, true and false \
                 go without"
                    .to_owned(),
            ),
            (
                "type",
                "\nhero = \"me\"",
                "line 2, hero: it needs a glyph and an ink, as in { glyph = \"⚇\", ink = \"green\" }"
                    .to_owned(),
            ),
            (
                "agents",
                "agents = [\"auto\", \"codex\"]",
                "line 1, agents: it is one text; write it in quotes, without brackets".to_owned(),
            ),
            (
                "no-projects",
                "projects = []",
                "projects: it names no project; write at least one, or leave it out".to_owned(),
            ),
            (
                "case",
                "show = [\"rooms/Tower\"]",
                format!("show: {cased}"),
            ),
        ] {
            let found = load(test, text).unwrap_err().to_string();
            assert_eq!(found, format!("dungeon.toml, {what}"));
        }
        for (test, text) in [
            (
                "sharp",
                "[languages]\nC# = { glyph = \"#\", ink = \"blue\" }",
            ),
            (
                "plus",
                "[languages]\nC++ = { glyph = \"#\", ink = \"blue\" }",
            ),
            ("slash", "[places]\nocto/map = \"ruins\""),
            (
                "space",
                "[languages]\nJupyter Notebook = { glyph = \"#\", ink = \"blue\" }",
            ),
            ("header-sharp", "\n[languages.C#]"),
            ("header-space", "\n[languages.Jupyter Notebook]"),
            (
                "dot",
                "[languages]\nNode.js = { glyph = \"#\", ink = \"blue\" }",
            ),
            ("header-dot", "\n[languages.Node.js]"),
        ] {
            let found = load(test, text).unwrap_err().to_string();
            assert!(found.starts_with("dungeon.toml, line 2: "), "{found}");
            assert!(found.ends_with(&format!("; {quotes}")), "{found}");
        }
        // A dot that is there on purpose gets no such advice.
        let dotted = load("meant-dot", "[languages]\nZig.ink = yes")
            .unwrap_err()
            .to_string();
        assert!(!dotted.contains(quotes), "{dotted}");
        for (test, value) in [("dot-text", "\"x\""), ("dot-number", "1")] {
            let text = format!("[languages]\nZig.colour = {value}");
            let found = load(test, text).unwrap_err().to_string();
            assert!(!found.contains(quotes), "{found}");
        }
        for (test, text, key) in [
            ("hero-list", "hero = [\"⚇\", \"green\"]", "hero"),
            ("icon-list", "[languages]\nZig = [\"z\", \"gold\"]", "Zig"),
        ] {
            let line = text.lines().count();
            let shape = "it needs a glyph and an ink, as in { glyph = \"⚇\", ink = \"green\" }";
            let found = load(test, text).unwrap_err().to_string();
            assert_eq!(found, format!("dungeon.toml, line {line}, {key}: {shape}"));
        }
        let utf16: Vec<u8> = "\u{feff}show = []"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let found = load("utf16", utf16).unwrap_err().to_string();
        assert_eq!(
            found,
            "dungeon.toml: it cannot be read, it is not UTF-8; save it as UTF-8"
        );
    }
}
