//! git-dungeon draws a GitHub profile as a small exploration game made of the glyphs of a font, a
//! looping GIF for a profile README. The game plays itself, screen after screen, and each turn has
//! the next projects.

mod agents;
mod collect;
mod config;
mod data;
#[cfg(test)]
mod docs;
mod encode;
mod font;
mod game;
mod grid;
mod kinds;
mod languages;
mod names;
mod noise;
mod paint;
mod palette;
mod phosphor;
mod screen;
mod show;
mod slots;
mod story;

use collect::CollectError;
use config::{Config, GIF_FILE, Picture};
use data::Snapshot;
use encode::{MOMENT, encode};
use screen::Library;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use show::Slide;
use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{fs, io};

/// Exit status for a command line that makes no sense, as in most command-line tools.
const USAGE_ERROR: u8 = 2;
/// The file with what was read, beside the pictures.
const DATA_FILE: &str = "dungeon.json";
/// Where the configuration and the screens of one's own are, if there are any.
const CONFIG_FILE: &str = "dungeon.toml";
const SCREENS_DIR: &str = "dungeon";

/// What the command line asks for.
#[derive(Debug)]
struct Options {
    source: Source,
    /// The folder that receives the files.
    out: PathBuf,
    /// The configuration, if named by hand.
    config: Option<PathBuf>,
    /// The folder of the screens of one's own, if named by hand.
    screens: Option<PathBuf>,
    /// The number of the game.
    turn: u64,
    /// The only screen to draw.
    screen: Option<String>,
}

/// Where the profile comes from.
#[derive(Debug, PartialEq)]
enum Source {
    /// GitHub, by its login.
    Login(String),
    /// The `DATA_FILE` of an earlier run.
    Again,
    /// The invented one.
    Example,
}

/// What reads a profile from GitHub: a login, and the projects to show.
type Reader = fn(&str, &[String]) -> Result<Snapshot, CollectError>;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|arg| arg.to_str()) {
        Some("--help" | "-h") => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Some("--version" | "-V") => {
            println!("git-dungeon {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    let Some(options) = parse(&args) else {
        eprintln!("{}", usage());
        return ExitCode::from(USAGE_ERROR);
    };
    match run(&options, collect::collect) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("git-dungeon: {error}");
            ExitCode::FAILURE
        }
    }
}

/// What `--help` prints.
fn usage() -> String {
    format!(
        "usage: git-dungeon [LOGIN] --output-dir DIR [--config FILE] [--screens FOLDER]\n\
         {indent}[--turn N] [--screen NAME] [--example]\n\n\
         Reads the public profile of LOGIN through the GitHub CLI and writes DIR/{GIF_FILE}, a\n\
         small game that plays itself, and DIR/{DATA_FILE}, what was read. Prints the projects\n\
         and the screens as Markdown. Without LOGIN it draws again from DIR/{DATA_FILE}, reading\n\
         nothing from the network; with --example it draws an invented profile. LOGIN comes\n\
         before the options and does not go with --example.\n\n\
         FILE says what to show and how, FOLDER holds screens of your own; {CONFIG_FILE} and\n\
         {SCREENS_DIR}, if they are there, when not given. N, 0 by default, is the number of the\n\
         game: each one has the next projects. NAME draws one screen alone, by the name of its\n\
         file: tower, rooms/tower, party, bug. Only project is two: its place, then its room.",
        indent = " ".repeat(19),
    )
}

/// Reads the command line: one login at most, before the options, and each option at most once,
/// with its value. `None` for anything else.
fn parse(args: &[OsString]) -> Option<Options> {
    let is_login = |arg: &&OsString| !arg.is_empty() && !arg.to_string_lossy().starts_with('-');
    let login = args.first().filter(is_login);
    let (mut out, mut config, mut screens) = (None, None, None);
    let (mut turn, mut screen, mut example) = (None, None, false);
    let mut args = args[usize::from(login.is_some())..].iter();
    while let Some(flag) = args.next() {
        let flag = flag.to_str()?;
        if flag == "--example" && !example {
            example = true;
            continue;
        }
        // An option after another is a value forgotten.
        let is_value =
            |value: &&OsString| !value.is_empty() && !value.to_string_lossy().starts_with("--");
        let value = args.next().filter(is_value)?;
        match flag {
            "--output-dir" if out.is_none() => out = Some(PathBuf::from(value)),
            "--config" if config.is_none() => config = Some(PathBuf::from(value)),
            "--screens" if screens.is_none() => screens = Some(PathBuf::from(value)),
            "--turn" if turn.is_none() => turn = Some(value.to_str()?.parse().ok()?),
            "--screen" if screen.is_none() => screen = Some(value.to_str()?.to_owned()),
            _ => return None,
        }
    }
    Some(Options {
        source: match (login, example) {
            (Some(login), false) => Source::Login(login.to_str()?.to_owned()),
            (None, true) => Source::Example,
            (None, false) => Source::Again,
            (Some(_), true) => return None,
        },
        out: out?,
        config,
        screens,
        turn: turn.unwrap_or(0),
        screen,
    })
}

/// Reads the profile, gives its projects their places, draws the pictures of the turn and writes
/// it all. Returns what to tell about it. Until everything is drawn nothing is written.
fn run(options: &Options, read: Reader) -> Result<String, Box<dyn Error>> {
    let (library, config) = load(options)?;
    let mut snapshot = match &options.source {
        Source::Login(login) => {
            let places = kept_places(&options.out).unwrap_or_else(|problem| {
                eprintln!("{problem}; the projects get new places");
                BTreeMap::new()
            });
            Snapshot {
                places,
                ..read(login, &config.projects)?
            }
        }
        Source::Again => read_json::<Snapshot>(&options.out.join(DATA_FILE))
            .map_err(|problem| format!("{problem}; give a LOGIN"))?,
        Source::Example => Snapshot::example(),
    };
    let places: Vec<&str> = library.places.keys().map(String::as_str).collect();
    let fixed = fixed_places(&config, &snapshot);
    snapshot.assign(&places, &fixed);

    let mut drawn: Vec<Drawn> = Vec::new();
    for Picture { file, show } in &config.pictures {
        let game = show::play(show, options.turn, &config, &library, &snapshot);
        let Some((slides, screens)) = game else {
            let show = show.join(", ");
            eprintln!("{file} is not drawn: the profile has nothing to show in {show}");
            continue;
        };
        drawn.push(Drawn {
            file,
            slides,
            seconds: (screens.iter().flatten().count() * usize::from(MOMENT)).div_ceil(100),
            gif: encode(&screens)?,
        });
    }

    let data = options.out.join(DATA_FILE);
    if options.source == Source::Example && data.exists() {
        eprintln!("left {} as it was, without the example", data.display());
    } else {
        let json = serde_json::to_string_pretty(&snapshot)? + "\n";
        replace_file(&options.out, DATA_FILE, json.as_bytes())?;
    }
    for Drawn { file, gif, .. } in &drawn {
        replace_file(&options.out, file, gif)?;
    }

    Ok(report(&snapshot, &drawn))
}

/// A picture: its file, the screens in it, how long they last and the GIF.
struct Drawn<'a> {
    file: &'a str,
    slides: Vec<Slide>,
    seconds: usize,
    gif: Vec<u8>,
}

/// The projects with their places and the pictures, as Markdown. A picture names its screens as one
/// asks for them, and the table says whose places they are.
fn report(snapshot: &Snapshot, drawn: &[Drawn]) -> String {
    let mut report = "| Project | Stars | Issues | Place |\n| --- | --- | --- | --- |\n".to_owned();
    for repo in &snapshot.repos {
        let (name, place) = (&repo.name, &snapshot.places[&repo.name]);
        let (stars, issues) = (repo.stars, repo.issues);
        // Without the backticks Markdown would make a name like `__init__` bold.
        report += &format!("| `{name}` | {stars} | {issues} | {place} |\n");
    }
    for picture in drawn {
        let slides: Vec<String> = picture.slides.iter().map(Slide::to_string).collect();
        let (file, slides, seconds) = (picture.file, slides.join(", "), picture.seconds);
        let size = picture.gif.len().div_ceil(1000);
        report += &format!("\n- `{file}`: {slides}; {seconds} s, {size} KB");
    }
    report
}

/// The screens there are, and the configuration, which shows only the screen asked for by name if
/// there is one.
fn load(options: &Options) -> Result<(Library, Config), Box<dyn Error>> {
    if let Some(dir) = options.screens.as_ref().filter(|dir| !dir.is_dir()) {
        return Err(format!("{}: there is no such folder", dir.display()).into());
    }
    if let Some(file) = options.config.as_ref().filter(|file| !file.exists()) {
        return Err(format!("{}: there is no such file", file.display()).into());
    }
    let screens = options.screens.as_deref();
    let library = Library::load(Some(screens.unwrap_or(Path::new(SCREENS_DIR))))?;
    let file = options.config.as_deref();
    let mut config = Config::load(file.unwrap_or(Path::new(CONFIG_FILE)), &library)?;
    if let Some(name) = &options.screen {
        names::find(name, &library)?;
        config.pictures = vec![Picture {
            file: GIF_FILE.to_owned(),
            show: vec![name.clone()],
        }];
    }
    Ok((library, config))
}

/// The places the configuration gives to the projects shown, by their names as GitHub writes them.
fn fixed_places(config: &Config, snapshot: &Snapshot) -> BTreeMap<String, String> {
    let fixed = snapshot.repos.iter().filter_map(|repo| {
        let mut places = config.places.iter();
        let (_, place) = places.find(|(name, _)| name.eq_ignore_ascii_case(&repo.name))?;
        Some((repo.name.clone(), place.clone()))
    });
    fixed.collect()
}

/// The places the projects had in an earlier run; none when there was no such run. The rest of the
/// snapshot may be of another version.
fn kept_places(out: &Path) -> Result<BTreeMap<String, String>, String> {
    #[derive(Deserialize)]
    struct Kept {
        places: BTreeMap<String, String>,
    }

    let path = out.join(DATA_FILE);
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    Ok(read_json::<Kept>(&path)?.places)
}

/// Reads a snapshot an earlier run wrote, or a part of it.
fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path);
    let text = text.map_err(|error| format!("{}: it cannot be read, {error}", path.display()))?;
    let snapshot = serde_json::from_str(&text);
    snapshot.map_err(|error| format!("{}: it is no snapshot, {error}", path.display()))
}

/// Writes `out/name`, replacing the file only once the new one is written in full.
fn replace_file(out: &Path, name: &str, contents: &[u8]) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let (partial, dest) = (out.join(format!(".{name}.tmp")), out.join(name));
    let failed = |what: &str, path: &Path, error: io::Error| {
        // The partial file is ours and useless now; failing to remove it changes nothing.
        let _ = fs::remove_file(&partial);
        format!("cannot {what} {}: {error}", path.display())
    };
    fs::write(&partial, contents).map_err(|e| failed("write", &partial, e))?;
    fs::rename(&partial, &dest).map_err(|e| failed("replace", &dest, e))?;
    eprintln!("wrote {}", dest.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::tests::{scratch, write};
    use std::ffi::OsStr;

    fn parsed(line: &str) -> Option<Options> {
        parse(&line.split(' ').map(OsString::from).collect::<Vec<_>>())
    }

    /// The options of a line without `--output-dir`, and the folder `out`.
    fn options(line: &str, out: &Path) -> Options {
        let out = out.to_owned();
        let parsed = parsed(&format!("{line} --output-dir x"));
        Options {
            out,
            ..parsed.unwrap()
        }
    }

    /// Reads the example as if it were on GitHub.
    fn reader(login: &str, _: &[String]) -> Result<Snapshot, CollectError> {
        let login = login.to_owned();
        Ok(Snapshot {
            login,
            ..Snapshot::example()
        })
    }

    fn no_reader(login: &str, _: &[String]) -> Result<Snapshot, CollectError> {
        panic!("{login} is read")
    }

    /// The names and the contents of the files in a folder.
    fn files(dir: &Path) -> BTreeMap<OsString, Vec<u8>> {
        let entries = fs::read_dir(dir).unwrap().map(Result::unwrap);
        entries
            .map(|entry| (entry.file_name(), fs::read(entry.path()).unwrap()))
            .collect()
    }

    fn places(out: &Path) -> BTreeMap<String, String> {
        let text = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        serde_json::from_str::<Snapshot>(&text).unwrap().places
    }

    #[test]
    fn options_come_in_any_order_and_have_defaults() {
        let line = "someone --turn 7 --screen tower --screens mine --config my.toml \
                    --output-dir out";
        let options = parsed(line).unwrap();
        assert_eq!(options.source, Source::Login("someone".to_owned()));
        assert_eq!((options.out, options.turn), (PathBuf::from("out"), 7));
        assert_eq!(options.config, Some(PathBuf::from("my.toml")));
        assert_eq!(options.screens, Some(PathBuf::from("mine")));
        assert_eq!(options.screen.as_deref(), Some("tower"));
        let options = parsed("--output-dir out").unwrap();
        assert_eq!((options.source, options.turn), (Source::Again, 0));
        assert_eq!((options.config, options.screens), (None, None));
        assert_eq!(options.screen, None);
        for line in ["--example --output-dir out", "--output-dir out --example"] {
            assert_eq!(parsed(line).unwrap().source, Source::Example);
        }
    }

    #[test]
    fn a_command_line_that_makes_no_sense_is_refused() {
        for line in [
            "someone",
            "--example",
            "someone --output-dir",
            "someone --output-dir a --output-dir b",
            "someone --output-dir a --turn -1",
            "someone --output-dir a --turn 1 --turn 2",
            "someone --output-dir a --example",
            "--example --example --output-dir a",
            "someone else --output-dir a",
            "--output-dir a someone",
            "--output-dir a --screen b --screen c",
            "--output-dir a --config",
            "--output-dir a --agents auto",
            "--output-dir --example",
            "someone --config --screens --output-dir a",
        ] {
            assert!(parsed(line).is_none(), "{line}");
        }
    }

    #[test]
    fn an_old_snapshot_does_not_stop_a_new_reading() {
        let out = scratch("old-snapshot");
        write(&out, DATA_FILE, "{ \"login\": ");
        let again = run(&options("--screen title", &out), no_reader).unwrap_err();
        let path = out.join(DATA_FILE).display().to_string();
        assert!(again.to_string().starts_with(&path), "{again}");
        assert!(again.to_string().ends_with("give a LOGIN"), "{again}");

        let warning = kept_places(&out).unwrap_err();
        assert!(warning.starts_with(&path), "{warning}");
        run(&options("someone --screen title", &out), reader).unwrap();
        assert_eq!(places(&out).len(), 6);
        // From now on there is a snapshot to draw again.
        assert_eq!(kept_places(&out), Ok(places(&out)));
        run(&options("--screen title", &out), no_reader).unwrap();
        fs::remove_dir_all(&out).unwrap();

        // The first time there is nothing to warn about.
        assert_eq!(kept_places(&out), Ok(BTreeMap::new()));
        let none = run(&options("--screen title", &out), no_reader).unwrap_err();
        assert!(none.to_string().contains(&path), "{none}");
        assert!(!out.exists());
    }

    #[test]
    fn places_are_kept_from_a_snapshot_of_another_shape() {
        let out = scratch("another-shape");
        let mut old = serde_json::to_value(Snapshot::example()).unwrap();
        let repo = Snapshot::example().repos[0].name.clone();
        old["places"] = serde_json::json!({ &repo: "tower" });
        old.as_object_mut().unwrap().remove("merged_week").unwrap();
        write(&out, DATA_FILE, old.to_string());
        run(&options("someone --screen title", &out), reader).unwrap();
        assert_eq!(places(&out)[&repo], "tower");
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn the_example_never_touches_a_real_snapshot() {
        let out = scratch("example");
        let example = options("--example --screen title", &out);
        // Whatever is in it, even if it is broken: it is not the example's.
        write(&out, DATA_FILE, "real");
        run(&example, no_reader).unwrap();
        let written = files(&out);
        assert_eq!(written[OsStr::new(DATA_FILE)], b"real");
        assert_eq!(written.len(), 2);
        // Where there is none, the example leaves its own.
        fs::remove_file(out.join(DATA_FILE)).unwrap();
        run(&example, no_reader).unwrap();
        assert_eq!(places(&out).len(), 6);
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_failed_write_leaves_the_old_picture_and_nothing_else() {
        let out = scratch("failed-write");
        write(&out, GIF_FILE, "old");
        write(&out, ".dungeon.gif.tmp/in-the-way", "");
        let title = options("--example --screen title", &out);
        let error = run(&title, no_reader).unwrap_err().to_string();
        assert!(error.contains(".dungeon.gif.tmp"), "{error}");
        assert_eq!(fs::read(out.join(GIF_FILE)).unwrap(), b"old");
        fs::remove_dir_all(&out).unwrap();

        // The new picture cannot be written in full.
        let partial = out.join(".dungeon.gif.tmp");
        write(&out, ".dungeon.gif.tmp", "");
        let mut locked = fs::metadata(&partial).unwrap().permissions();
        locked.set_readonly(true);
        fs::set_permissions(&partial, locked).unwrap();
        // It fails, but for a user who may write anywhere.
        let _ = replace_file(&out, GIF_FILE, b"new");
        assert!(!partial.exists());
        fs::remove_dir_all(&out).unwrap();

        // It is written, but cannot take the place of the old one.
        write(&out, "dungeon.gif/in-the-way", "");
        assert!(replace_file(&out, GIF_FILE, b"new").is_err());
        assert!(!partial.exists());
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn kept_places_survive_a_new_reading() {
        let out = scratch("kept-places");
        let repos = Snapshot::example().repos;
        let [first, second] = [0, 1].map(|at| repos[at].name.clone());
        let kept = [
            (first.clone(), "tower"),
            ("octo-hero/gone".to_owned(), "hold"),
        ];
        let kept: BTreeMap<_, _> = kept.map(|(name, place)| (name, place.to_owned())).into();
        let old = Snapshot {
            stars: 1,
            places: kept.clone(),
            ..Snapshot::example()
        };
        write(&out, DATA_FILE, serde_json::to_string(&old).unwrap());
        run(&options("someone --screen title", &out), reader).unwrap();
        let now = places(&out);
        assert_eq!(now.len(), 7);
        assert!(kept.iter().all(|(name, place)| now[name] == *place));
        // Nothing else of the old one is left.
        let written = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        assert!(written.contains("\"login\": \"someone\""));
        assert!(!written.contains("\"stars\": 1,\n  \"days\""));

        // The configuration has the last word, in whatever case it names a project.
        let ruins = format!("[places]\n\"{}\" = \"ruins\"\n", second.to_uppercase());
        write(&out, "my.toml", ruins);
        let config = Some(out.join("my.toml"));
        let options = options("someone --screen title", &out);
        run(&Options { config, ..options }, reader).unwrap();
        let fixed = places(&out);
        assert_eq!(
            (fixed[&first].as_str(), fixed[&second].as_str()),
            ("tower", "ruins")
        );
        assert_eq!(fixed.len(), 7);
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn nothing_is_written_when_a_file_is_wrong() {
        let dir = scratch("wrong-file");
        let out = dir.join("out");
        write(&dir, "out/dungeon.json", "old");
        write(&dir, "out/dungeon.gif", "old");
        write(&dir, "wrong/places/harbour.toml", "kind = \"place\"");
        write(&dir, "wrong.toml", "show = [\"towr\"]");
        write(&dir, "right.toml", "show = [\"title\"]");
        let before = files(&out);
        let path = |name: &str| Some(dir.join(name));
        let login = || options("someone", &out);
        for (wrong, cause) in [
            (
                Options {
                    screens: path("wrong"),
                    ..login()
                },
                "harbour.toml, ",
            ),
            (
                Options {
                    config: path("wrong.toml"),
                    ..login()
                },
                "wrong.toml, show: no screen is called \"towr\"",
            ),
            (
                Options {
                    screens: path("none"),
                    ..login()
                },
                "there is no such folder",
            ),
            (
                Options {
                    config: path("none.toml"),
                    ..login()
                },
                "there is no such file",
            ),
            (options("someone --screen towr", &out), "\"towr\""),
        ] {
            let error = run(&wrong, no_reader).unwrap_err().to_string();
            assert!(error.contains(cause), "{error}");
            assert!(files(&out) == before, "{cause}");
        }
        let nobody: Reader = |login, _| Err(CollectError::AccountNotFound(login.to_owned()));
        let config = path("right.toml");
        assert!(run(&Options { config, ..login() }, nobody).is_err());
        assert!(files(&out) == before);
        // Nor is the folder made.
        assert!(run(&options("someone", &dir.join("new")), nobody).is_err());
        assert!(!dir.join("new").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn one_screen_can_be_asked_by_name() {
        let out = scratch("one-screen");
        write(&out, "my.toml", "[[picture]]\nfile = \"other.gif\"\n");
        let config = Some(out.join("my.toml"));
        for (name, drawn) in [
            ("tower", "- `dungeon.gif`: places/tower; 10 s, "),
            ("rooms/tower", "- `dungeon.gif`: rooms/tower; "),
        ] {
            let options = options(&format!("--example --screen {name} --turn 3"), &out);
            let config = config.clone();
            let report = run(&Options { config, ..options }, no_reader).unwrap();
            assert!(report.contains(drawn), "{report}");
        }
        let names: Vec<_> = files(&out).into_keys().collect();
        assert_eq!(
            names,
            ["dungeon.gif", DATA_FILE, "my.toml"].map(OsString::from)
        );
        let unknown = run(&options("--example --screen towr", &out), no_reader);
        let unknown = unknown.unwrap_err().to_string();
        for name in ["\"towr\"", "title", "room", "party", "tower", "bug"] {
            assert!(unknown.contains(name), "{name}: {unknown}");
        }
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn each_picture_is_drawn_and_told() {
        let dir = scratch("pictures");
        let pictures = "[[picture]]\nfile = \"a.gif\"\nshow = [\"place\", \"title\"]\n\
                        [[picture]]\nfile = \"b.gif\"\nshow = [\"party\"]\n";
        write(&dir, "my.toml", pictures);
        let mut snapshot = Snapshot::example();
        snapshot.agents.clear();
        write(
            &dir,
            "out/dungeon.json",
            serde_json::to_string(&snapshot).unwrap(),
        );
        let out = dir.join("out");
        let drawing = |line: &str| Options {
            config: Some(dir.join("my.toml")),
            ..options(line, &out)
        };
        let report = run(&drawing("--turn 1"), no_reader).unwrap();
        let (table, below) = report.split_once("\n\n").unwrap();
        let repo = &snapshot.repos[1];
        let place = &places(&out)[&repo.name];
        let row = format!(
            "| `{}` | {} | {} | {place} |",
            repo.name, repo.stars, repo.issues
        );
        assert_eq!(table.lines().nth(3), Some(row.as_str()));
        assert_eq!(table.lines().count(), 8);
        // Nobody to show in the other: it is not drawn, and that is no error.
        let size = fs::read(out.join("a.gif")).unwrap().len().div_ceil(1000);
        assert_eq!(
            below,
            format!("- `a.gif`: places/{place}, title; 8 s, {size} KB")
        );
        assert!(!out.join("b.gif").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
