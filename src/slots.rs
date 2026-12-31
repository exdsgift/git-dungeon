//! The slots of a screen file, such as `{repo.name}`, that the data fill.

use crate::data::{Repo, Snapshot};
use crate::grid::letters;
use crate::palette::Ink;
use crate::screen::{Kind, Of, Tint};

/// The ranks of an agent: the level each begins at, and its ink.
const RANKS: [(u32, Ink); 4] = [
    (0, Ink::ASH),
    (5, Ink::WOOD),
    (10, Ink::ICE),
    (15, Ink::GOLD),
];

/// An agent, as a screen shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pal {
    /// Its id in the data.
    pub id: &'static str,
    pub name: String,
    pub glyph: char,
    pub ink: Ink,
    pub hearts: u8,
    /// The pull requests it helped to merge.
    pub merged: u32,
}

/// A language, as a screen shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tongue {
    pub name: String,
    pub glyph: char,
    pub ink: Ink,
    pub percent: u32,
}

/// What the slots of one screen stand for at one moment.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    pub snapshot: &'a Snapshot,
    pub level: u32,
    pub repo: Option<&'a Repo>,
    pub agent: Option<&'a Pal>,
    pub language: Option<&'a Tongue>,
    /// The page shown, counted from 1, and how many there are.
    pub page: (usize, usize),
}

impl Scope<'_> {
    /// `text` with its slots filled. One that has nothing to say leaves no trace.
    pub fn fill(&self, text: &str) -> String {
        swap(text, |slot| self.value(slot).unwrap_or_default())
    }

    /// `text` with its slots filled, in `width` cells at most. When that is too few the names in it
    /// are cut, the longest first, and only without room for any of them the end is.
    pub fn fill_within(&self, text: &str, width: usize) -> String {
        let fits = |filled: &String| letters(filled).count() <= width;
        let whole = self.fill(text);
        if fits(&whole) {
            return whole;
        }
        let named = |most: usize| {
            swap(text, |slot| {
                let value = self.value(slot).unwrap_or_default();
                if is_name(slot) {
                    cut(&value, most)
                } else {
                    value
                }
            })
        };
        let named = (1..=width).rev().map(named).find(fits);
        named.unwrap_or_else(|| cut(&whole, width))
    }

    pub fn tint(&self, tint: &Tint) -> Ink {
        let ink = match tint {
            Tint::Ink(ink) => Some(*ink),
            Tint::Slot(slot) if slot == "agent.ink" => self.agent.map(|agent| agent.ink),
            Tint::Slot(slot) if slot == "agent.rank.ink" => self.rank().map(|rank| RANKS[rank].1),
            Tint::Slot(slot) if slot == "language.ink" => self.language.map(|spoken| spoken.ink),
            Tint::Slot(slot) => unreachable!("{slot} gives no ink"),
        };
        ink.unwrap_or(Ink::CREAM)
    }

    /// Whether all the numbers `text` takes from the data are zero. It takes at least one.
    pub fn is_zero(&self, text: &str) -> bool {
        let mut numbers = Vec::new();
        swap(text, |slot| {
            if is_number(slot) {
                numbers.push(self.value(slot));
            }
            String::new()
        });
        !numbers.is_empty() && numbers.iter().all(|n| n.as_deref() == Some("0"))
    }

    /// The level of the agent.
    fn agent_level(&self) -> Option<u32> {
        Some(self.snapshot.come().agent(self.agent?.id))
    }

    /// The agent's rank, as a place in [`RANKS`].
    fn rank(&self) -> Option<usize> {
        let level = self.agent_level()?;
        RANKS.iter().rposition(|&(from, _)| level >= from)
    }

    fn value(&self, slot: &str) -> Option<String> {
        Some(match slot {
            "login" => self.snapshot.login.clone(),
            "level" => self.level.to_string(),
            "streak" => self.snapshot.come().streak.to_string(),
            "floor" => self.snapshot.come().floor.to_string(),
            "stars" => self.snapshot.stars.to_string(),
            "year" => self.snapshot.created.to_string(),
            // The owner would leave no room for the name.
            "repo.name" => self.repo?.name.rsplit('/').next()?.to_owned(),
            "repo.stars" => self.repo?.stars.to_string(),
            "repo.issues" => self.repo?.issues.to_string(),
            "repo.language" => self.repo?.language.clone()?,
            "agent.name" => self.agent?.name.clone(),
            "agent.glyph" => self.agent?.glyph.to_string(),
            "agent.level" => self.agent_level()?.to_string(),
            // Only the highest has more than its ink.
            "agent.rank.glyph" if self.rank()? == RANKS.len() - 1 => "★".to_owned(),
            "agent.hearts" => self.agent?.hearts.to_string(),
            "agent.merged" => self.agent?.merged.to_string(),
            "language.name" => self.language?.name.clone(),
            "language.glyph" => self.language?.glyph.to_string(),
            "language.percent" => self.language?.percent.to_string(),
            "page" => self.page.0.to_string(),
            "pages" => self.page.1.to_string(),
            _ => return None,
        })
    }
}

/// The slots that mean something in a file of this kind. Those that end in `.ink` stand for an
/// ink and those in `.glyph` for a glyph; the others are words and numbers.
pub fn allowed(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Title | Kind::Fight | Kind::Foe => {
            &["login", "level", "streak", "floor", "stars", "year"]
        }
        Kind::Place | Kind::Room => &[
            "login",
            "level",
            "streak",
            "floor",
            "stars",
            "year",
            "repo.name",
            "repo.stars",
            "repo.issues",
            "repo.language",
        ],
        Kind::List(Of::Agents) => &[
            "login",
            "level",
            "streak",
            "floor",
            "stars",
            "year",
            "agent.name",
            "agent.glyph",
            "agent.ink",
            "agent.level",
            "agent.rank.ink",
            "agent.rank.glyph",
            "agent.hearts",
            "agent.merged",
            "page",
            "pages",
        ],
        Kind::List(Of::Languages) => &[
            "login",
            "level",
            "streak",
            "floor",
            "stars",
            "year",
            "language.name",
            "language.glyph",
            "language.ink",
            "language.percent",
            "page",
            "pages",
        ],
    }
}

/// Whether a slot always stands for a number that a count can show; a year is not one.
pub fn is_number(slot: &str) -> bool {
    matches!(
        slot,
        "level"
            | "streak"
            | "floor"
            | "stars"
            | "repo.stars"
            | "repo.issues"
            | "agent.level"
            | "agent.hearts"
            | "agent.merged"
            | "language.percent"
            | "page"
            | "pages"
    )
}

/// Whether a slot stands for a name, which may be long.
fn is_name(slot: &str) -> bool {
    matches!(slot, "login" | "repo.language") || slot.ends_with(".name")
}

/// `text` with every `{slot}` exchanged for what `value` makes of its name.
pub fn swap(text: &str, mut value: impl FnMut(&str) -> String) -> String {
    let mut filled = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{')
        && let Some((slot, after)) = after.split_once('}')
    {
        filled += before;
        filled += &value(slot);
        rest = after;
    }
    filled + rest
}

/// `text` in at most `width` cells: a longer one ends in "…".
pub fn cut(text: &str, width: usize) -> String {
    if letters(text).count() <= width {
        return text.to_owned();
    }
    letters(text).take(width - 1).chain(['…']).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Usage;
    use crate::kinds::tests::{pals, profile};

    #[test]
    fn an_agent_rises_in_rank_at_the_levels_5_10_and_15() {
        let pal = &pals(1)[0];
        for (level, ink, glyph) in [
            (1, Ink::ASH, ""),
            (4, Ink::ASH, ""),
            (5, Ink::WOOD, ""),
            (9, Ink::WOOD, ""),
            (10, Ink::ICE, ""),
            (14, Ink::ICE, ""),
            (15, Ink::GOLD, "★"),
            (300, Ink::GOLD, "★"),
        ] {
            let mut snapshot = Snapshot::example();
            snapshot.agents = vec![Usage {
                agent: pal.id.to_owned(),
                pull_requests: level * level,
                merged: 0,
            }];
            let scope = Scope {
                agent: Some(pal),
                ..profile(&snapshot)
            };
            assert_eq!(scope.fill("{agent.level}"), level.to_string());
            let shown = scope.tint(&Tint::Slot("agent.rank.ink".to_owned()));
            assert_eq!(shown, ink, "{level}");
            assert_eq!(scope.fill("{agent.rank.glyph}"), glyph, "{level}");
        }
    }

    #[test]
    fn slots_take_their_words_from_the_data() {
        let snapshot = Snapshot::example();
        let pal = Pal {
            id: "codex",
            name: "Codex".to_owned(),
            glyph: '⩌',
            ink: Ink::ICE,
            hearts: 4,
            merged: 60,
        };
        let tongue = Tongue {
            name: "C#".to_owned(),
            glyph: '♦',
            ink: Ink::VIOLET,
            percent: 7,
        };
        let scope = Scope {
            snapshot: &snapshot,
            level: 19,
            repo: Some(&snapshot.repos[2]),
            agent: Some(&pal),
            language: Some(&tongue),
            page: (1, 3),
        };
        for (text, filled) in [
            (" {login} ", " octo-hero "),
            ("Ŀ{level} {stars} {year}", "Ŀ19 421 2019"),
            // The example has 276 active days without a long rest, and 74 pull requests of Codex.
            ("{streak} {floor} {agent.level}", "276 40 8"),
            ("{repo.name} {repo.stars} {repo.issues}", "atlas 11000 9"),
            ("{agent.glyph}{agent.name}", "⩌Codex"),
            ("♡{agent.hearts} †{agent.merged}", "♡4 †60"),
            (
                "{language.glyph} {language.name} {language.percent}%",
                "♦ C# 7%",
            ),
            ("{page}/{pages}", "1/3"),
            ("no slot", "no slot"),
        ] {
            assert_eq!(scope.fill(text), filled);
        }
        assert_eq!(scope.tint(&Tint::Ink(Ink::ASH)), Ink::ASH);
        assert_eq!(scope.tint(&Tint::Slot("agent.ink".to_owned())), Ink::ICE);
        assert_eq!(
            scope.tint(&Tint::Slot("language.ink".to_owned())),
            Ink::VIOLET
        );

        // Every slot a file may use is one that gets filled.
        for kind in [
            Kind::Room,
            Kind::List(Of::Agents),
            Kind::List(Of::Languages),
        ] {
            for &slot in allowed(kind) {
                if slot.ends_with(".ink") {
                    scope.tint(&Tint::Slot(slot.to_owned()));
                } else if slot != "agent.rank.glyph" {
                    assert_ne!(scope.fill(&format!("{{{slot}}}")), "", "{slot}");
                }
            }
        }
    }
}
