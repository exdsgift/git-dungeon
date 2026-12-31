//! The coding agents: their names and portraits, how each signs its work, and how often a person's
//! pull requests carry those signatures. An agent counts only where it signed: a pull request that
//! merely mentions Codex was not made with it.

use crate::data::Usage;
use crate::palette::Ink;
use crate::slots::Pal;
use std::cmp::Reverse;

/// Pull requests opened before this day are not read: none of the agents signed its work yet.
pub const SINCE: &str = "2023-01-01";
/// In a list of agents or projects, stands for the ones found on GitHub.
pub const AUTO: &str = "auto";

/// A coding agent this version can draw.
pub struct Agent {
    /// What it is called in lists and snapshots: lowercase, without spaces.
    pub id: &'static str,
    /// The name beside its portrait, where nine letters fit.
    pub name: &'static str,
    /// Its portrait. No two agents have the same glyph in the same ink.
    pub glyph: char,
    pub ink: Ink,
    /// Lowercase texts it leaves in a pull request's description or commit messages: the address
    /// of its co-author trailer, or the link it adds.
    signs: &'static [&'static str],
    /// The start of the names it gives its branches, or empty when it has no habit.
    branch: &'static str,
    /// The accounts it reviews pull requests from, lowercase.
    bots: &'static [&'static str],
}

/// Shortens the table below.
const fn agent(
    (id, name, glyph, ink): (&'static str, &'static str, char, Ink),
    signs: &'static [&'static str],
    branch: &'static str,
    bots: &'static [&'static str],
) -> Agent {
    Agent {
        id,
        name,
        glyph,
        ink,
        signs,
        branch,
        bots,
    }
}

/// Every agent. Those without a signature leave no trace that tells them apart, so they show only
/// when a list names them.
pub static AGENTS: [Agent; 27] = [
    agent(
        ("claude", "Claude", '⌤', Ink::GOLD),
        &[
            "noreply@anthropic.com",
            "generated with [claude code]",
            "claude.ai/code/session",
        ],
        "claude/",
        &["claude"],
    ),
    agent(
        ("codex", "Codex", '⩌', Ink::ICE),
        &[
            "<noreply@openai.com>",
            "<codex@openai.com>",
            "chatgpt.com/codex/tasks/",
        ],
        "codex/",
        &["chatgpt-codex-connector"],
    ),
    agent(
        ("copilot", "Copilot", '🕱', Ink::BLUE),
        &["+copilot@users.noreply.github.com", "<copilot@github.com>"],
        "copilot/",
        &[
            "copilot-pull-request-reviewer",
            "copilot-swe-agent",
            "copilot",
        ],
    ),
    agent(
        ("cursor", "Cursor", '⭦', Ink::KHAKI),
        &[
            "cursor <cursoragent@cursor.com>",
            "cursor agent <cursoragent@cursor.com>",
            "made with [cursor]",
        ],
        "cursor/",
        &["cursor"],
    ),
    agent(
        ("gemini", "Gemini", '♦', Ink::VIOLET),
        &[
            "gemini-code-assist[bot]@",
            "<gemini-code-assist@google.com>",
        ],
        "",
        &["gemini-code-assist", "gemini-cli"],
    ),
    agent(
        ("devin", "Devin", '☠', Ink::VIOLET),
        &["devin-ai-integration[bot]@", "app.devin.ai/sessions/"],
        "devin/",
        &["devin-ai-integration"],
    ),
    agent(
        ("jules", "Jules", '⋒', Ink::VIOLET),
        &["google-labs-jules[bot]@", "jules.google.com/task/"],
        "",
        &["google-labs-jules"],
    ),
    agent(
        ("opencode", "OpenCode", '⊙', Ink::WHITE),
        &["<noreply@opencode.ai>", "generated with [opencode]"],
        "opencode/",
        &["opencode-agent"],
    ),
    agent(
        ("amp", "Amp", '♫', Ink::WINE),
        &["<amp@ampcode.com>", "ampcode.com/threads/"],
        "",
        &[],
    ),
    agent(("cline", "Cline", '⚱', Ink::WHITE), &[], "", &[]),
    agent(
        ("roocode", "Roo Code", '♖', Ink::KHAKI),
        &["<roomote@roocode.com>"],
        "",
        &["roomote"],
    ),
    agent(
        ("kilocode", "Kilo Code", '⩀', Ink::CREAM),
        &[],
        "",
        &["kilo-code-bot"],
    ),
    agent(
        ("windsurf", "Windsurf", '≈', Ink::BLUE),
        &[],
        "",
        &["windsurf-bot"],
    ),
    agent(
        ("goose", "Goose", '♪', Ink::WHITE),
        &["<opensource@block.xyz>", "<noreply@goose.ai>"],
        "",
        &[],
    ),
    agent(
        ("aider", "Aider", '⛑', Ink::GREEN),
        &["<aider@aider.chat>"],
        "",
        &[],
    ),
    agent(
        ("kiro", "Kiro", '⚉', Ink::WHITE),
        &["kiro-agent@"],
        "",
        &["kiro-agent"],
    ),
    agent(
        ("junie", "Junie", '⸙', Ink::GREEN),
        &["<junie@jetbrains.com>"],
        "",
        &[],
    ),
    agent(
        ("openhands", "OpenHands", '☝', Ink::CREAM),
        &["<openhands@all-hands.dev>"],
        "",
        &["openhands-agent"],
    ),
    agent(
        ("qwen", "Qwen Code", '╳', Ink::VIOLET),
        &["<qwen-coder@alibabacloud.com>"],
        "",
        &[],
    ),
    agent(
        ("antigravity", "Antigrav", '↑', Ink::WHITE),
        &["co-authored-by: antigravity <"],
        "",
        &[],
    ),
    agent(
        ("droid", "Droid", '⊡', Ink::WOOD),
        &["factory-droid[bot]@"],
        "",
        &["factory-droid"],
    ),
    agent(
        ("replit", "Replit", '🮕', Ink::GOLD),
        &["replit-commit-author: agent", "<agent@replit.com>"],
        "",
        &[],
    ),
    agent(("trae", "Trae", '⟏', Ink::GREEN), &["traeagent@"], "", &[]),
    agent(
        ("grok", "Grok", '◉', Ink::CREAM),
        &["<noreply@x.ai>", "co-authored-by: grok build <"],
        "",
        &[],
    ),
    agent(
        ("mistral", "Mistral", '⫙', Ink::GOLD),
        &["<vibe@mistral.ai>"],
        "",
        &[],
    ),
    agent(
        ("kimi", "Kimi", '★', Ink::WHITE),
        &["<noreply@moonshot.ai>", "<noreply@moonshot.cn>"],
        "",
        &[],
    ),
    agent(
        ("pi", "Pi", '⊤', Ink::GREEN),
        &["<noreply@pi.dev>"],
        "",
        &[],
    ),
];

impl Agent {
    /// The agent a person means by `text`: its id or its name, in any case, with or without
    /// spaces, and with or without a closing "Code" or "CLI", as in `Claude Code`.
    pub fn find(text: &str) -> Option<&'static Agent> {
        let plain = |text: &str| -> String {
            let letters = text.chars().filter(|c| c.is_ascii_alphanumeric());
            letters.map(|c| c.to_ascii_lowercase()).collect()
        };
        let named = |wanted: &str| {
            let is_wanted = |agent: &&Agent| agent.id == wanted || plain(agent.name) == wanted;
            AGENTS.iter().find(is_wanted)
        };
        let wanted = plain(text);
        let shorter = || wanted.strip_suffix("code").or(wanted.strip_suffix("cli"));
        named(&wanted).or_else(|| named(shorter()?))
    }

    /// Whether the agent signed the pull request, one of its commits or one of its reviews.
    fn signed(&self, pull: &PullRequest) -> bool {
        self.signs.iter().any(|sign| pull.text.contains(sign))
            || (!self.branch.is_empty() && pull.branch.starts_with(self.branch))
            || pull
                .reviewers
                .iter()
                .any(|who| self.bots.contains(&who.as_str()))
    }
}

/// What a pull request says about who worked on it.
pub struct PullRequest {
    /// Its description and its commits' messages, lowercase.
    text: String,
    /// The branch it comes from.
    branch: String,
    /// The accounts that reviewed it, lowercase and without `[bot]`.
    reviewers: Vec<String>,
    /// The day it was merged, as `YYYY-MM-DD`, if it was.
    pub merged: Option<String>,
}

impl PullRequest {
    /// Keeps what matters of a description with commit messages, a branch, the reviewers and the
    /// time of the merge.
    pub fn new<'a>(
        texts: impl Iterator<Item = &'a str>,
        branch: &str,
        reviewers: impl Iterator<Item = &'a str>,
        merged_at: Option<&str>,
    ) -> PullRequest {
        let account = |login: &str| login.to_lowercase().trim_end_matches("[bot]").to_owned();
        PullRequest {
            text: texts.collect::<Vec<_>>().join("\n").to_lowercase(),
            branch: branch.to_owned(),
            reviewers: reviewers.map(account).collect(),
            merged: merged_at.map(|time| time.chars().take(10).collect()),
        }
    }
}

/// Counts the pull requests each agent signed, the most frequent agent first.
pub fn count(pulls: &[PullRequest]) -> Vec<Usage> {
    let usage = |agent: &Agent| {
        let signed: Vec<&PullRequest> = pulls.iter().filter(|pull| agent.signed(pull)).collect();
        let merged = signed.iter().filter(|pull| pull.merged.is_some());
        Usage {
            agent: agent.id.to_owned(),
            pull_requests: signed.len() as u32,
            merged: merged.count() as u32,
        }
    };
    let mut agents: Vec<Usage> = AGENTS.iter().map(usage).collect();
    agents.retain(|found| found.pull_requests > 0);
    // The sort is stable, so ties keep the order of `AGENTS`.
    agents.sort_by_key(|found| Reverse(found.pull_requests));
    agents
}

/// The merged pull requests it takes to earn each heart, from the first.
const HEARTS: [u32; 5] = [1, 5, 20, 50, 100];

/// The hearts of an agent after some merged pull requests.
pub fn hearts(merged: u32) -> u8 {
    HEARTS.iter().filter(|&&needed| merged >= needed).count() as u8
}

/// The most pull requests that a heart less than these stands for.
pub fn a_heart_less(merged: u32) -> u32 {
    let reached = HEARTS.iter().rfind(|&&needed| merged >= needed);
    reached.map_or(merged, |needed| needed - 1)
}

/// The agents a comma-separated list asks for, in its order and each once, as `usage` knows them.
/// `AUTO` in the list stands for the agents found in the pull requests, the most frequent first.
pub fn choose(list: &str, usage: &[Usage]) -> Result<Vec<Pal>, String> {
    let mut chosen: Vec<&'static Agent> = Vec::new();
    for entry in list
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        let named: Vec<&'static Agent> = if entry.eq_ignore_ascii_case(AUTO) {
            let found = usage.iter();
            found
                .filter_map(|found| Agent::find(&found.agent))
                .collect()
        } else {
            vec![Agent::find(entry).ok_or_else(|| {
                let known = AGENTS.each_ref().map(|agent| agent.id).join(", ");
                format!("no agent is called {entry:?}; use {AUTO} or any of {known}")
            })?]
        };
        for agent in named {
            if !chosen.iter().any(|other| other.id == agent.id) {
                chosen.push(agent);
            }
        }
    }
    let pal = |agent: &'static Agent| {
        let known = usage.iter().find(|found| found.agent == agent.id);
        let merged = known.map_or(0, |found| found.merged);
        Pal {
            id: agent.id,
            name: agent.name.to_owned(),
            glyph: agent.glyph,
            ink: agent.ink,
            hearts: hearts(merged),
            merged,
        }
    };
    Ok(chosen.into_iter().map(pal).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Snapshot;
    use crate::font::shape;
    use crate::grid::{Grid, letters};
    use crate::kinds::list::{self, Items};
    use crate::kinds::tests::{HERO, profile, save};
    use crate::paint::{Cells, creature, floor, shadow};
    use crate::screen::Library;
    use std::fs;

    /// A pull request with a description, a branch and a reviewer.
    fn pull(text: &str, branch: &str, reviewer: &str, merged: Option<&str>) -> PullRequest {
        let texts = [text].into_iter().filter(|text| !text.is_empty());
        let reviewers = [reviewer].into_iter().filter(|login| !login.is_empty());
        PullRequest::new(texts, branch, reviewers, merged)
    }

    /// The names and hearts a list gives.
    fn chosen(list: &str, usage: &[Usage]) -> Vec<(String, u8)> {
        let pals = choose(list, usage).unwrap();
        pals.into_iter().map(|pal| (pal.name, pal.hearts)).collect()
    }

    fn named(pals: &[(&str, u8)]) -> Vec<(String, u8)> {
        pals.iter()
            .map(|&(name, hearts)| (name.to_owned(), hearts))
            .collect()
    }

    #[test]
    fn trailers_seen_on_github_count_for_their_agent_alone() {
        for (id, text) in [
            (
                "claude",
                "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
            ),
            ("codex", "Co-authored-by: Codex <noreply@openai.com>"),
            ("cursor", "Co-authored-by: Cursor <cursoragent@cursor.com>"),
            (
                "grok",
                "Co-authored-by: Grok Build <cursoragent@cursor.com>",
            ),
            (
                "amp",
                "Amp-Thread-ID: https://ampcode.com/threads/T-01a2a422",
            ),
            ("opencode", "Co-Authored-By: OpenCode <noreply@opencode.ai>"),
            (
                "aider",
                "Co-authored-by: aider (gemini/gemini-3.5) <aider@aider.chat>",
            ),
            (
                "qwen",
                "Co-authored-by: Qwen-Coder <qwen-coder@alibabacloud.com>",
            ),
            (
                "openhands",
                "Co-authored-by: openhands <openhands@all-hands.dev>",
            ),
            ("mistral", "Co-Authored-By: Mistral Vibe <vibe@mistral.ai>"),
            ("junie", "Co-authored-by: Junie <junie@jetbrains.com>"),
            ("replit", "Replit-Commit-Author: Agent"),
            (
                "droid",
                "Co-authored-by: factory-droid[bot] <138933559+factory-droid[bot]@users.noreply.github.com>",
            ),
            (
                "kiro",
                "Co-authored-by: Kiro Agent <244629292+kiro-agent@users.noreply.github.com>",
            ),
            ("roocode", "Co-authored-by: Roomote <roomote@roocode.com>"),
            (
                "trae",
                "Co-authored-by: traeagent <traeagent@users.noreply.github.com>",
            ),
            (
                "jules",
                "Co-authored-by: google-labs-jules[bot] <161369871+google-labs-jules[bot]@users.noreply.github.com>",
            ),
            (
                "devin",
                "Co-Authored-By: Devin AI <158243242+devin-ai-integration[bot]@users.noreply.github.com>",
            ),
            (
                "gemini",
                "Co-authored-by: Gemini <gemini-code-assist@google.com>",
            ),
            (
                "antigravity",
                "Co-Authored-By: Antigravity <noreply@google.com>",
            ),
            ("kimi", "Co-Authored-By: Kimi <noreply@moonshot.ai>"),
            ("goose", "Co-authored-by: Goose <opensource@block.xyz>"),
            (
                "pi",
                "Co-authored-by: Claude Sonnet 5.5 via [Pi](https://pi.dev/) <noreply@pi.dev>",
            ),
        ] {
            let found = count(&[pull(text, "main", "", None)]);
            let ids: Vec<&str> = found.iter().map(|usage| usage.agent.as_str()).collect();
            assert_eq!(ids, [id], "{text}");
        }
    }

    #[test]
    fn an_agent_counts_once_a_pull_request_and_only_where_it_signed() {
        let pulls = [
            pull(
                "🤖 Generated with [Claude Code](https://claude.com)",
                "claude/fix",
                "claude",
                None,
            ),
            pull(
                "Compare Claude, Codex and Cursor",
                "codex-notes",
                "a-person",
                None,
            ),
            pull("", "codex/fix", "Copilot-Pull-Request-Reviewer[bot]", None),
        ];
        let usage = count(&pulls);
        let found: Vec<(&str, u32)> = usage
            .iter()
            .map(|usage| (usage.agent.as_str(), usage.pull_requests))
            .collect();
        assert_eq!(found, [("claude", 1), ("codex", 1), ("copilot", 1)]);
    }

    #[test]
    fn merged_pull_requests_count() {
        let merged = |count: usize, branch: &'static str| {
            (0..count).map(move |_| pull("", branch, "", Some("2026-12-14T23:59:59Z")))
        };
        let pulls: Vec<PullRequest> = merged(100, "claude/x")
            .chain(merged(19, "codex/x"))
            .chain([pull("", "cursor/x", "", None)])
            .collect();
        let usage = count(&pulls);
        let found: Vec<(&str, u32)> = usage
            .iter()
            .map(|usage| (usage.agent.as_str(), usage.merged))
            .collect();
        assert_eq!(found, [("claude", 100), ("codex", 19), ("cursor", 0)]);
        let pals = choose("auto, goose", &usage).unwrap();
        let bonds: Vec<(u8, u32)> = pals.iter().map(|pal| (pal.hearts, pal.merged)).collect();
        assert_eq!(bonds, [(5, 100), (2, 19), (0, 0), (0, 0)]);
    }

    #[test]
    fn hearts_come_with_merged_pull_requests() {
        for (merged, expected) in [
            (0, 0),
            (1, 1),
            (4, 1),
            (5, 2),
            (19, 2),
            (20, 3),
            (49, 3),
            (50, 4),
            (99, 4),
            (100, 5),
            (u32::MAX, 5),
        ] {
            assert_eq!(hearts(merged), expected, "{merged}");
        }
    }

    #[test]
    fn a_list_names_agents_as_people_write_them() {
        let usage = count(&[pull("", "codex/x", "", Some("2026-12-20"))]);
        assert_eq!(chosen("auto", &usage), named(&[("Codex", 1)]));
        let list = "Claude Code, codex cli, AUTO, roo-code, Roo Code, Kilo Code,, goose";
        let expected = [
            ("Claude", 0),
            ("Codex", 1),
            ("Roo Code", 0),
            ("Kilo Code", 0),
            ("Goose", 0),
        ];
        assert_eq!(chosen(list, &usage), named(&expected));
        assert!(chosen("auto", &[]).is_empty());
        let error = choose("clod", &usage).unwrap_err();
        assert!(
            error.starts_with("no agent is called \"clod\"; use auto or any of claude, codex"),
            "{error}"
        );
    }

    #[test]
    fn ids_are_unique_and_every_one_is_found() {
        for (i, agent) in AGENTS.iter().enumerate() {
            for text in [agent.id, agent.name] {
                assert_eq!(Agent::find(text).map(|found| found.id), Some(agent.id));
            }
            assert!(AGENTS[..i].iter().all(|other| other.id != agent.id));
        }
    }

    #[test]
    fn no_two_agents_look_the_same() {
        for (i, agent) in AGENTS.iter().enumerate() {
            let same = |other: &&Agent| (other.glyph, other.ink) == (agent.glyph, agent.ink);
            let twin = AGENTS[..i].iter().find(same);
            assert_eq!(twin.map(|other| other.id), None, "{}", agent.id);
        }
    }

    #[test]
    fn portraits_are_drawn_and_told_from_the_hero_and_the_foes() {
        for agent in &AGENTS {
            let Agent { id, glyph, ink, .. } = *agent;
            assert!(shape(glyph).is_some(), "the font lacks the glyph of {id}");
            assert!(!glyph.is_ascii_alphanumeric(), "{id}");
            assert_ne!(glyph, HERO.glyph, "{id}");
            assert!(!"☠🕱".contains(glyph) || ink != Ink::PINK, "{id}");
            assert!(letters(agent.name).count() <= 9, "{id}");
        }
    }

    #[test]
    #[ignore = "draws out/agents/*.ppm, to be looked at"]
    fn draw_the_portraits() {
        fs::create_dir_all("out/agents").unwrap();
        let every = AGENTS.each_ref().map(|agent| agent.id).join(",");
        let pals = choose(&every, &Snapshot::example().agents).unwrap();
        for (nth, pals) in pals.chunks(9).enumerate() {
            // On the floor of a place, three by three.
            let mut grid = Grid::new();
            let spots = (0..).map(|at| (3 + at % 3 * 4, 3 + at / 3 * 4));
            let mut cells: Cells = (1..15).flat_map(|x| (1..15).map(move |y| (x, y))).collect();
            for (_, (x, y)) in pals.iter().zip(spots.clone()) {
                cells.retain(|cell| !shadow(x, y).contains(cell));
            }
            floor(&mut grid, &cells, Ink::NAVY);
            for (pal, (x, y)) in pals.iter().zip(spots) {
                creature(&mut grid, x, y, pal.glyph, pal.ink, false);
            }
            save(&format!("out/agents/floor-{nth}"), &grid);
        }
        let snapshot = Snapshot::example();
        let party = &Library::load(None).unwrap().lists["party"];
        let scene = list::draw(party, &profile(&snapshot), &Items::Agents(pals)).unwrap();
        for (page, frame) in scene.frames.iter().step_by(36).enumerate() {
            save(&format!("out/agents/party-{page}"), frame);
        }
    }
}
