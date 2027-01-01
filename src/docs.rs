//! The files and the commands that the README and the guides show, tried as the program would.
//! After `toml`, where GitHub does not show it, each block says which file it is, as in
//! `places/harbour.toml`, or which shipped one it is a `part of`. One in no folder is a configuration.

use super::*;
use crate::scratch::{scratch, write};
use toml::{Table, Value};

const PAGES: [&str; 4] = [
    "README.md",
    "docs/configuration.md",
    "docs/add-a-place.md",
    "docs/screen-files.md",
];

fn root(path: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The TOML blocks of a page: what each says after `toml`, and its text.
fn blocks(page: &str) -> Vec<(&str, &str)> {
    let after = page.split("```toml").skip(1);
    let block = after.map(|rest| rest.split("```").next().unwrap());
    let parts = block.map(|block| block.split_once('\n').unwrap());
    parts.map(|(about, text)| (about.trim(), text)).collect()
}

/// The commands of a page, wherever it shows code: between two backticks, or in a block.
fn commands(page: &str) -> Vec<Vec<OsString>> {
    let code = page.split('`').skip(1).step_by(2);
    let lines = code.flat_map(str::lines);
    let ours = lines.filter_map(|line| line.strip_prefix("git-dungeon "));
    ours.map(|args| args.split_whitespace().map(OsString::from).collect())
        .collect()
}

/// Writes what `part` says over the same keys of `file`.
fn merge(file: &mut Table, part: Table) {
    for (key, value) in part {
        match (file.get_mut(&key), value) {
            (Some(Value::Table(file)), Value::Table(part)) => merge(file, part),
            (_, value) => {
                file.insert(key, value);
            }
        }
    }
}

#[test]
fn the_guide_and_the_readme_show_files_that_work() {
    let dir = scratch("shown");
    let screens = dir.join(SCREENS_DIR);
    fs::create_dir_all(&screens).unwrap();
    write(&dir, CONFIG_FILE, "");
    // Run in `dir`, where a file that a command names must be one that the pages show.
    let works = |options: Options, what: &str| {
        let own = Options {
            config: Some(dir.join(options.config.unwrap_or(CONFIG_FILE.into()))),
            screens: Some(dir.join(options.screens.unwrap_or(SCREENS_DIR.into()))),
            ..options
        };
        load(&own).unwrap_or_else(|problems| panic!("{what}\n{problems}"));
    };
    let plain = || parse(&["--output-dir", "out"].map(OsString::from)).unwrap();
    for name in PAGES {
        let page = root(name);
        let (blocks, commands) = (blocks(&page), commands(&page));
        let is_only_shown = name == "README.md";
        assert!(
            !blocks.is_empty() && (is_only_shown || !commands.is_empty()),
            "{name}"
        );
        // In the order of the page, as a reader who tries them all would write them.
        for (about, text) in blocks {
            let what = format!("{name}, toml {about}:\n{text}");
            assert!(about.ends_with(".toml"), "{what}is of no file");
            if !about.contains('/') {
                write(&dir, about, text);
                let config = Some(about.into());
                works(Options { config, ..plain() }, &what);
            } else if let Some(file) = about.strip_prefix("part of ") {
                let mut whole: Table = root(&format!("assets/{file}")).parse().unwrap();
                merge(&mut whole, text.parse().expect(&what));
                write(&screens, file, toml::to_string(&whole).unwrap());
                works(plain(), &what);
                fs::remove_file(screens.join(file)).unwrap();
            } else {
                write(&screens, about, text);
                works(plain(), &what);
            }
        }
        for args in commands {
            let what = format!("{name}, git-dungeon {args:?}");
            works(parse(&args).expect(&what), &what);
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_sheets_of_colours_and_characters_are_read() {
    let sheets = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/sheets");
    let library = Library::load(Some(&sheets)).unwrap();
    for sheet in ["places/colours", "places/font"] {
        Config::default().only(sheet, &library).unwrap();
    }
}

#[test]
fn the_workflow_in_the_readme_is_the_example() {
    let example = root("examples/profile-workflow.yml");
    assert!(root("README.md").contains(&format!("\n```yaml\n{example}```\n")));
}

#[test]
fn the_map_in_the_readme_is_the_one_of_the_tower() {
    let tower: Table = root("assets/places/tower.toml").parse().unwrap();
    let map = tower["map"].as_str().unwrap().replace('&', "&amp;");
    assert!(root("README.md").contains(&format!("<pre>\n{map}</pre>")));
}
