//! The command line of git-dungeon: what it asks for, and the files it reads and writes.

#[cfg(test)]
mod docs;
#[cfg(test)]
mod scratch;

use git_dungeon::{
    Changes, CollectError, Config, GIF_FILE, Library, MOMENT, Picture, Snapshot, collect, encode,
    play,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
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
/// The days after which a snapshot played in place of a new one is old.
const OLD: i64 = 7;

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

/// What reads a profile from GitHub: a login, the projects to show and the places of those known. It
/// also tells what became of them.
type Reader =
    fn(&str, &[String], &BTreeMap<String, String>) -> Result<(Snapshot, Changes), CollectError>;

/// Something the owner of the profile should know, though the game is drawn.
#[derive(Debug, PartialEq)]
struct Note {
    text: String,
    /// Whether it has waited for too long.
    is_old: bool,
}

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
    match run(&options, collect) {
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
         before the options and does not go with --example. If GitHub cannot be read, it draws\n\
         from DIR/{DATA_FILE} and says so.\n\n\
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

/// Reads the profile, gives its projects their places, counts how far the person has come, draws the
/// pictures of the turn and writes it all. Returns what to tell about it. Until everything is drawn
/// nothing is written.
fn run(options: &Options, read: Reader) -> Result<String, Box<dyn Error>> {
    let (library, config) = load(options)?;
    let (mut notes, mut is_new) = (Vec::new(), true);
    let (mut new, mut moved) = (BTreeSet::new(), Vec::new());
    let mut snapshot = match &options.source {
        Source::Login(login) => {
            let mut is_known = true;
            let mut places = kept_places(&options.out).unwrap_or_else(|problem| {
                eprintln!("{problem}; the projects get new places");
                is_known = false;
                BTreeMap::new()
            });
            let unsure = kept_part(&options.out, login, "unsure").unwrap_or_default();
            let mut unsure: BTreeSet<String> = unsure.unwrap_or_default();
            // The place of these is for now, so the reader looks for an old name of theirs again.
            let mut known = places.clone();
            for name in &unsure {
                known.entry(name.clone()).or_default().clear();
            }
            match read(login, &config.projects, &known) {
                Ok((mut snapshot, changes)) => {
                    // When nobody knows which ones there were, none passes for new.
                    if is_known {
                        let is_old = |name: &String| {
                            // One with an empty place is known by its name alone.
                            let is_settled =
                                places.get(name).is_some_and(|place| !place.is_empty());
                            let is_settled = is_settled && !unsure.contains(name);
                            let is_moved = changes.moved.iter().any(|(_, now)| now == name);
                            is_settled || is_moved || changes.unsure.contains(name)
                        };
                        let names = snapshot.repos.iter().map(|repo| repo.name.clone());
                        new = names.filter(|name| !is_old(name)).collect();
                    }
                    for (old, name) in &changes.moved {
                        let old = places.remove(old).unwrap_or_default();
                        let place = places.entry(name.clone()).or_default();
                        if !old.is_empty() && (place.is_empty() || unsure.remove(name)) {
                            *place = old;
                        }
                    }
                    let is_shown =
                        |name: &String| snapshot.repos.iter().any(|repo| repo.name == *name);
                    unsure.retain(|name| !is_shown(name) && changes.kept.contains(name));
                    unsure.extend(changes.unsure);
                    // Any other may be private now, and the file is public.
                    let is_named = |name: &str| {
                        let mut named = config.projects.iter();
                        named.any(|project| project.eq_ignore_ascii_case(name))
                    };
                    places.retain(|name, _| {
                        let is_kept = unsure.contains(name) || changes.kept.contains(name);
                        is_kept || is_shown(name) || is_named(name)
                    });
                    snapshot.unsure = Some(unsure).filter(|unsure| !unsure.is_empty());
                    moved = changes.moved;
                    // What the configuration names was found, now or before: also an old name that
                    // GitHub redirects, and a project after the last one shown.
                    for name in config.projects.iter().filter(|name| name.contains('/')) {
                        places.entry(name.clone()).or_default();
                    }
                    snapshot.places = places;
                    notes.extend(changes.gone.iter().map(|name| left_out(name)));
                    snapshot
                }
                Err(error) => {
                    let (last, note) = last_read(&options.out, login, error)?;
                    notes.push(note);
                    is_new = false;
                    last
                }
            }
        }
        Source::Again => read_json::<Snapshot>(&options.out.join(DATA_FILE))
            .map_err(|problem| format!("{problem}; give a LOGIN"))?,
        Source::Example => Snapshot::example(),
    };
    for note in &notes {
        eprintln!("{}", note.text);
    }
    config.settle(&library, &mut snapshot);
    if options.source != Source::Example {
        let kept = kept_part(&options.out, &snapshot.login, "progress");
        snapshot.progress = kept.unwrap_or_else(|problem| {
            eprintln!("{problem}; progress is counted again from the last year");
            None
        });
        // The profile as it was has nothing new.
        let kept = is_new.then(|| kept_part(&options.out, &snapshot.login, "seen"));
        snapshot.seen = kept.unwrap_or(Ok(None)).unwrap_or_else(|problem| {
            eprintln!("{problem}; this game has no news");
            None
        });
    }
    snapshot.advance();
    snapshot.rename(&moved);
    snapshot.compare(new);

    let mut drawn: Vec<Drawn> = Vec::new();
    let mut games = Vec::new();
    for Picture { file, show } in &config.pictures {
        let game = play(show, options.turn, &config, &library, &snapshot);
        let Some((names, screens, told)) = game else {
            let show = show.join(", ");
            eprintln!("{file} is not drawn: the profile has nothing to show in {show}");
            continue;
        };
        drawn.push(Drawn {
            file,
            names,
            seconds: (screens.iter().flatten().count() * usize::from(MOMENT)).div_ceil(100),
            gif: encode(&screens)?,
        });
        games.push(told);
    }
    snapshot.remember(&games);

    let data = options.out.join(DATA_FILE);
    if options.source == Source::Example && data.exists() {
        eprintln!("left {} as it was, without the example", data.display());
    } else if is_new {
        // An older one stays as it was, so that its date tells how old it is.
        let json = serde_json::to_string_pretty(&snapshot)? + "\n";
        replace_file(&options.out, DATA_FILE, json.as_bytes())?;
    }
    for Drawn { file, gif, .. } in &drawn {
        replace_file(&options.out, file, gif)?;
    }

    Ok(report(&notes, &snapshot, &drawn))
}

/// The snapshot of an earlier run, to play when `login` could not be read, and what to say of it.
/// Without one of the same account that can be read, or when the mistake is the person's to correct, it
/// is the error.
fn last_read(
    out: &Path,
    login: &str,
    error: CollectError,
) -> Result<(Snapshot, Note), CollectError> {
    if let CollectError::AccountNotFound(_) | CollectError::ProjectNotFound(_) = error {
        return Err(error);
    }
    let path = out.join(DATA_FILE);
    if !path.exists() {
        return Err(error);
    }
    match playable(&path, login) {
        Ok((last, age)) => {
            let note = not_read(&error, &last.collected, age);
            Ok((last, note))
        }
        Err(problem) => {
            eprintln!("{problem}; it cannot be played instead");
            Err(error)
        }
    }
}

/// The snapshot in a file and its age in days, if it is of `login`, or else why it cannot be played.
fn playable(path: &Path, login: &str) -> Result<(Snapshot, i64), String> {
    let last = read_json::<Snapshot>(path)?;
    let path = path.display();
    if !last.login.eq_ignore_ascii_case(login) {
        return Err(format!("{path}: it is of {:?}, not of {login}", last.login));
    }
    let age = last.age();
    let age = age.ok_or_else(|| format!("{path}: collected, {:?}, is no date", last.collected))?;
    Ok((last, age))
}

/// Says that the game is of a profile read `age` days ago.
fn not_read(error: &CollectError, collected: &str, age: i64) -> Note {
    let is_old = age > OLD;
    let since = if is_old {
        format!(", more than {OLD} days ago")
    } else {
        String::new()
    };
    // What gh says may take more lines than one.
    let error = error.to_string().replace(['\r', '\n'], " ");
    let text = format!(
        "GitHub could not be read, so this game shows the profile as it was on {collected}{since}: \
         {error}"
    );
    Note { text, is_old }
}

/// Says that a project the configuration names is gone.
fn left_out(name: &str) -> Note {
    let text = format!(
        "{name} is no longer a public project on GitHub, so it is left out; take it out of projects \
         in the configuration"
    );
    Note {
        text,
        is_old: false,
    }
}

/// A picture: its file, the screens in it, how long they last and the GIF.
struct Drawn<'a> {
    file: &'a str,
    names: Vec<String>,
    seconds: usize,
    gif: Vec<u8>,
}

/// The notes, the projects with their places and the pictures, as Markdown. A picture names its
/// screens as one asks for them, and the table says whose places they are. The Action looks for the
/// lines of the notes and of the pictures.
fn report(notes: &[Note], snapshot: &Snapshot, drawn: &[Drawn]) -> String {
    let mut report = String::new();
    for Note { text, is_old } in notes {
        let kind = if *is_old { "CAUTION" } else { "WARNING" };
        report += &format!("> [!{kind}]\n> {text}\n\n");
    }
    report += "| Project | Stars | Issues | Place |\n| --- | --- | --- | --- |\n";
    for repo in &snapshot.repos {
        let (name, place) = (&repo.name, &snapshot.places[&repo.name]);
        let (stars, issues) = (repo.stars, repo.issues);
        // Without the backticks Markdown would make a name like `__init__` bold.
        report += &format!("| `{name}` | {stars} | {issues} | {place} |\n");
    }
    for picture in drawn {
        let (file, names, seconds) = (picture.file, picture.names.join(", "), picture.seconds);
        let size = picture.gif.len().div_ceil(1000);
        report += &format!("\n- `{file}`: {names}; {seconds} s, {size} KB");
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
        config = config.only(name, &library)?;
    }
    Ok((library, config))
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

/// What an earlier run of `login` left under a key of the file; nothing when there was no such run. Each
/// part is read by itself, so that damage to one does not cost the others.
fn kept_part<T: DeserializeOwned>(out: &Path, login: &str, key: &str) -> Result<Option<T>, String> {
    #[derive(Deserialize)]
    struct Kept {
        login: String,
        #[serde(flatten)]
        parts: BTreeMap<String, Value>,
    }

    let path = out.join(DATA_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let mut kept = read_json::<Kept>(&path)?;
    let part = kept.parts.remove(key);
    let part = part.filter(|_| kept.login.eq_ignore_ascii_case(login));
    let part = serde_json::from_value(part.unwrap_or_default());
    part.map_err(|error| format!("{}, {key}: it cannot be used, {error}", path.display()))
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
    use crate::scratch::{scratch, write};
    use serde_json::json;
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

    /// The example, with other values for these keys.
    fn example(changes: Value) -> Snapshot {
        let mut snapshot = serde_json::to_value(Snapshot::example()).unwrap();
        for (key, value) in changes.as_object().unwrap() {
            snapshot[key] = value.clone();
        }
        serde_json::from_value(snapshot).unwrap()
    }

    /// Reads the example as if it were on GitHub, with recent commits to all the projects known.
    fn reader(
        login: &str,
        _: &[String],
        known: &BTreeMap<String, String>,
    ) -> Result<(Snapshot, Changes), CollectError> {
        let changes = Changes {
            kept: known.keys().cloned().collect(),
            ..Changes::default()
        };
        Ok((example(json!({ "login": login })), changes))
    }

    fn no_reader(
        login: &str,
        _: &[String],
        _: &BTreeMap<String, String>,
    ) -> Result<(Snapshot, Changes), CollectError> {
        panic!("{login} is read")
    }

    /// A GitHub that does not answer.
    fn down(
        login: &str,
        _: &[String],
        _: &BTreeMap<String, String>,
    ) -> Result<(Snapshot, Changes), CollectError> {
        Err(CollectError::GhFailed {
            about: login.to_owned(),
            message: "HTTP 502\n::error::no".to_owned(),
        })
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
    fn without_github_the_game_goes_on_from_the_last_snapshot() {
        let out = scratch("without-github");
        // A day to come, as the clock may be wrong: it is not old.
        let last = example(json!({ "login": "Someone", "collected": "9999-12-31" }));
        let before = serde_json::to_string(&last).unwrap();
        write(&out, DATA_FILE, &before);
        let place = |turn| options(&format!("someone --screen place --turn {turn}"), &out);
        let reports = [0, 1].map(|turn| run(&place(turn), down).unwrap());
        for report in &reports {
            let said = "> [!WARNING]\n> GitHub could not be read, so this game shows the profile as \
                        it was on 9999-12-31: gh api failed while reading someone: HTTP 502 \
                        ::error::no\n\n| Project |";
            assert!(report.starts_with(said), "{report}");
            assert!(report.contains("\n- `dungeon.gif`: places/"), "{report}");
        }
        // It is the game of this turn, not the last one again.
        assert_ne!(reports[0].lines().last(), reports[1].lines().last());
        // The date still tells how old it is.
        let written = files(&out);
        assert_eq!(written[OsStr::new(DATA_FILE)], before.as_bytes());
        assert_eq!(written.len(), 2);

        let last = example(json!({ "login": "someone", "collected": "2026-01-01" }));
        write(&out, DATA_FILE, serde_json::to_string(&last).unwrap());
        let report = run(&place(0), down).unwrap();
        assert!(report.starts_with("> [!CAUTION]\n> GitHub"), "{report}");
        // Once it answers again there is nothing to say.
        let report = run(&place(0), reader).unwrap();
        assert!(report.starts_with("| Project |"), "{report}");
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_snapshot_is_old_after_seven_days() {
        let note = |age| not_read(&CollectError::GhMissing, "2026-12-20", age);
        assert_eq!(
            [-1, 0, 7, 8].map(|age| note(age).is_old),
            [false, false, false, true]
        );
        assert!(
            note(8)
                .text
                .contains("on 2026-12-20, more than 7 days ago: gh not found")
        );
    }

    #[test]
    fn without_github_only_a_snapshot_of_the_same_account_is_played() {
        let out = scratch("not-played");
        let someone = |changes: Value| {
            let mut last = serde_json::to_value(example(json!({ "login": "someone" }))).unwrap();
            for (key, value) in changes.as_object().unwrap() {
                last[key] = value.clone();
            }
            last.to_string()
        };
        let title = options("someone --screen title", &out);
        let gone: Reader = |login, _, _| Err(CollectError::AccountNotFound(login.to_owned()));
        let typing: Reader = |_, _, _| Err(CollectError::ProjectNotFound("a/b".to_owned()));
        for (last, why) in [
            ("{ \"login\": ".to_owned(), "it is no snapshot"),
            (
                someone(json!({ "login": "another" })),
                "it is of \"another\", not of someone",
            ),
            (someone(json!({ "days": "many" })), "it is no snapshot"),
            (
                someone(json!({ "collected": "lately" })),
                "collected, \"lately\", is no date",
            ),
        ] {
            write(&out, "wrong.json", last);
            let path = out.join("wrong.json");
            let problem = playable(&path, "someone").unwrap_err();
            let start = format!("{}: {why}", path.display());
            assert!(problem.starts_with(&start), "{problem}");
        }
        for (last, read, cause) in [
            (None, down as Reader, "HTTP 502"),
            (Some("{ \"login\": ".to_owned()), down, "HTTP 502"),
            (
                Some(someone(json!({ "login": "another" }))),
                down,
                "HTTP 502",
            ),
            (Some(someone(json!({ "days": "many" }))), down, "HTTP 502"),
            (
                Some(someone(json!({ "collected": "lately" }))),
                down,
                "HTTP 502",
            ),
            // These two are the person's to correct.
            (Some(someone(json!({}))), gone, "no user named someone"),
            (Some(someone(json!({}))), typing, "no public project named"),
        ] {
            if let Some(last) = last {
                write(&out, DATA_FILE, last);
            }
            let before = files(&out);
            let error = run(&title, read).unwrap_err().to_string();
            assert!(error.contains(cause), "{error}");
            assert!(files(&out) == before, "{cause}");
        }
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_project_that_is_gone_is_told_and_its_place_stays_known() {
        let out = scratch("gone");
        let old = example(json!({ "places": { "a/ghost": "tower" } }));
        write(&out, DATA_FILE, serde_json::to_string(&old).unwrap());
        write(&out, "my.toml", "projects = [\"A/Ghost\", \"auto\"]");
        let options = || Options {
            config: Some(out.join("my.toml")),
            ..options("someone --screen title", &out)
        };
        // It must be known at every run, not only at the first one without it.
        let without: Reader = |login, projects, known| {
            assert!(known.contains_key("a/ghost"));
            let (snapshot, _) = reader(login, projects, known)?;
            let gone = vec!["a/ghost".to_owned()];
            let changes = Changes {
                gone,
                ..Changes::default()
            };
            Ok((snapshot, changes))
        };
        for _ in 0..2 {
            let report = run(&options(), without).unwrap();
            let said = "> [!WARNING]\n> a/ghost is no longer a public project on GitHub";
            assert!(report.starts_with(said), "{report}");
        }
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_project_is_remembered_by_the_name_the_configuration_has() {
        let out = scratch("old-name");
        // GitHub answers with another name, or the project is one too many to be shown.
        write(&out, "my.toml", "projects = [\"a/old-name\", \"auto\"]");
        let config = Some(out.join("my.toml"));
        let options = Options {
            config,
            ..options("someone --screen title", &out)
        };
        run(&options, reader).unwrap();
        assert_eq!(places(&out)["a/old-name"], "");
        assert_eq!(places(&out).len(), 7);
        let gone: Reader = |login, projects, known| {
            assert!(known.contains_key("a/old-name"));
            reader(login, projects, known)
        };
        run(&options, gone).unwrap();
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn places_are_kept_from_a_snapshot_of_another_shape() {
        let out = scratch("another-shape");
        let mut old = serde_json::to_value(Snapshot::example()).unwrap();
        let repo = Snapshot::example().repos[0].name.clone();
        old["places"] = json!({ &repo: "tower" });
        old.as_object_mut().unwrap().remove("merged_week").unwrap();
        write(&out, DATA_FILE, old.to_string());
        run(&options("someone --screen title", &out), reader).unwrap();
        assert_eq!(places(&out)[&repo], "tower");
        fs::remove_dir_all(&out).unwrap();
    }

    /// `progress` in the file of an earlier run, as a run writes it.
    fn progress(out: &Path) -> Value {
        let text = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["progress"].clone()
    }

    /// The example of `someone` as an earlier run left it, with 1000 floors, more than a year has.
    fn left() -> Value {
        let mut last = example(json!({ "login": "Someone", "places": { "a/b": "tower" } }));
        last.advance();
        let mut last = serde_json::to_value(last).unwrap();
        last["progress"]["floor"] = json!(1000);
        last
    }

    #[test]
    fn progress_goes_on_for_the_same_account_alone() {
        let out = scratch("progress");
        let title = |login: &str| options(&format!("{login} --screen title"), &out);
        run(&title("someone"), reader).unwrap();
        let fresh = progress(&out);
        assert_eq!(fresh["floor"], 40);

        write(&out, DATA_FILE, left().to_string());
        // A second run in the same day, and one without the network, change nothing.
        for (again, read) in [
            (title("someone"), reader as Reader),
            (title("someone"), reader),
            (options("--screen title", &out), no_reader),
        ] {
            run(&again, read).unwrap();
            assert_eq!(progress(&out), left()["progress"]);
        }
        run(&title("another"), reader).unwrap();
        assert_eq!(progress(&out), fresh);
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn damaged_progress_does_not_cost_the_places_nor_the_reverse() {
        let out = scratch("damaged-progress");
        let title = options("someone --screen title", &out);
        let mut last = left();
        last["progress"]["closed"] = json!("many");
        write(&out, DATA_FILE, last.to_string());
        let warning = kept_part::<git_dungeon::Progress>(&out, "someone", "progress").unwrap_err();
        assert!(warning.contains("progress: it cannot be used"), "{warning}");
        for (line, read) in [
            ("--screen title", no_reader as Reader),
            ("someone --screen title", reader),
        ] {
            write(&out, DATA_FILE, last.to_string());
            run(&options(line, &out), read).unwrap();
            assert_eq!(places(&out)["a/b"], "tower");
            assert_eq!(progress(&out)["floor"], 40, "{line}");
        }

        let mut last = left();
        last["places"] = json!("many");
        write(&out, DATA_FILE, last.to_string());
        run(&title, reader).unwrap();
        assert!(!places(&out).contains_key("a/b"));
        assert_eq!(progress(&out)["floor"], 1000);
        fs::remove_dir_all(&out).unwrap();
    }

    /// `seen` in the file of an earlier run, as a run writes it.
    fn seen(out: &Path) -> Value {
        let text = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["seen"].clone()
    }

    /// The example a day later, with a star more for its first project.
    fn later(
        login: &str,
        _: &[String],
        _: &BTreeMap<String, String>,
    ) -> Result<(Snapshot, Changes), CollectError> {
        let mut next = example(json!({ "login": login, "collected": "2026-12-31" }));
        next.repos[0].stars += 1;
        Ok((next, Changes::default()))
    }

    #[test]
    fn what_to_compare_with_moves_on_with_the_day_alone() {
        let out = scratch("seen");
        write(&out, "my.toml", "show = [\"room\"]");
        let room = |login: &str| Options {
            config: Some(out.join("my.toml")),
            ..options(login, &out)
        };
        run(&room("someone"), reader).unwrap();
        let first = seen(&out);
        assert_eq!(first["before"], Value::Null);
        let lantern = "octo-hero/lantern";
        assert_eq!(first["after"]["projects"][lantern]["stars"], 342);
        assert_eq!(first["after"]["projects"].as_object().unwrap().len(), 1);

        run(&room("someone"), later).unwrap();
        let second = seen(&out);
        assert_eq!(second["before"], first["after"]);
        assert_eq!(second["after"]["projects"][lantern]["stars"], 343);
        let written = files(&out);
        for (login, read) in [("someone", later as Reader), ("--turn 0", no_reader)] {
            run(&room(login), read).unwrap();
            assert!(files(&out) == written, "{login}");
        }
        // Neither the news nor what they compare with are of a game without GitHub.
        let title = |login: &str| options(&format!("{login} --screen title"), &out);
        run(&title("someone"), down).unwrap();
        assert_eq!(seen(&out), second);

        let whole: Value = serde_json::from_slice(&written[OsStr::new(DATA_FILE)]).unwrap();
        let mut damaged = whole.clone();
        damaged["seen"]["before"]["level"] = json!("high");
        damaged["progress"]["floor"] = json!(1000);
        for (login, floor) in [("someone", 1000), ("--turn 0", 1000), ("another", 40)] {
            write(&out, DATA_FILE, damaged.to_string());
            let read = if login == "--turn 0" {
                no_reader
            } else {
                later
            };
            run(&title(login), read).unwrap();
            assert_eq!(seen(&out)["before"], Value::Null, "{login}");
            assert_eq!(seen(&out)["day"], "2026-12-31", "{login}");
            assert_eq!(progress(&out)["floor"], floor, "{login}");
            assert_eq!(json!(places(&out)), whole["places"], "{login}");
        }
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_project_is_new_when_no_earlier_run_found_it() {
        let out = scratch("new-project");
        write(
            &out,
            "my.toml",
            "projects = [\"octo-hero/lantern\", \"auto\"]",
        );
        let options = || Options {
            config: Some(out.join("my.toml")),
            ..options("someone --screen title", &out)
        };
        run(&options(), reader).unwrap();
        let all = places(&out);
        // As if that were the run of the day before.
        let first = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        let last = |places: Value| {
            let mut last: Value = serde_json::from_str(&first).unwrap();
            last["seen"]["day"] = json!("2026-12-29");
            last["places"] = places;
            write(&out, DATA_FILE, last.to_string());
        };
        let new = |places: Value| {
            last(places);
            run(&options(), reader).unwrap();
            seen(&out)["before"]["new"].clone()
        };
        assert_eq!(new(json!(all)), json!([]));
        let mut others = all.clone();
        others.remove("octo-hero/lantern").unwrap();
        // Also one that the configuration names.
        assert_eq!(new(json!(others)), json!(["octo-hero/lantern"]));
        // One known by its name alone, as it was one too many to be shown.
        let mut waiting = all.clone();
        waiting.insert("octo-hero/lantern".to_owned(), String::new());
        assert_eq!(new(json!(waiting)), json!(["octo-hero/lantern"]));
        assert_eq!(new(json!("many")), json!([]));
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_renamed_project_gets_its_place_back_even_if_github_says_so_late() {
        let out = scratch("renamed");
        let projects = "projects = [\"Octo-Hero/Lamp\", \"auto\"]";
        write(&out, "my.toml", projects);
        let options = |line: &str| Options {
            config: Some(out.join("my.toml")),
            // Without languages there is nothing to draw, which is quick.
            ..options(&format!("{line} --screen spells"), &out)
        };
        let lantern = || "octo-hero/lantern".to_owned();
        let kept = |key: &str| {
            let text = fs::read_to_string(out.join(DATA_FILE)).unwrap();
            serde_json::from_str::<Value>(&text).unwrap()[key].clone()
        };
        let still: Reader = |login, projects, known| {
            let next = json!({ "login": login, "collected": "2026-12-31", "languages": [] });
            // It has no place that it could not lose, though it is known.
            assert!(known.get("octo-hero/lantern").is_none_or(String::is_empty));
            assert!(known.contains_key("octo-hero/lamp"), "{projects:?}");
            let unsure = BTreeSet::from(["octo-hero/lantern".to_owned()]);
            // The question about this one had no answer.
            let kept = BTreeSet::from(["octo-hero/lamp".to_owned()]);
            let changes = Changes {
                unsure,
                kept,
                ..Changes::default()
            };
            Ok((example(next), changes))
        };
        let at_last: Reader = |login, projects, known| {
            assert!(known.contains_key("Octo-Hero/Lamp"), "{projects:?}");
            let next = json!({ "login": login, "collected": "2026-12-31", "languages": [] });
            let pair = |old: &str| (old.to_owned(), "octo-hero/lantern".to_owned());
            let moved = vec![pair("octo-hero/lamp"), pair("Octo-Hero/Lamp")];
            let changes = Changes {
                moved,
                ..Changes::default()
            };
            Ok((example(next), changes))
        };
        let first = |late: &[(&str, Reader)]| {
            let mut last = example(json!({ "login": "someone", "languages": [] }));
            let rest = last.repos[1..].iter().map(|repo| repo.name.as_str());
            let rest = rest.chain(["Octo-Hero/Lamp"]);
            last.places = rest
                .map(|name| (name.to_owned(), "tower".to_owned()))
                .collect();
            last.places
                .insert("Octo-Hero/Lamp".to_owned(), String::new());
            last.places
                .insert("octo-hero/lamp".to_owned(), "ruins".to_owned());
            write(&out, DATA_FILE, serde_json::to_string(&last).unwrap());
            for (line, read) in late {
                run(&options(line), *read).unwrap();
                // A place it had for a day is not the one it had.
                assert_eq!(kept("unsure"), json!([lantern()]), "{line}");
                assert!(places(&out).contains_key("octo-hero/lamp"));
                assert_ne!(places(&out)[&lantern()], "ruins");
            }
            run(&options("someone"), at_last).unwrap();
            assert_eq!(kept("unsure"), Value::Null);
            assert_eq!(places(&out)[&lantern()], "ruins");
            // The old name is never asked about again, and the configuration keeps its own.
            assert!(!places(&out).contains_key("octo-hero/lamp"));
            assert_eq!(places(&out)["Octo-Hero/Lamp"], "");
        };
        first(&[]);
        first(&[
            ("someone", still),
            ("--turn 0", no_reader),
            ("someone", still),
        ]);
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_project_that_may_be_private_leaves_the_file() {
        let out = scratch("forgotten");
        write(&out, "my.toml", "projects = [\"Me/Named\", \"auto\"]");
        let options = |line: &str| Options {
            config: Some(out.join("my.toml")),
            // Without languages there is nothing to draw, which is quick.
            ..options(&format!("{line} --screen spells"), &out)
        };
        let owned = |name: &str| name.to_owned();
        let shown = Snapshot::example().repos;
        let shown: Vec<&str> = shown.iter().map(|repo| repo.name.as_str()).collect();
        let others = [
            "me/busy",
            "me/doubtful",
            "me/named",
            "me/old",
            "me/private",
            "me/private-doubtful",
        ];
        let all = shown.iter().chain(&others);
        let all: BTreeMap<_, _> = all.map(|name| (owned(name), owned("tower"))).collect();
        let last = json!({
            "login": "someone",
            "languages": [],
            "places": all,
            "unsure": ["me/doubtful", "me/private-doubtful"],
        });
        write(
            &out,
            DATA_FILE,
            serde_json::to_string(&example(last)).unwrap(),
        );
        let before = files(&out);
        let reading: Reader = |login, _, _| {
            let owned = |name: &str| name.to_owned();
            let changes = Changes {
                moved: vec![(owned("me/old"), owned("me/new"))],
                kept: ["me/busy", "me/doubtful", "me/new"].map(owned).into(),
                ..Changes::default()
            };
            let read = json!({ "login": login, "languages": [] });
            Ok((example(read), changes))
        };
        // Without GitHub nothing is forgotten.
        run(&options("someone"), down).unwrap();
        assert!(files(&out) == before);

        run(&options("someone"), reading).unwrap();
        let text = fs::read_to_string(out.join(DATA_FILE)).unwrap();
        assert!(!text.contains("private"), "{text}");
        let kept = ["me/busy", "me/doubtful", "me/named", "me/new"];
        let expected = shown.iter().chain(&kept);
        let mut expected: BTreeMap<_, _> =
            expected.map(|name| (owned(name), owned("tower"))).collect();
        expected.insert(owned("Me/Named"), String::new());
        assert_eq!(places(&out), expected);
        // Nor when it is drawn again.
        run(&options("--turn 1"), no_reader).unwrap();
        assert_eq!(places(&out), expected);
        fs::remove_dir_all(&out).unwrap();
    }

    #[test]
    fn a_file_of_an_older_version_is_read_and_played() {
        let out = scratch("older-version");
        // 0.1.0 wrote no progress.
        let mut old = left();
        old.as_object_mut().unwrap().remove("progress").unwrap();
        let old = old.to_string();
        write(&out, DATA_FILE, &old);
        run(&options("someone --screen party", &out), down).unwrap();
        // It is still the last reading, as it was.
        assert_eq!(files(&out)[OsStr::new(DATA_FILE)], old.as_bytes());
        for (line, read) in [
            ("someone --screen party", reader as Reader),
            ("--screen party", no_reader),
        ] {
            write(&out, DATA_FILE, &old);
            run(&options(line, &out), read).unwrap();
            assert_eq!(progress(&out)["floor"], 40, "{line:?}");
            assert_eq!(places(&out)["a/b"], "tower");
        }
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
        let old = example(json!({ "stars": 1, "places": kept }));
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
        let nobody: Reader = |login, _, _| Err(CollectError::AccountNotFound(login.to_owned()));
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
        let snapshot = example(json!({ "agents": [] }));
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
