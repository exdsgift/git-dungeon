//! Reading a profile through the GitHub CLI. Only public data: a private repository is dropped as
//! soon as an answer is read.

mod shapes;

use crate::agents::{self, AUTO, PullRequest, SINCE};
use crate::data::{Day, Language, Repo, Snapshot, civil_date, today};
use serde::de::DeserializeOwned;
use serde_json::Value;
use shapes::{Account, List, Owned, Pull, Repository};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::io::ErrorKind;
use std::process::Command;
use std::thread;
use std::time::Duration;

/// Why a profile could not be read.
#[derive(Debug)]
pub enum CollectError {
    /// `gh` is not on `PATH`.
    GhMissing,
    /// `gh` ran and failed (authentication, rate limit, query error).
    GhFailed {
        /// The account or project being read.
        about: String,
        /// What `gh` printed.
        message: String,
    },
    /// GitHub has no user with this login.
    AccountNotFound(String),
    /// GitHub has no public repository with this name.
    ProjectNotFound(String),
    /// GitHub answered in a shape this version does not understand.
    BadResponse {
        /// The account or project being read.
        about: String,
        /// What was wrong with the answer.
        detail: String,
    },
}

impl fmt::Display for CollectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GhMissing => f.write_str("gh not found; install it from https://cli.github.com"),
            Self::GhFailed { about, message } => {
                write!(f, "gh api failed while reading {about}: {message}")
            }
            Self::AccountNotFound(login) => write!(
                f,
                "GitHub has no user named {login}; check the login (an organization has no \
                 contributions of its own)"
            ),
            Self::ProjectNotFound(name) => write!(
                f,
                "GitHub has no public project named {name:?}; write it as owner/name, or {AUTO} \
                 for the ones with the most commits"
            ),
            Self::BadResponse { about, detail } => {
                write!(f, "unexpected GitHub response for {about}: {detail}")
            }
        }
    }
}

impl Error for CollectError {}

/// What became of the projects that an earlier run knew.
#[derive(Debug, Default, PartialEq)]
pub struct Changes {
    /// The names in the configuration that GitHub no longer has.
    pub gone: Vec<String>,
    /// The old names, each with the one GitHub answers with now.
    pub moved: Vec<(String, String)>,
    /// The projects shown that may have had another name, as GitHub did not say.
    pub unsure: BTreeSet<String>,
    /// The names to remember besides those of the projects shown: the public projects of the recent
    /// commits, and the old names GitHub did not say anything of while some project is unsure.
    pub kept: BTreeSet<String>,
}

/// The most projects shown.
const PROJECTS: usize = 6;
/// The days whose commits tell what a person works on.
const LATELY: i64 = 90;
/// The seconds before the second try and before the third.
const WAITS: [u64; 2] = [5, 15];
/// How `gh` exits when it has no token to ask with.
const NO_TOKEN: i32 = 4;

/// The account, its calendar and the repositories it committed to since a day.
const PROFILE: &str = "query($login: String!, $from: DateTime!) { user(login: $login) { \
    createdAt year: contributionsCollection { contributionCalendar { weeks { \
    days: contributionDays { date weekday count: contributionCount } } } } \
    lately: contributionsCollection(from: $from) { \
    projects: commitContributionsByRepository(maxRepositories: 100) { \
    commits: contributions { totalCount } repository { name: nameWithOwner isPrivate \
    stargazerCount primaryLanguage { name } issues(states: OPEN) { totalCount } } } } } }";

/// One repository, by its name.
const PROJECT: &str = "query($owner: String!, $name: String!) { \
    repository(owner: $owner, name: $name) { name: nameWithOwner isPrivate \
    stargazerCount primaryLanguage { name } issues(states: OPEN) { totalCount } } }";

/// The account's own public repositories, with their languages.
const OWNED: &str = "query($login: String!, $after: String) { user(login: $login) { \
    repositories(first: 100, after: $after, ownerAffiliations: OWNER, privacy: PUBLIC, \
    isFork: false) { pageInfo { hasNextPage endCursor } nodes { stargazerCount \
    languages(first: 100) { edges { size node { name } } } } } } }";

/// The account's pull requests, newest first, with whatever an agent may have signed. GitHub's
/// search would be quicker to ask, but it finds pull requests that merely mention an agent.
const PULL_REQUESTS: &str = "query($login: String!, $after: String) { user(login: $login) { \
    pullRequests(first: 50, after: $after, orderBy: {field: CREATED_AT, direction: DESC}) { \
    pageInfo { hasNextPage endCursor } nodes { createdAt mergedAt body headRefName \
    repository { isPrivate } commits(first: 50) { nodes { commit { message } } } \
    reviews(first: 20) { nodes { author { login } } } } } } }";

/// Reads what GitHub shows of `login`. `projects` are names as `owner/name`, which always have a
/// place, and `AUTO`, which fills the others with the repositories of the most recent commits.
/// `known` are the places of the last snapshot, by project: a name that GitHub no longer has is told
/// apart, and left out, if it is there, or else it is an error. One without a place may be a project that
/// had another name, so GitHub is asked about it.
pub fn collect(
    login: &str,
    projects: &[String],
    known: &BTreeMap<String, String>,
) -> Result<(Snapshot, Changes), CollectError> {
    let today = today();
    let from = format!("{}T00:00:00Z", civil_date(today - LATELY));
    let profile = ask(login, PROFILE, &[("login", login), ("from", &from)])?;
    let profile = parse_profile(&profile, login)?;
    let find = |name: &str| parse_project(&ask(name, PROJECT, &fields(name))?, name);
    let (repos, gone) = choose(projects, &profile.recent, known, find)?;
    // Once is enough: what has no answer is asked again at the next reading.
    let find = |name: &str| {
        let answer = ask_once(name, PROJECT, &fields(name));
        parse_project(&answer.map_err(|(error, _)| error)?, name)
    };
    let changes = renamed(&repos, &profile.recent, known, find);
    let (stars, languages) = add_up(&pages(login, "repositories", OWNED, parse_owned)?);
    let pulls = pages(login, "pull requests", PULL_REQUESTS, parse_pulls)?;
    let snapshot = Snapshot {
        login: login.to_owned(),
        collected: civil_date(today),
        created: profile.created,
        stars,
        days: profile.days,
        repos,
        languages,
        agents: agents::count(&pulls),
        merged_week: merged_week(&pulls, today),
        places: BTreeMap::new(),
        progress: None,
        seen: None,
        unsure: None,
    };
    Ok((snapshot, Changes { gone, ..changes }))
}

/// What `PROJECT` asks about a name. One without an owner is one GitHub does not have either.
fn fields(name: &str) -> [(&str, &str); 2] {
    let (owner, short) = name.split_once('/').unwrap_or(("", name));
    [("owner", owner), ("name", short)]
}

/// Asks `gh` one query about an account or a project, and again if the trouble may pass.
fn ask(about: &str, query: &str, fields: &[(&str, &str)]) -> Result<Value, CollectError> {
    let wait = |seconds| thread::sleep(Duration::from_secs(seconds));
    insist(|| ask_once(about, query, fields), wait)
}

/// Why a question had no answer, and whether that may pass in a few seconds.
type Trouble = (CollectError, bool);

/// Tries up to three times, as long as the trouble may pass, and says so each time.
fn insist<T>(
    mut attempt: impl FnMut() -> Result<T, Trouble>,
    mut wait: impl FnMut(u64),
) -> Result<T, CollectError> {
    for seconds in WAITS {
        match attempt() {
            Err((error, true)) => {
                // What gh says may take more lines than one.
                let error = error.to_string().replace('\n', " ");
                eprintln!("{error}; trying again in {seconds} s");
                wait(seconds);
            }
            ended => return ended.map_err(|(error, _)| error),
        }
    }
    attempt().map_err(|(error, _)| error)
}

/// Asks `gh` one query, once.
fn ask_once(about: &str, query: &str, fields: &[(&str, &str)]) -> Result<Value, Trouble> {
    let mut command = Command::new("gh");
    // -f sends every value as a string; -F would turn a numeric login into a number.
    command.args(["api", "graphql", "-f", &format!("query={query}")]);
    for (name, value) in fields {
        command.args(["-f", &format!("{name}={value}")]);
    }
    let output = command.output().map_err(|error| {
        let error = match error.kind() {
            ErrorKind::NotFound => CollectError::GhMissing,
            _ => CollectError::GhFailed {
                about: about.to_owned(),
                message: error.to_string(),
            },
        };
        (error, false)
    })?;
    let ok = output.status.success();
    let may_pass = output.status.code() != Some(NO_TOKEN) && passes(&output.stdout, &output.stderr);
    answer(about, query, ok, &output.stdout, &output.stderr).map_err(|error| (error, may_pass))
}

/// Whether what `gh` printed for a query that failed tells of a trouble that may pass. In doubt it
/// may: a try too many costs seconds, one too few the picture of the day.
fn passes(stdout: &[u8], stderr: &[u8]) -> bool {
    let said = String::from_utf8_lossy(stderr);
    if said.contains("rate limit") {
        return false;
    }
    // gh ends with "HTTP 502" what GitHub refused before it read the query.
    let status = said.rsplit_once("HTTP ").map(|(_, status)| status);
    if let Some(status) = status.filter(|status| status.starts_with(|c: char| c.is_ascii_digit())) {
        return status.starts_with('5');
    }
    let Ok(response) = serde_json::from_slice::<Value>(stdout) else {
        return true;
    };
    // What GitHub could not do for reasons of its own has no type, or one that is not of these.
    let asked_wrong = |error: &Value| {
        let kind = error["type"].as_str().unwrap_or_default();
        [
            "NOT_FOUND",
            "FORBIDDEN",
            "INSUFFICIENT_SCOPES",
            "RATE_LIMITED",
        ]
        .contains(&kind)
            || error["extensions"]["code"].is_string()
    };
    let errors = response["errors"].as_array();
    errors.is_some_and(|errors| !errors.iter().any(asked_wrong))
}

/// What `gh` printed for a query: an answer, or why there is none.
fn answer(
    about: &str,
    query: &str,
    ok: bool,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<Value, CollectError> {
    let response = serde_json::from_slice::<Value>(stdout);
    // gh fails when GitHub finds nothing, but prints the answer, whose reader says it better.
    if ok || response.as_ref().is_ok_and(is_nothing) {
        return response.map_err(|error| CollectError::BadResponse {
            about: about.to_owned(),
            detail: format!("gh output is not JSON: {error}"),
        });
    }
    let message = match response {
        // These two are about all a person does, and GitHub's own words may name an organization.
        Ok(response) if [PROFILE, PULL_REQUESTS].contains(&query) => {
            format!("GitHub answered {}", kinds(&response))
        }
        _ => String::from_utf8_lossy(stderr).trim().to_owned(),
    };
    Err(CollectError::GhFailed {
        about: about.to_owned(),
        message,
    })
}

/// Whether GitHub has no such account or project. The same error beside one that is there means
/// that a part of it is missing.
fn is_nothing(response: &Value) -> bool {
    let missing = |part| response["data"].get(part).is_some_and(Value::is_null);
    response["errors"][0]["type"] == "NOT_FOUND" && (missing("user") || missing("repository"))
}

/// The kinds of the errors in an answer.
fn kinds(response: &Value) -> String {
    let Some(errors) = response["errors"].as_array() else {
        // Refused before the query was read.
        return format!("HTTP {}", response["status"].as_str().unwrap_or("error"));
    };
    let kinds = errors.iter().map(|error| error["type"].as_str());
    let kinds: BTreeSet<&str> = kinds
        .map(|kind| kind.unwrap_or("an unnamed error"))
        .collect();
    Vec::from_iter(kinds).join(", ")
}

/// One page of a list.
struct Page<T> {
    entries: Vec<T>,
    /// Where the next page starts, or `None` when no later page matters.
    next: Option<String>,
}

/// Reads a list of `login`'s to its end, telling how far it is, as it can take minutes.
fn pages<T>(
    login: &str,
    what: &str,
    query: &str,
    parse: fn(&Value, &str) -> Result<Page<T>, CollectError>,
) -> Result<Vec<T>, CollectError> {
    let mut entries = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let mut fields = vec![("login", login)];
        fields.extend(after.as_deref().map(|cursor| ("after", cursor)));
        let page = parse(&ask(login, query, &fields)?, login)?;
        entries.extend(page.entries);
        eprintln!("read {} {what}", entries.len());
        after = page.next;
        if after.is_none() {
            return Ok(entries);
        }
    }
}

/// The part of an answer about an account or a project that is at `path`.
fn part<T: DeserializeOwned>(response: &Value, path: &str, about: &str) -> Result<T, CollectError> {
    let bad = |detail| CollectError::BadResponse {
        about: about.to_owned(),
        detail,
    };
    let found = response.pointer(path);
    let found = found.ok_or_else(|| bad(format!("{path} is missing")))?;
    T::deserialize(found).map_err(|error| bad(format!("{path}: {error}")))
}

/// What `PROFILE` tells.
struct Profile {
    created: u16,
    days: Vec<Day>,
    /// The public repositories with recent commits, the one with the most first.
    recent: Vec<Repo>,
}

/// Reads the answer to `PROFILE`.
fn parse_profile(response: &Value, login: &str) -> Result<Profile, CollectError> {
    let account: Option<Account> = part(response, "/data/user", login)?;
    let account = account.ok_or_else(|| CollectError::AccountNotFound(login.to_owned()))?;
    let year = account
        .created_at
        .get(..4)
        .and_then(|year| year.parse().ok());
    let created = year.ok_or_else(|| CollectError::BadResponse {
        about: login.to_owned(),
        detail: format!("createdAt: {:?} is no time", account.created_at),
    })?;
    let public = account.lately.projects.into_iter();
    let public = public.filter(|project| !project.repository.is_private);
    let mut recent: Vec<Repo> = public
        .map(|project| project.repository.with(project.commits.total_count))
        .collect();
    // The repository that holds the profile's README is no project.
    let own = format!("{login}/{login}");
    recent.retain(|repo| !repo.name.eq_ignore_ascii_case(&own));
    recent.sort_by(|a, b| (b.commits, b.stars, &a.name).cmp(&(a.commits, a.stars, &b.name)));
    let weeks = account.year.contribution_calendar.weeks;
    Ok(Profile {
        created,
        days: weeks.into_iter().flat_map(|week| week.days).collect(),
        recent,
    })
}

/// Reads the answer to `PROJECT`. A private repository counts as missing.
fn parse_project(response: &Value, name: &str) -> Result<Repo, CollectError> {
    let found: Option<Repository> = part(response, "/data/repository", name)?;
    let public = found.filter(|repository| !repository.is_private);
    let public = public.ok_or_else(|| CollectError::ProjectNotFound(name.to_owned()))?;
    Ok(public.with(0))
}

/// The projects shown, in the order of the list. The ones it names have the first claim, and `find`
/// looks for all of them; `recent` ones take the places left, where `AUTO` is written. Also the names
/// that are gone: `known` has them, so they are no typing mistakes.
fn choose(
    list: &[String],
    recent: &[Repo],
    known: &BTreeMap<String, String>,
    find: impl Fn(&str) -> Result<Repo, CollectError>,
) -> Result<(Vec<Repo>, Vec<String>), CollectError> {
    let place = |repos: &[Repo], wanted: &Repo| {
        let same = |repo: &Repo| repo.name.eq_ignore_ascii_case(&wanted.name);
        repos.iter().position(same)
    };
    let (mut chosen, mut gone): (Vec<Repo>, Vec<String>) = Default::default();
    let mut auto = None;
    for entry in list {
        if entry.eq_ignore_ascii_case(AUTO) {
            auto = auto.or(Some(chosen.len()));
            continue;
        }
        let named = match find(entry) {
            Err(CollectError::ProjectNotFound(name))
                if known.keys().any(|known| known.eq_ignore_ascii_case(&name)) =>
            {
                gone.push(name);
                continue;
            }
            found => found?,
        };
        if place(&chosen, &named).is_none() {
            // Only the recent ones tell the person's commits.
            let known = place(recent, &named).map(|at| recent[at].clone());
            chosen.push(known.unwrap_or(named));
        }
    }
    chosen.truncate(PROJECTS);
    if let Some(at) = auto {
        let others = recent.iter().filter(|repo| place(&chosen, repo).is_none());
        let others = others.take(PROJECTS - chosen.len()).cloned();
        let others: Vec<Repo> = others.collect();
        let at = at.min(chosen.len());
        chosen.splice(at..at, others);
    }
    Ok((chosen, gone))
}

/// What became of the names in `known`, but for those that are gone. It asks only while one of the projects shown has no place
/// in `known`, and only for the names GitHub did not just tell.
fn renamed(
    shown: &[Repo],
    recent: &[Repo],
    known: &BTreeMap<String, String>,
    find: impl Fn(&str) -> Result<Repo, CollectError>,
) -> Changes {
    let has_place = |name: &String| known.get(name).is_some_and(|place| !place.is_empty());
    let new = shown.iter().map(|repo| repo.name.clone());
    let mut new: BTreeSet<String> = new.filter(|name| !has_place(name)).collect();
    let is_told = |name: &String| shown.iter().chain(recent).any(|repo| repo.name == *name);
    let mut old: Vec<&String> = known.keys().filter(|name| !is_told(name)).collect();
    // The configuration may write the same project in another way, which has no place to bring.
    old.sort_by_key(|name| !has_place(name));
    let (mut moved, mut failed) = (Vec::new(), Vec::new());
    for old in old {
        if new.is_empty() {
            break;
        }
        match find(old) {
            Ok(Repo { name, .. }) if name != *old => {
                new.remove(&name);
                moved.push((old.clone(), name));
            }
            Ok(_) | Err(CollectError::ProjectNotFound(_)) => {}
            Err(error) => failed.push((old, error)),
        }
    }
    let mut changes = Changes {
        moved,
        kept: recent.iter().map(|repo| repo.name.clone()).collect(),
        ..Changes::default()
    };
    let Some((_, error)) = failed.last().filter(|_| !new.is_empty()) else {
        return changes;
    };
    let names = Vec::from_iter(new.iter().map(String::as_str)).join(", ");
    // What gh says may take more lines than one.
    let error = error.to_string().replace(['\r', '\n'], " ");
    eprintln!("{names} may have had another name, to be asked again at the next reading: {error}");
    changes
        .kept
        .extend(failed.iter().map(|(old, _)| (*old).clone()));
    changes.unsure = new;
    changes
}

/// Reads one answer to `OWNED`.
fn parse_owned(response: &Value, login: &str) -> Result<Page<Owned>, CollectError> {
    let list: List<Owned> = part(response, "/data/user/repositories", login)?;
    Ok(Page {
        entries: list.nodes,
        next: list.page_info.next(),
    })
}

/// The stars of some repositories and the languages they are written in, the largest first.
fn add_up(owned: &[Owned]) -> (u32, Vec<Language>) {
    let mut bytes: BTreeMap<&str, u64> = BTreeMap::new();
    let languages = owned.iter().flat_map(|repository| &repository.languages);
    for written in languages.flat_map(|languages| &languages.edges) {
        *bytes.entry(&written.node.name).or_default() += written.size;
    }
    let language = |(name, bytes): (&str, u64)| Language {
        name: name.to_owned(),
        bytes,
    };
    let mut languages: Vec<Language> = bytes.into_iter().map(language).collect();
    // The sort is stable, so ties stay in the order of their names.
    languages.sort_by_key(|language| Reverse(language.bytes));
    let stars = owned.iter().map(|repository| repository.stargazer_count);
    (stars.sum(), languages)
}

/// Reads one answer to `PULL_REQUESTS`: the public ones opened since `SINCE`.
fn parse_pulls(response: &Value, login: &str) -> Result<Page<PullRequest>, CollectError> {
    let list: List<Pull> = part(response, "/data/user/pullRequests", login)?;
    let recent = |pull: &&Pull| pull.created_at.as_str() >= SINCE;
    let more = list.nodes.iter().all(|pull| recent(&pull));
    let pulls = list.nodes.iter().filter(recent);
    let pulls = pulls
        .filter(|pull| !pull.repository.is_private)
        .map(|pull| {
            let commits = pull.commits.nodes.iter();
            let messages = commits.map(|node| node.commit.message.as_str());
            let reviews = pull.reviews.iter().flat_map(|reviews| &reviews.nodes);
            // A deleted account leaves reviews without an author.
            let reviewers =
                reviews.filter_map(|review| Some(review.author.as_ref()?.login.as_str()));
            PullRequest::new(
                messages.chain([pull.body.as_str()]),
                &pull.head_ref_name,
                reviewers,
                pull.merged_at.as_deref(),
            )
        });
    Ok(Page {
        entries: pulls.collect(),
        next: list.page_info.next().filter(|_| more),
    })
}

/// The pull requests merged in the seven days before `today`, a day counted from 1970-01-01 that is not
/// over yet.
fn merged_week(pulls: &[PullRequest], today: i64) -> u32 {
    let week = civil_date(today - 7)..civil_date(today);
    let merged = pulls.iter().filter_map(|pull| pull.merged.as_ref());
    merged.filter(|day| week.contains(day)).count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::day_number;
    use serde_json::json;
    use std::{env, fs};

    /// A repository as GitHub answers it.
    fn repository(name: &str, private: bool, stars: u32) -> Value {
        json!({
            "name": name, "isPrivate": private, "stargazerCount": stars,
            "primaryLanguage": { "name": "Rust" }, "issues": { "totalCount": 3 },
        })
    }

    /// The answer to `PROFILE` for an account that made some commits to some repositories.
    fn profile(projects: &[(u32, Value)]) -> Value {
        let projects: Vec<Value> = projects
            .iter()
            .map(|(commits, repository)| {
                json!({ "commits": { "totalCount": commits }, "repository": repository })
            })
            .collect();
        let weeks = json!([
            { "days": [{ "date": "2026-12-26", "weekday": 6, "count": 4 }] },
            { "days": [
                { "date": "2026-12-27", "weekday": 0, "count": 0 },
                { "date": "2026-12-28", "weekday": 1, "count": 12 },
            ] },
        ]);
        json!({ "data": { "user": {
            "createdAt": "2019-05-04T10:00:00Z",
            "year": { "contributionCalendar": { "weeks": weeks } },
            "lately": { "projects": projects },
        } } })
    }

    /// One page of a list of `octo-hero`'s.
    fn page(list: &str, nodes: &[Value], more: bool) -> Value {
        let info = json!({ "hasNextPage": more, "endCursor": "abc" });
        json!({ "data": { "user": { list: { "pageInfo": info, "nodes": nodes } } } })
    }

    /// A pull request as GitHub answers it.
    fn pull(created: &str, private: bool) -> Value {
        json!({
            "createdAt": created, "mergedAt": "2026-12-20T10:00:00Z", "body": "",
            "headRefName": "claude/x", "repository": { "isPrivate": private },
            "commits": { "nodes": [{ "commit": { "message": "fix" } }] },
            "reviews": { "nodes": [{ "author": null }, { "author": { "login": "Cursor" } }] },
        })
    }

    fn names(repos: &[Repo]) -> Vec<&str> {
        repos.iter().map(|repo| repo.name.as_str()).collect()
    }

    fn list(entries: &[&str]) -> Vec<String> {
        entries.iter().map(|&entry| entry.to_owned()).collect()
    }

    /// Finds any project, spelled as GitHub spells it, but for one it does not know.
    fn find(name: &str) -> Result<Repo, CollectError> {
        let answer = match name {
            "paper-guild/ghost" => json!({ "data": { "repository": null } }),
            _ => json!({ "data": { "repository": repository(&name.to_lowercase(), false, 7) } }),
        };
        parse_project(&answer, name)
    }

    /// The projects chosen when no earlier snapshot is there.
    fn chosen(entries: &[&str], recent: &[Repo]) -> Vec<Repo> {
        let (chosen, gone) = choose(&list(entries), recent, &BTreeMap::new(), find).unwrap();
        assert!(gone.is_empty());
        chosen
    }

    #[test]
    fn projects_are_the_six_with_most_commits_lately() {
        let answer = profile(&[
            (9, repository("paper-guild/atlas", false, 50)),
            (90, repository("octo-hero/diary", true, 0)),
            (80, repository("Octo-Hero/octo-hero", false, 0)),
            (9, repository("octo-hero/lantern", false, 400)),
            (9, repository("octo-hero/kite", false, 50)),
            (30, repository("octo-hero/moss", false, 0)),
            (2, repository("octo-hero/tide", false, 0)),
            (3, repository("octo-hero/reef", false, 0)),
            (1, repository("octo-hero/last", false, 999)),
        ]);
        let recent = parse_profile(&answer, "octo-hero").unwrap().recent;
        let six = [
            "octo-hero/moss",
            "octo-hero/lantern",
            "octo-hero/kite",
            "paper-guild/atlas",
            "octo-hero/reef",
            "octo-hero/tide",
        ];
        let auto = chosen(&["auto"], &recent);
        assert_eq!(names(&auto), six);
        let first = Repo {
            name: "octo-hero/moss".to_owned(),
            language: Some("Rust".to_owned()),
            stars: 0,
            issues: 3,
            commits: 30,
        };
        assert_eq!(auto[0], first);
    }

    #[test]
    fn a_project_written_by_hand_always_has_its_place() {
        let busy = ["one", "two", "three", "four", "five", "six", "seven"];
        let recent: Vec<Repo> = busy
            .iter()
            .zip((1..=7).rev())
            .map(|(name, commits)| Repo {
                name: format!("octo-hero/{name}"),
                language: None,
                stars: 0,
                issues: 0,
                commits,
            })
            .collect();
        let short = |entries: &[&str], recent: &[Repo]| {
            let repos = chosen(entries, recent);
            let short = repos
                .iter()
                .map(|repo| repo.name.rsplit('/').next().unwrap());
            short.collect::<Vec<_>>().join(" ")
        };
        for (entries, expected) in [
            (vec!["auto"], "one two three four five six"),
            // `auto` fills what is left, where it is written.
            (vec!["auto", "a/map"], "one two three four five map"),
            (
                vec!["a/map", "AUTO", "a/kite"],
                "map one two three four kite",
            ),
            (vec!["auto", "a/map", "auto"], "one two three four five map"),
            // A busy project stays where the person wrote it.
            (vec!["auto", "Octo-Hero/Two"], "one three four five six two"),
            (
                vec!["octo-hero/seven", "auto"],
                "seven one two three four five",
            ),
            // Twice the same is once.
            (
                vec!["a/map", "A/Map", "auto"],
                "map one two three four five",
            ),
            (vec!["a/map"], "map"),
            (
                vec!["a/b", "a/c", "a/d", "a/e", "a/f", "a/g", "a/h", "auto"],
                "b c d e f g",
            ),
            (
                vec!["auto", "a/b", "a/c", "a/d", "a/e", "a/f", "a/g", "a/h"],
                "b c d e f g",
            ),
            (vec![], ""),
        ] {
            assert_eq!(short(&entries, &recent), expected, "{entries:?}");
        }
        assert_eq!(short(&["auto", "a/map"], &recent[..2]), "one two map");

        // One that is busy keeps its commits; of another nothing is known.
        let commits = |name: &str| chosen(&[name], &recent)[0].commits;
        assert_eq!((commits("OCTO-HERO/one"), commits("a/map")), (7, 0));
    }

    #[test]
    fn a_profile_tells_its_year_and_its_days() {
        let read = parse_profile(&profile(&[]), "octo-hero").unwrap();
        assert_eq!(read.created, 2019);
        let days: Vec<(&str, u8, u32)> = read
            .days
            .iter()
            .map(|day| (day.date.as_str(), day.weekday, day.count))
            .collect();
        let expected = [
            ("2026-12-26", 6, 4),
            ("2026-12-27", 0, 0),
            ("2026-12-28", 1, 12),
        ];
        assert_eq!(days, expected);
        assert!(read.recent.is_empty());
    }

    #[test]
    fn languages_add_up_across_repositories() {
        let repository = |stars: u32, languages: &[(&str, u64)]| {
            let edges: Vec<Value> = languages
                .iter()
                .map(|(name, size)| json!({ "size": size, "node": { "name": name } }))
                .collect();
            json!({ "stargazerCount": stars, "languages": { "edges": edges } })
        };
        let nodes = [
            repository(3, &[("Rust", 500), ("Shell", 20)]),
            repository(0, &[]),
            repository(40, &[("Python", 900), ("Rust", 5_000_000_000), ("C", 20)]),
        ];
        let read = parse_owned(&page("repositories", &nodes, true), "octo-hero").unwrap();
        assert_eq!(read.next.as_deref(), Some("abc"));
        let (stars, languages) = add_up(&read.entries);
        assert_eq!(stars, 43);
        let found: Vec<(&str, u64)> = languages
            .iter()
            .map(|language| (language.name.as_str(), language.bytes))
            .collect();
        let expected = [
            ("Rust", 5_000_000_500),
            ("Python", 900),
            ("C", 20),
            ("Shell", 20),
        ];
        assert_eq!(found, expected);
        let last = parse_owned(&page("repositories", &nodes, false), "octo-hero").unwrap();
        assert_eq!(last.next, None);
    }

    #[test]
    fn merged_this_week_counts_seven_whole_days() {
        let merged = [
            Some("2026-12-30T00:00:00Z"),
            Some("2026-12-29T23:59:59Z"),
            Some("2026-12-27T12:00:00Z"),
            Some("2026-12-23T00:00:00Z"),
            Some("2026-12-22T23:59:59Z"),
            None,
        ];
        let pulls = merged.map(|time| PullRequest::new([].into_iter(), "", [].into_iter(), time));
        let today = day_number("2026-12-30").unwrap();
        assert_eq!(merged_week(&pulls, today), 3);
    }

    #[test]
    fn a_missing_project_is_an_error_that_names_it() {
        let gone = json!({
            "data": { "repository": null },
            "errors": [{ "type": "NOT_FOUND", "path": ["repository"] }],
        });
        let private = json!({ "data": { "repository": repository("a/b", true, 0) } });
        for answer in [gone, private] {
            let error = parse_project(&answer, "paper-guild/ghost").unwrap_err();
            let message = error.to_string();
            assert!(
                message.starts_with("GitHub has no public project named \"paper-guild/ghost\""),
                "{message}"
            );
        }
        // It is one wherever it is written, also after the six that are shown.
        let mut entries = list(&["auto", "a/b", "a/c", "a/d", "a/e", "a/f", "a/g"]);
        for at in [0, 1, 7] {
            entries.insert(at, "paper-guild/ghost".to_owned());
            // Another that the last snapshot had does not excuse it.
            let known = BTreeMap::from([("a/ghost".to_owned(), "tower".to_owned())]);
            let error = choose(&entries, &[], &known, find).unwrap_err();
            let named = matches!(&error, CollectError::ProjectNotFound(n) if n.ends_with("ghost"));
            assert!(named, "{error}");
            entries.remove(at);
        }
    }

    #[test]
    fn a_project_that_vanished_is_left_out_and_told() {
        let known = |name: &str| BTreeMap::from([(name.to_owned(), "tower".to_owned())]);
        let ghost = "paper-guild/ghost";
        let recent = [find("a/b").unwrap()];
        // In whatever case GitHub wrote it.
        for known in [known(ghost), known("Paper-Guild/Ghost")] {
            let entries = list(&["a/map", ghost, "auto"]);
            let (chosen, gone) = choose(&entries, &recent, &known, find).unwrap();
            assert_eq!(names(&chosen), ["a/map", "a/b"]);
            assert_eq!(gone, [ghost]);
        }
        // The game goes on without projects.
        let alone = choose(&list(&[ghost]), &recent, &known(ghost), find).unwrap();
        assert_eq!(alone, (vec![], list(&[ghost])));
        // Any other trouble with it is no reason to leave it out.
        let fails = |_: &str| Err(CollectError::GhMissing);
        let error = choose(&list(&[ghost]), &recent, &known(ghost), fails).unwrap_err();
        assert!(matches!(error, CollectError::GhMissing));
    }

    #[test]
    fn an_old_name_is_told_with_the_one_of_now() {
        let shown = ["a/new", "a/known"].map(|name| find(name).unwrap());
        let recent = [find("a/busy").unwrap()];
        let known = |old: &[(&str, &str)]| {
            let all = [("a/busy", "hold"), ("a/known", "hold")];
            let all = all.iter().chain(old);
            all.map(|&(name, place)| (name.to_owned(), place.to_owned()))
                .collect::<BTreeMap<_, _>>()
        };
        let pair = |old: &str, new: &str| (old.to_owned(), new.to_owned());
        // GitHub answers to the old names with the new one.
        let redirect = |name: &str| match name {
            "A/Old" | "a/old" => find("a/new"),
            "a/lost" => find("a/found"),
            "a/busy" | "a/known" => panic!("{name} is asked for"),
            "a/down" => Err(CollectError::GhMissing),
            name => find(name),
        };
        let told = |moved, unsure: &[&str], kept: &[&str]| {
            let names = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
            Changes {
                gone: Vec::new(),
                moved,
                unsure: names(unsure),
                kept: names(kept),
            }
        };
        let found = |old| renamed(&shown, &recent, &known(old), redirect);
        let new = || told(vec![pair("a/old", "a/new")], &[], &["a/busy"]);
        // The name with a place first, however the configuration writes it, and then no other.
        let old = [("A/Old", ""), ("a/lost", ""), ("a/old", "tower")];
        assert_eq!(found(&old), new());
        // One that has no place yet may be an old one too.
        let old = [("a/new", ""), ("a/old", "tower")];
        assert_eq!(found(&old), new());
        // Also one that is not shown, so that it is not asked about again.
        let old = [("a/lost", "tower"), ("paper-guild/ghost", "tower")];
        let lost = || vec![pair("a/lost", "a/found")];
        assert_eq!(found(&old), told(lost(), &[], &["a/busy"]));
        // A question that fails does not stop the others.
        let old = [("a/down", "hold"), ("a/old", "tower")];
        assert_eq!(found(&old), new());
        let old = [("a/down", "hold"), ("a/lost", "tower")];
        // It is kept to be asked about again.
        let kept = ["a/busy", "a/down"];
        assert_eq!(found(&old), told(lost(), &["a/new"], &kept));
        // When each one shown has a place nobody asks.
        let nobody = |name: &str| panic!("{name} is asked for");
        let old = known(&[("a/old", "tower")]);
        let found = renamed(&shown[1..], &recent, &old, nobody);
        assert_eq!(found, told(vec![], &[], &["a/busy"]));
    }

    #[test]
    fn a_missing_account_is_an_error_that_names_it() {
        let answer = json!({ "data": { "user": null }, "errors": [{ "type": "NOT_FOUND" }] });
        let error = parse_profile(&answer, "octo-nobody").err().unwrap();
        assert!(matches!(&error, CollectError::AccountNotFound(login) if login == "octo-nobody"));
        assert!(error.to_string().contains("no user named octo-nobody"));
    }

    #[test]
    fn private_pull_requests_are_left_out_and_every_page_is_read() {
        let nodes = [
            pull("2026-01-01T00:00:00Z", false),
            pull("2025-01-01T00:00:00Z", true),
        ];
        let read = parse_pulls(&page("pullRequests", &nodes, true), "octo-hero").unwrap();
        assert_eq!(read.next.as_deref(), Some("abc"));
        assert_eq!(read.entries.len(), 1);
        let found = agents::count(&read.entries);
        let found: Vec<&str> = found.iter().map(|usage| usage.agent.as_str()).collect();
        assert_eq!(found, ["claude", "cursor"]);
        let last = parse_pulls(&page("pullRequests", &nodes, false), "octo-hero").unwrap();
        assert_eq!(last.next, None);
    }

    #[test]
    fn reading_stops_at_the_pull_requests_older_than_the_agents() {
        let nodes = [
            pull("2023-01-01T00:00:00Z", false),
            pull("2022-12-31T23:59:59Z", false),
        ];
        let read = parse_pulls(&page("pullRequests", &nodes, true), "octo-hero").unwrap();
        assert_eq!((read.entries.len(), read.next), (1, None));
    }

    #[test]
    fn an_unexpected_answer_is_an_error() {
        let answer = json!({ "data": { "user": { "createdAt": 7 } } });
        for error in [
            parse_profile(&answer, "octo-hero").err().unwrap(),
            parse_profile(&json!({}), "octo-hero").err().unwrap(),
            parse_pulls(&answer, "octo-hero").err().unwrap(),
            parse_owned(&answer, "octo-hero").err().unwrap(),
        ] {
            let message = error.to_string();
            assert!(
                message.starts_with("unexpected GitHub response for octo-hero: /data/user"),
                "{message}"
            );
        }
    }

    #[test]
    fn only_a_missing_account_or_project_passes_as_not_found() {
        let read = |query, data: Value| {
            let errors = json!([{ "type": "NOT_FOUND", "message": "Could not resolve" }]);
            let stdout = json!({ "data": data, "errors": errors }).to_string();
            answer("octo-hero", query, false, stdout.as_bytes(), b"gh: failed")
        };
        assert!(read(PROFILE, json!({ "user": null })).is_ok());
        assert!(read(PROJECT, json!({ "repository": null })).is_ok());
        // Something else is missing, so the rest is not the whole answer.
        let whole = page("pullRequests", &[], false)["data"].clone();
        for error in [
            read(PULL_REQUESTS, whole).unwrap_err(),
            read(
                PROJECT,
                json!({ "repository": repository("a/b", false, 0) }),
            )
            .unwrap_err(),
            read(PROFILE, Value::Null).unwrap_err(),
        ] {
            assert!(matches!(error, CollectError::GhFailed { .. }), "{error}");
        }
    }

    #[test]
    fn an_error_about_all_a_person_does_tells_its_kind_alone() {
        let told = |query, stdout: &str| {
            let stderr = b"gh: `secret-guild` forbids this token";
            let error = answer("octo-hero", query, false, stdout.as_bytes(), stderr).unwrap_err();
            error.to_string()
        };
        let words = "`secret-guild` forbids this token";
        let forbidden = json!({ "data": null, "errors": [
            { "type": "FORBIDDEN", "message": words },
            { "type": "FORBIDDEN", "message": words },
            { "message": words },
        ] });
        let refused = json!({ "message": words, "status": "401" });
        let start = "gh api failed while reading octo-hero: ";
        for query in [PROFILE, PULL_REQUESTS] {
            for (answer, kind) in [
                (&forbidden, "GitHub answered FORBIDDEN, an unnamed error"),
                (&refused, "GitHub answered HTTP 401"),
            ] {
                assert_eq!(told(query, &answer.to_string()), format!("{start}{kind}"));
            }
            // Without an answer the words are those of gh.
            assert_eq!(told(query, ""), format!("{start}gh: {words}"));
        }
        // These two speak only of what is public, or of what the person wrote.
        for query in [PROJECT, OWNED] {
            assert_eq!(
                told(query, &forbidden.to_string()),
                format!("{start}gh: {words}")
            );
        }
    }

    /// Asks a GitHub that has these troubles, one a try, and then answers. Tells how it ended, how
    /// many times it was asked and the waits between.
    fn insist_on(troubles: &[bool]) -> (Result<(), CollectError>, usize, Vec<u64>) {
        let (mut tries, mut waits) = (0, Vec::new());
        let attempt = || {
            tries += 1;
            let failed = |&passing| {
                (
                    CollectError::AccountNotFound(format!("try {tries}")),
                    passing,
                )
            };
            troubles.get(tries - 1).map(failed).map_or(Ok(()), Err)
        };
        let ended = insist(attempt, |seconds| waits.push(seconds));
        (ended, tries, waits)
    }

    #[test]
    fn a_trouble_that_passes_does_not_stop_the_reading() {
        for (troubles, tries) in [(&[][..], 1), (&[true], 2), (&[true, true], 3)] {
            let (ended, asked, waits) = insist_on(troubles);
            assert!(ended.is_ok());
            assert_eq!((asked, &waits[..]), (tries, &WAITS[..tries - 1]));
        }
    }

    #[test]
    fn a_trouble_that_stays_is_told_after_three_tries() {
        let (ended, asked, waits) = insist_on(&[true; 9]);
        assert!(ended.unwrap_err().to_string().contains("try 3"));
        assert_eq!((asked, &waits[..]), (3, &WAITS[..]));
        assert!(waits[0] < waits[1] && waits.iter().sum::<u64>() < 60);
    }

    #[test]
    fn a_trouble_that_cannot_pass_is_told_at_once() {
        for (troubles, tries) in [(&[false][..], 1), (&[true, false], 2)] {
            let (ended, asked, waits) = insist_on(troubles);
            assert!(ended.is_err());
            assert_eq!((asked, waits.len()), (tries, tries - 1));
        }
    }

    #[test]
    fn only_the_troubles_of_github_and_of_the_network_may_pass() {
        let failed = |errors: Value| json!({ "data": null, "errors": errors }).to_string();
        let wrong = "Something went wrong while executing your query";
        let dial = "Post \"https://api.github.com/graphql\": dial tcp: i/o timeout";
        for (stdout, stderr) in [
            (String::new(), dial),
            (String::new(), "error connecting to api.github.com"),
            (String::new(), "malformed HTTP response"),
            ("<html>Unicorn!</html>".to_owned(), "gh: HTTP 502"),
            // Cut short, with nothing said about it.
            ("{\"data\": {".to_owned(), ""),
            (
                json!({ "message": "Server Error", "status": "503" }).to_string(),
                "gh: Server Error (HTTP 503)",
            ),
            (failed(json!([{ "message": wrong }])), wrong),
            (failed(json!([{ "type": "INTERNAL" }])), "gh: internal"),
        ] {
            assert!(passes(stdout.as_bytes(), stderr.as_bytes()), "{stderr}");
        }

        let secondary = "gh: You have exceeded a secondary rate limit";
        let refused = |status: &str| json!({ "message": "No", "status": status }).to_string();
        for (stdout, stderr) in [
            (refused("401"), "gh: Bad credentials (HTTP 401)"),
            (refused("403"), "gh: Resource not accessible (HTTP 403)"),
            ("<html></html>".to_owned(), "gh: HTTP 403"),
            (refused("429"), "gh: Too many requests (HTTP 429)"),
            (String::new(), secondary),
            (failed(json!([{ "message": secondary }])), secondary),
            (failed(json!([{ "type": "RATE_LIMITED" }])), "gh: wait"),
            (failed(json!([{ "type": "FORBIDDEN" }])), "gh: no"),
            (
                failed(json!([{ "message": wrong }, { "type": "NOT_FOUND" }])),
                "gh: no",
            ),
            (
                failed(json!([{ "extensions": { "code": "undefinedField" } }])),
                "gh: no field",
            ),
            // An answer without a word about what is wrong.
            ("{}".to_owned(), ""),
        ] {
            assert!(!passes(stdout.as_bytes(), stderr.as_bytes()), "{stderr}");
        }
    }

    #[test]
    fn what_github_leaves_out_does_not_stop_the_reading() {
        let rust = json!({ "size": 5, "node": { "name": "Rust" } });
        let nodes = [
            Value::Null,
            json!({ "stargazerCount": 1, "languages": null }),
            json!({ "stargazerCount": 2, "languages": { "edges": null } }),
            json!({ "stargazerCount": 3, "languages": { "edges": [null, rust] } }),
        ];
        let read = parse_owned(&page("repositories", &nodes, false), "octo-hero").unwrap();
        let (stars, languages) = add_up(&read.entries);
        assert_eq!((stars, languages.len(), languages[0].bytes), (6, 1, 5));

        let whole = pull("2026-01-01T00:00:00Z", false);
        let without = |key: &str, value: Value| {
            let mut pull = whole.clone();
            pull[key] = value;
            pull
        };
        let nodes = [
            Value::Null,
            without("reviews", Value::Null),
            without("reviews", json!({ "nodes": [null] })),
            without("commits", json!({ "nodes": null })),
        ];
        let read = parse_pulls(&page("pullRequests", &nodes, true), "octo-hero").unwrap();
        assert_eq!(agents::count(&read.entries)[0].pull_requests, 3);
        assert_eq!(read.next.as_deref(), Some("abc"));

        let info = json!({ "hasNextPage": false, "endCursor": null });
        let empty = json!({ "pageInfo": info, "nodes": null });
        let empty = json!({ "data": { "user": { "pullRequests": empty, "repositories": empty } } });
        assert!(parse_pulls(&empty, "octo-hero").unwrap().entries.is_empty());
        assert!(parse_owned(&empty, "octo-hero").unwrap().entries.is_empty());
    }

    #[test]
    #[ignore = "reads the profile named in GIT_DUNGEON_LOGIN into out/profile.json"]
    fn read_a_profile() {
        let login = env::var("GIT_DUNGEON_LOGIN").expect("GIT_DUNGEON_LOGIN names no login");
        let (snapshot, _) = collect(&login, &list(&[AUTO]), &BTreeMap::new()).unwrap();
        fs::create_dir_all("out").unwrap();
        let written = serde_json::to_string_pretty(&snapshot).unwrap();
        fs::write("out/profile.json", written).unwrap();
    }
}
