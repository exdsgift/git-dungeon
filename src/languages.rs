//! The languages of a profile as the screens show them: their icons, their short names and how much
//! of the code each one is.

use crate::config::{Config, Icon};
use crate::data::{Language, Snapshot};
use crate::palette::Ink;
use crate::slots::Tongue;

/// The icons of the common languages.
const ICONS: [(&str, char, Ink); 18] = [
    ("Python", '%', Ink::GREEN),
    ("JavaScript", '⟁', Ink::PINK),
    ("TypeScript", '♦', Ink::BLUE),
    ("Rust", '⊡', Ink::GOLD),
    ("Go", '⚉', Ink::ICE),
    ("C", '⊙', Ink::BLUE),
    ("C++", '⊔', Ink::ICE),
    ("C#", '♣', Ink::VIOLET),
    ("Java", '⚱', Ink::CREAM),
    ("Ruby", '♥', Ink::WINE),
    ("PHP", '⌂', Ink::VIOLET),
    ("Swift", '⸙', Ink::PINK),
    ("Kotlin", '◢', Ink::VIOLET),
    ("Shell", '>', Ink::GREEN),
    ("HTML", '<', Ink::GOLD),
    ("CSS", '#', Ink::BLUE),
    ("R", '♠', Ink::ICE),
    ("Zig", '🮕', Ink::GOLD),
];

const GENERIC: Icon = Icon {
    glyph: '✕',
    ink: Ink::KHAKI,
};

/// A language as the screen writes it, when it has a shorter name.
fn short(name: &str) -> &str {
    match name {
        "JavaScript" => "JS",
        "TypeScript" => "TS",
        _ => name,
    }
}

/// The four languages with most code among those not skipped, the largest first, each with its
/// part of all that is not skipped.
pub fn tongues(config: &Config, snapshot: &Snapshot) -> Vec<Tongue> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    // A person may write a language as the screen does.
    let named = |written: &str, name: &str| same(written, name) || same(written, short(name));
    let skipped = |name: &str| config.skip_languages.iter().any(|skip| named(skip, name));
    let mut kept: Vec<_> = snapshot
        .languages
        .iter()
        .filter(|l| !skipped(&l.name))
        .collect();
    kept.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    let total: u128 = kept.iter().map(|l| u128::from(l.bytes)).sum();
    let total = total.max(1);
    kept.truncate(4);

    let part = |bytes: u64| u128::from(bytes) * 100;
    let mut percents: Vec<_> = kept
        .iter()
        .map(|l| ((part(l.bytes) + total / 2) / total) as u32)
        .collect();
    // Halves rounded up can pass 100: what was rounded up by the least gives one back.
    while percents.iter().sum::<u32>() > 100 {
        let up = |&i: &usize| u128::from(percents[i]) * total > part(kept[i].bytes);
        let least = (0..kept.len()).rev().filter(up);
        let Some(least) = least.min_by_key(|&i| part(kept[i].bytes) % total) else {
            break;
        };
        percents[least] -= 1;
    }

    let tongue = |(language, percent): (&&Language, u32)| {
        let name = language.name.as_str();
        let written = |wanted: &str| config.languages.iter().find(|(own, _)| same(own, wanted));
        let own = written(name).or_else(|| written(short(name)));
        let shipped = ICONS.iter().find(|icon| same(icon.0, name));
        let shipped = shipped.map(|&(_, glyph, ink)| Icon { glyph, ink });
        let icon = own.map(|(_, &icon)| icon).or(shipped).unwrap_or(GENERIC);
        Tongue {
            name: short(name).to_owned(),
            glyph: icon.glyph,
            ink: icon.ink,
            percent,
        }
    };
    kept.iter().zip(percents).map(tongue).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::tests::{icon, load};
    use crate::font;

    fn speaking(languages: &[(&str, u64)]) -> Snapshot {
        let language = |&(name, bytes): &(&str, u64)| Language {
            name: name.to_owned(),
            bytes,
        };
        Snapshot {
            languages: languages.iter().map(language).collect(),
            ..Snapshot::example()
        }
    }

    fn shown(tongues: &[Tongue]) -> Vec<(&str, u32)> {
        tongues
            .iter()
            .map(|t| (t.name.as_str(), t.percent))
            .collect()
    }

    #[test]
    fn the_short_names_of_languages_work_in_the_file() {
        let text = "skip_languages = [\"ts\"]\n[languages]\nJS = { glyph = \"★\", ink = \"pink\" }";
        let config = load("short", text).unwrap();
        let found = tongues(&config, &speaking(&[("JavaScript", 1), ("TypeScript", 1)]));
        assert_eq!(shown(&found), [("JS", 100)]);
        assert_eq!(found[0].glyph, '★');
    }

    #[test]
    fn languages_leave_out_the_skipped_ones() {
        let mut config = Config {
            skip_languages: vec!["jupyter notebook".to_owned()],
            ..Config::default()
        };
        let snapshot = Snapshot::example();
        let found = tongues(&config, &snapshot);
        assert_eq!(
            shown(&found),
            [("Rust", 45), ("Python", 32), ("TS", 15), ("C#", 7)]
        );
        assert!(found.iter().map(|t| t.percent).sum::<u32>() <= 100);
        assert_eq!((found[0].glyph, found[0].ink), ('⊡', Ink::GOLD));

        config
            .languages
            .insert("rust".to_owned(), icon('★', Ink::PINK));
        let found = tongues(&config, &speaking(&[("Rust", 2), ("Nim", 1)]));
        assert_eq!((found[0].glyph, found[0].ink), ('★', Ink::PINK));
        assert_eq!((found[1].glyph, found[1].ink), ('✕', Ink::KHAKI));
    }

    #[test]
    fn notebooks_and_html_are_left_out_unless_the_file_says_otherwise() {
        let written = [("Jupyter Notebook", 6), ("HTML", 3), ("Rust", 1)];
        let said = |text: &str| {
            let config = load("skipped", text).unwrap();
            shown(&tongues(&config, &speaking(&written)))
                .iter()
                .map(|&(name, percent)| format!("{name} {percent}"))
                .collect::<Vec<_>>()
        };
        assert_eq!(said(""), ["Rust 100"]);
        let all = ["Jupyter Notebook 60", "HTML 30", "Rust 10"];
        assert_eq!(said("skip_languages = []"), all);
        // A list of one's own takes the place of the usual one.
        let own = ["Jupyter Notebook 67", "HTML 33"];
        assert_eq!(said("skip_languages = [\"Rust\"]"), own);
        assert_eq!(
            shown(&tongues(&Config::default(), &speaking(&written))),
            [("Rust", 100)]
        );
    }

    #[test]
    fn percentages_never_pass_a_hundred_and_small_ones_stay() {
        let config = Config::default();
        let halves = [("A", 51), ("B", 51), ("C", 49), ("D", 49)];
        let found = tongues(&config, &speaking(&halves));
        assert_eq!(shown(&found), [("A", 26), ("B", 26), ("C", 24), ("D", 24)]);
        assert_eq!(found.iter().map(|t| t.percent).sum::<u32>(), 100);
        let small = [("A", 1000), ("B", 1), ("C", 1)];
        assert_eq!(
            shown(&tongues(&config, &speaking(&small))),
            [("A", 100), ("B", 0), ("C", 0)]
        );
        assert_eq!(shown(&tongues(&config, &speaking(&[("A", 0)]))), [("A", 0)]);
        assert_eq!(tongues(&config, &speaking(&[])), []);
    }

    #[test]
    fn languages_keep_their_names_but_for_two() {
        let config = Config {
            skip_languages: Vec::new(),
            ..Config::default()
        };
        let found = tongues(
            &config,
            &speaking(&[("Jupyter Notebook", 3), ("JavaScript", 1)]),
        );
        assert_eq!(shown(&found), [("Jupyter Notebook", 75), ("JS", 25)]);
    }

    #[test]
    fn every_icon_is_in_the_font() {
        for (name, glyph, _) in ICONS {
            assert!(font::shape(glyph).is_some(), "{name}");
        }
        assert!(font::shape(GENERIC.glyph).is_some());
    }
}
