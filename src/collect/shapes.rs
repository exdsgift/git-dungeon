//! The shapes of GitHub's answers, as the queries select them.

use crate::data::{Day, Repo};
use serde::{Deserialize, Deserializer};

/// The entries of a list that are there. GitHub may answer null for the list or for any of them.
fn present<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let list = Option::<Vec<Option<T>>>::deserialize(deserializer)?;
    Ok(list.into_iter().flatten().flatten().collect())
}

/// A list as every query selects it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", bound = "T: Deserialize<'de>")]
pub struct List<T> {
    pub page_info: PageInfo,
    #[serde(deserialize_with = "present")]
    pub nodes: Vec<T>,
}

/// Where a page of a list ends.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

impl PageInfo {
    pub fn next(self) -> Option<String> {
        self.end_cursor.filter(|_| self.has_next_page)
    }
}

/// The entries of a nested list.
#[derive(Deserialize)]
#[serde(bound = "T: Deserialize<'de>")]
pub struct Nodes<T> {
    #[serde(deserialize_with = "present")]
    pub nodes: Vec<T>,
}

/// How long a list is.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Total {
    pub total_count: u32,
}

/// A thing of which only the name matters.
#[derive(Deserialize)]
pub struct Named {
    pub name: String,
}

/// An account, as `PROFILE` selects it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub created_at: String,
    pub year: Year,
    pub lately: Lately,
}

/// The contributions of the last year.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Year {
    pub contribution_calendar: Calendar,
}

/// The calendar anyone sees on the profile.
#[derive(Deserialize)]
pub struct Calendar {
    pub weeks: Vec<Week>,
}

/// A column of the calendar.
#[derive(Deserialize)]
pub struct Week {
    pub days: Vec<Day>,
}

/// The commits of the last `LATELY` days.
#[derive(Deserialize)]
pub struct Lately {
    pub projects: Vec<Committed>,
}

/// The commits to one repository.
#[derive(Deserialize)]
pub struct Committed {
    pub commits: Total,
    pub repository: Repository,
}

/// A repository, as `PROFILE` and `PROJECT` select it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repository {
    pub name: String,
    pub is_private: bool,
    pub stargazer_count: u32,
    pub primary_language: Option<Named>,
    pub issues: Total,
}

impl Repository {
    pub fn with(self, commits: u32) -> Repo {
        Repo {
            name: self.name,
            language: self.primary_language.map(|language| language.name),
            stars: self.stargazer_count,
            issues: self.issues.total_count,
            commits,
        }
    }
}

/// A repository of the account's own, as `OWNED` selects it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Owned {
    pub stargazer_count: u32,
    pub languages: Option<Edges>,
}

/// The languages of a repository.
#[derive(Deserialize)]
pub struct Edges {
    #[serde(deserialize_with = "present")]
    pub edges: Vec<Written>,
}

/// How many bytes of a repository are in one language.
#[derive(Deserialize)]
pub struct Written {
    pub size: u64,
    pub node: Named,
}

/// A pull request.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pull {
    pub created_at: String,
    pub merged_at: Option<String>,
    pub body: String,
    pub head_ref_name: String,
    pub repository: Privacy,
    pub commits: Nodes<PullCommit>,
    pub reviews: Option<Nodes<Review>>,
}

/// Whether the repository a pull request is for is private.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Privacy {
    pub is_private: bool,
}

/// A commit's place in a pull request.
#[derive(Deserialize)]
pub struct PullCommit {
    pub commit: Commit,
}

/// A commit's message, trailers included.
#[derive(Deserialize)]
pub struct Commit {
    pub message: String,
}

/// A review of a pull request.
#[derive(Deserialize)]
pub struct Review {
    pub author: Option<Author>,
}

/// The account that wrote a review.
#[derive(Deserialize)]
pub struct Author {
    pub login: String,
}
