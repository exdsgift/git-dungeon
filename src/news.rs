//! What happened since the last game, as plain facts: which of them a game tells, and what the next one
//! compares with.

use crate::agents::{self, hearts};
use crate::config::Config;
use crate::data::{Repo, Snapshot, Usage, day_number};
use crate::screen::{Letter, Library, List, Of, Room};
use crate::show::{Slide, room_in};
use crate::story::fight::{Chapter, chapter};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The most that a game tells.
const MOST: usize = 2;
/// The streaks that are news.
const STREAKS: [u32; 4] = [7, 30, 100, 365];
/// The days a best day is the best of.
const WEEKS: i64 = 8 * 7;

/// Something that happened. A project is told by its position among those shown, an agent by its id, and
/// what they are now is in the snapshot.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// Yesterday had more contributions than any other day of the last eight weeks.
    BestDay,
    /// Nobody had ever seen this project.
    Project(usize),
    /// The streak has reached so many days.
    Streak(u32),
    /// The person was on the floor `from`.
    Floor {
        from: u32,
    },
    /// The person's level was `from`.
    Level {
        from: u32,
    },
    AgentLevel {
        agent: String,
        from: u32,
    },
    /// The agent has another heart.
    Heart(String),
    /// Issues of this project were closed.
    Issue(usize),
    /// This project got stars.
    Star(usize),
}

/// What the games of a day compare with, and what those of another day will. Without a number nobody
/// can say what is new, so a file that lacks one is as good as none.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Seen {
    /// The day of the reading, as `YYYY-MM-DD`.
    day: String,
    /// What was seen before that day, if anybody was looking.
    before: Option<Marks>,
    /// What was seen until now, that day too.
    after: Marks,
}

/// What some games showed. What is still to be told of an agent or of a project stays as it was before.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
struct Marks {
    floor: u32,
    level: u32,
    streak: u32,
    /// Those of the last reading, by id.
    agents: BTreeMap<String, Agent>,
    /// Those of the last reading, as they were when a game last showed them, by name.
    projects: BTreeMap<String, Project>,
    /// Those of the last reading whose place nobody has seen yet, by name.
    new: BTreeSet<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Agent {
    level: u32,
    hearts: u8,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Project {
    stars: u32,
    issues: u32,
}

/// What one game tells.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// All the projects in it, by position.
    projects: BTreeSet<usize>,
    pub(crate) news: Vec<News>,
    /// The screen that tells each, by its position among those of the game.
    pub(crate) screens: Vec<usize>,
}

impl Snapshot {
    /// Gives what `seen` has by an old name to the one of now.
    pub fn rename(&mut self, moved: &[(String, String)]) {
        let Some(Seen { before, after, .. }) = &mut self.seen else {
            return;
        };
        for marks in before.iter_mut().chain([after]) {
            for (old, name) in moved {
                if let Some(seen) = marks.projects.remove(old) {
                    marks.projects.entry(name.clone()).or_insert(seen);
                }
                if marks.new.remove(old) {
                    marks.new.insert(name.clone());
                }
            }
        }
    }

    /// Goes on from what the games before this one left in `seen`. What there is to compare with changes
    /// with the day of the reading alone, so all the games of a day have the same news. `new` are the
    /// names of the projects nobody had ever seen.
    pub fn compare(&mut self, new: BTreeSet<String>) {
        let mut seen = match self.seen.take() {
            Some(seen) if seen.day == self.collected => seen,
            earlier => {
                let before = earlier.map(|seen| seen.after);
                Seen {
                    day: self.collected.clone(),
                    after: before.clone().unwrap_or_default(),
                    before,
                }
            }
        };
        for marks in seen.before.iter_mut().chain([&mut seen.after]) {
            marks.new.extend(new.iter().cloned());
        }
        self.seen = Some(seen);
    }

    /// Notes what `games` showed, which are all those of a run. What none of them told of a project or of
    /// an agent waits for a game that can, as one piece of news however long it takes, and is dropped
    /// with whom it is about. The rest is lost.
    pub fn remember(&mut self, games: &[Told]) {
        let mut waiting = facts(self);
        waiting.retain(|one| !games.iter().any(|game| game.news.contains(one)));
        let come = self.come();
        let Some(Seen { before, after, .. }) = &mut self.seen else {
            return;
        };
        // One that is not in the reading may be private now, and the file is public.
        let is_read = |name: &String| self.repos.iter().any(|repo| repo.name == *name);
        for marks in before.iter_mut().chain([&mut *after]) {
            marks.projects.retain(|name, _| is_read(name));
            marks.new.retain(is_read);
        }
        (after.floor, after.level, after.streak) = (come.floor, come.level, come.streak);
        let agent = |used: &Usage| {
            let id = &used.agent;
            let (level, hearts) = (come.agent(id), hearts(used.merged));
            let mut seen = after.agents.remove(id).unwrap_or(Agent { level, hearts });
            let rose = |one: &News| matches!(one, News::AgentLevel { agent, .. } if agent == id);
            if !waiting.iter().any(rose) {
                seen.level = level;
            }
            if !waiting.contains(&News::Heart(id.clone())) {
                seen.hearts = hearts;
            }
            (id.clone(), seen)
        };
        after.agents = self.agents.iter().map(agent).collect();
        after.new.retain(|name| {
            let at = self.repos.iter().position(|repo| repo.name == *name);
            at.is_some_and(|at| waiting.contains(&News::Project(at)))
        });
        for (at, repo) in self.repos.iter().enumerate() {
            if !games.iter().any(|game| game.projects.contains(&at)) {
                continue;
            }
            let (stars, issues) = (repo.stars, repo.issues);
            let seen = after.projects.entry(repo.name.clone());
            let seen = seen.or_insert(Project { stars, issues });
            if !waiting.contains(&News::Star(at)) {
                seen.stars = stars;
            }
            if !waiting.contains(&News::Issue(at)) {
                seen.issues = issues;
            }
        }
    }
}

/// All there is to tell, what matters most first.
fn facts(snapshot: &Snapshot) -> Vec<News> {
    let Some(Seen {
        before: Some(before),
        ..
    }) = &snapshot.seen
    else {
        return Vec::new();
    };
    let come = snapshot.come();
    let repos = || snapshot.repos.iter().enumerate();
    // The projects of which this is true of what they are and what they were.
    let changed = |is_news: fn(&Repo, &Project) -> bool| {
        let known =
            repos().filter_map(|(at, repo)| Some((at, repo, before.projects.get(&repo.name)?)));
        known.filter_map(move |(at, repo, then)| is_news(repo, then).then_some(at))
    };
    let agents = || {
        let known = snapshot.agents.iter();
        known.filter_map(|used| Some((used, before.agents.get(&used.agent)?)))
    };

    let mut facts = Vec::new();
    facts.extend(is_best(snapshot).then_some(News::BestDay));
    let unseen = repos().filter(|(_, repo)| before.new.contains(&repo.name));
    facts.extend(unseen.map(|(at, _)| News::Project(at)));
    let reached = |days: &u32| before.streak < *days && *days <= come.streak;
    facts.extend(STREAKS.into_iter().rfind(reached).map(News::Streak));
    if come.floor > before.floor {
        facts.push(News::Floor { from: before.floor });
    }
    if come.level > before.level {
        facts.push(News::Level { from: before.level });
    }
    let risen = agents().filter(|(used, then)| come.agent(&used.agent) > then.level);
    facts.extend(risen.map(|(used, then)| News::AgentLevel {
        agent: used.agent.clone(),
        from: then.level,
    }));
    let loved = agents().filter(|(used, then)| hearts(used.merged) > then.hearts);
    facts.extend(loved.map(|(used, _)| News::Heart(used.agent.clone())));
    facts.extend(changed(|now, then| now.issues < then.issues).map(News::Issue));
    facts.extend(changed(|now, then| now.stars > then.stars).map(News::Star));
    facts
}

/// Whether the day before the reading is the best of the last eight weeks: as in the fight, it is the
/// first of those with as many contributions.
fn is_best(snapshot: &Snapshot) -> bool {
    let Some(today) = day_number(&snapshot.collected) else {
        return false;
    };
    let (mut yesterday, mut others) = (0, 0);
    for day in &snapshot.days {
        match day_number(&day.date).map(|date| today - date) {
            Some(1) => yesterday = day.count,
            Some(2..=WEEKS) => others = others.max(day.count),
            _ => {}
        }
    }
    yesterday > others
}

/// What was seen before the day of the reading.
fn before(snapshot: &Snapshot) -> Option<&Marks> {
    snapshot.seen.as_ref()?.before.as_ref()
}

/// The stars a project had when a game last showed it.
pub fn stars_before(snapshot: &Snapshot, project: usize) -> Option<u32> {
    let seen = before(snapshot)?
        .projects
        .get(&snapshot.repos[project].name)?;
    Some(seen.stars)
}

/// The hearts an agent had when a game last told of them.
pub fn hearts_before(snapshot: &Snapshot, agent: &str) -> Option<u8> {
    Some(before(snapshot)?.agents.get(agent)?.hearts)
}

/// `snapshot` as it was before some of its news, for a screen where numbers go up. The hearts are not in it.
pub fn undone(snapshot: &Snapshot, news: &[News]) -> Snapshot {
    let (mut undone, mut come) = (snapshot.clone(), snapshot.come());
    for one in news {
        match one {
            News::Level { from } => come.level = *from,
            News::Streak(_) => {
                come.streak = before(snapshot).map_or(come.streak, |seen| seen.streak)
            }
            News::AgentLevel { agent, from } => {
                come.agents.insert(agent.clone(), *from);
            }
            _ => {}
        }
    }
    undone.progress = Some(come);
    undone
}

/// What the game of a turn tells on these screens, among what they have a place for. One that was asked
/// for by its name tells nothing.
pub fn told(
    slides: &[Slide],
    turn: u64,
    config: &Config,
    library: &Library,
    snapshot: &Snapshot,
) -> Told {
    let pals = agents::choose(&config.agents, &snapshot.agents);
    let pals = pals.expect("the configuration names no unknown agent");
    // By itself the party turns all its pages, and in a game each turn has the next one.
    let page = |per_page: usize| match pals.chunks(per_page) {
        _ if slides.len() == 1 => &pals[..],
        mut pages => pages
            .nth((turn % pages.len().max(1) as u64) as usize)
            .unwrap_or(&[]),
    };
    let first = |what: &dyn Fn(&Slide) -> bool| slides.iter().position(what);
    let screen = |one: &News| match one {
        // The foe sleeps in a week of rest, also when it is asked for by name.
        News::BestDay => {
            let chapter = chapter(&snapshot.days, &snapshot.collected);
            let fight = first(&|slide| matches!(slide, Slide::Fight(_)));
            fight.filter(|_| chapter != Chapter::Rest)
        }
        News::Project(at) => first(
            &|slide| matches!(slide, Slide::Place { project, is_named: false, .. } if project == at),
        ),
        News::Streak(_) => first(&|slide| party(slide, library).is_some()),
        News::Level { .. } => {
            first(&|slide| party(slide, library).is_some_and(|list| says(list, "{level}")))
        }
        News::Floor { .. } => first(&|slide| room(slide, library).is_some()),
        News::AgentLevel { agent, .. } | News::Heart(agent) => first(&|slide| {
            let slot = match one {
                News::Heart(_) => "{agent.hearts}",
                _ => "{agent.level}",
            };
            let has_agent = |list: &List| page(list.per_page).iter().any(|pal| pal.id == agent);
            party(slide, library).is_some_and(|list| has_agent(list) && says_of_each(list, slot))
        }),
        News::Star(at) => {
            first(&|slide| room(slide, library).is_some_and(|(_, project)| project == *at))
        }
        // It takes a skull to beat one.
        News::Issue(at) => first(&|slide| {
            let has_skulls = |(room, project): (&Room, usize)| {
                project == *at && !room.place.map.spots(Letter::Foe).is_empty()
            };
            room(slide, library).is_some_and(has_skulls)
        }),
    };
    let told = facts(snapshot).into_iter();
    let told = told.filter_map(|one| Some((screen(&one)?, one)));
    let (screens, news) = told.take(MOST).unzip();
    let project = |slide: &Slide| match slide {
        Slide::Place { project, .. } => Some(*project),
        _ => room_in(slide, library).map(|(_, project)| project),
    };
    Told {
        projects: slides.iter().filter_map(project).collect(),
        news,
        screens,
    }
}

/// The room of a screen and the position of its project, but for one that was asked for by its name.
fn room<'a>(slide: &'a Slide, library: &'a Library) -> Option<(&'a Room, usize)> {
    match slide {
        Slide::Room { is_named: true, .. } => None,
        _ => room_in(slide, library),
    }
}

/// Whether a list writes a slot for each of its items.
fn says_of_each(list: &List, slot: &str) -> bool {
    list.item.text.iter().any(|text| text.say.contains(slot))
}

/// Whether a list writes a slot anywhere.
fn says(list: &List, slot: &str) -> bool {
    let common = &list.common;
    let texts = common.text.iter().map(|text| &text.say);
    let mut all = texts.chain(&common.count).chain([&common.title]);
    all.any(|say| say.contains(slot)) || says_of_each(list, slot)
}

/// The list of a screen, if it is one of agents.
fn party<'a>(slide: &Slide, library: &'a Library) -> Option<&'a List> {
    let Slide::List(name) = slide else {
        return None;
    };
    let list = library.lists.get(name)?;
    (list.of == Of::Agents).then_some(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::civil_date;
    use crate::show::slides;
    use News::{AgentLevel, BestDay, Floor, Heart, Issue, Level, Project as New, Star, Streak};

    /// The screens of the default game that a piece of news may be on: of one project, the first at
    /// turn 0.
    const GAME: &str = "party project fight";

    /// The day before the example was read, which is a day of its calendar.
    const EVE: &str = "2026-12-29";

    /// The example in its places, and a streak of 276 days, level 23 and floor 40 on both days.
    fn example() -> Snapshot {
        let mut snapshot = Snapshot::example();
        Config::default().settle(&Library::load(None).unwrap(), &mut snapshot);
        snapshot.advance();
        snapshot
    }

    /// The example on its day, after a game with all the projects on the eve and what `change` does to
    /// what was seen then.
    fn after(change: impl Fn(&mut Marks)) -> Snapshot {
        let mut snapshot = example();
        let day = std::mem::replace(&mut snapshot.collected, EVE.to_owned());
        snapshot.compare(BTreeSet::new());
        let all = game("room room room room room room", 0, &snapshot);
        snapshot.remember(&[all]);
        change(&mut snapshot.seen.as_mut().unwrap().after);
        snapshot.collected = day;
        snapshot.compare(BTreeSet::new());
        snapshot
    }

    fn game(show: &str, turn: u64, snapshot: &Snapshot) -> Told {
        let show: Vec<String> = show.split(' ').map(str::to_owned).collect();
        let library = Library::load(None).unwrap();
        let slides = slides(&show, turn, &library, snapshot);
        // As in a game, a list of nobody is no screen.
        let is_empty =
            |slide: &Slide| party(slide, &library).is_some() && snapshot.agents.is_empty();
        let slides: Vec<Slide> = slides.into_iter().filter(|one| !is_empty(one)).collect();
        told(&slides, turn, &Config::default(), &library, snapshot)
    }

    fn news(show: &str, turn: u64, snapshot: &Snapshot) -> Vec<News> {
        game(show, turn, snapshot).news
    }

    /// The next day, when nothing but `change` happens.
    fn next(mut snapshot: Snapshot, change: impl Fn(&mut Snapshot)) -> Snapshot {
        let day = day_number(&snapshot.collected).unwrap();
        snapshot.collected = civil_date(day + 1);
        change(&mut snapshot);
        snapshot.compare(BTreeSet::new());
        snapshot
    }

    fn project(marks: &mut Marks, at: usize) -> &mut Project {
        let name = &Snapshot::example().repos[at].name;
        marks.projects.get_mut(name).unwrap()
    }

    #[test]
    fn each_thing_that_happened_is_a_fact() {
        let agent = |id: &str| id.to_owned();
        let level = |from| AgentLevel {
            agent: agent("codex"),
            from,
        };
        type Change = fn(&mut Marks);
        let cases: [(Change, News); 10] = [
            (|marks| marks.floor = 39, Floor { from: 39 }),
            (|marks| marks.level = 21, Level { from: 21 }),
            (|marks| marks.streak = 99, Streak(100)),
            // The highest of three.
            (|marks| marks.streak = 0, Streak(100)),
            (
                |marks| marks.agents.get_mut("codex").unwrap().level = 7,
                level(7),
            ),
            (
                |marks| marks.agents.get_mut("codex").unwrap().hearts = 3,
                Heart(agent("codex")),
            ),
            (|marks| project(marks, 0).stars = 341, Star(0)),
            (|marks| project(marks, 0).stars = 0, Star(0)),
            (|marks| project(marks, 0).issues = 6, Issue(0)),
            (|marks| project(marks, 5).issues = 1, Issue(5)),
        ];
        for (change, expected) in cases {
            assert_eq!(facts(&after(change)), [expected]);
        }
        assert_eq!(facts(&after(|_| ())), []);
        // What was already there is not reached again.
        assert_eq!(facts(&after(|marks| marks.streak = 100)), []);
    }

    #[test]
    fn a_best_day_is_yesterday_above_all_the_others_of_eight_weeks() {
        let day = |ago| civil_date(day_number("2026-12-30").unwrap() - ago);
        let with = |counts: &[(i64, u32)]| {
            let mut snapshot = after(|_| ());
            snapshot.days.iter_mut().for_each(|day| day.count = 1);
            for &(ago, count) in counts {
                let day = day(ago);
                let found = snapshot.days.iter_mut().find(|one| one.date == day);
                found.unwrap().count = count;
            }
            facts(&snapshot)
        };
        assert_eq!(with(&[(1, 2)]), [BestDay]);
        // Today is not over, and nine weeks ago is long ago.
        assert_eq!(with(&[(0, 9), (1, 2), (57, 9)]), [BestDay]);
        assert_eq!(with(&[(1, 2), (56, 9)]), []);
        // As in the fight, the first of two is the best.
        assert_eq!(with(&[(1, 2), (2, 2)]), []);
        assert_eq!(with(&[]), []);
    }

    #[test]
    fn the_first_run_has_no_news_and_the_next_one_can() {
        let mut snapshot = example();
        let names = snapshot.repos.iter().map(|repo| repo.name.clone());
        let names: BTreeSet<String> = names.collect();
        snapshot.days.iter_mut().for_each(|day| day.count = 0);
        snapshot.days[366].count = 9;
        // Also a second time in the same day.
        for _ in 0..2 {
            snapshot.compare(names.clone());
            assert_eq!(facts(&snapshot), []);
            snapshot.remember(&[game(GAME, 0, &snapshot)]);
        }
        let changed = next(snapshot, |snapshot| {
            snapshot.repos[0].stars += 1;
            // Nobody has seen this one yet, so nobody knows how many it had.
            snapshot.repos[1].stars += 1;
        });
        assert_eq!(facts(&changed), [Star(0)]);
    }

    #[test]
    fn a_star_waits_until_its_project_is_in_a_game() {
        let mut snapshot = after(|marks| project(marks, 1).stars = 50);
        // The second project is in the second game.
        for turn in [0, 2, 0] {
            let told = game(GAME, turn, &snapshot);
            assert_eq!((facts(&snapshot), &told.news), (vec![Star(1)], &vec![]));
            snapshot.remember(&[told]);
            snapshot = next(snapshot, |snapshot| snapshot.repos[1].stars += 1);
        }
        let told = game(GAME, 1, &snapshot);
        assert_eq!(told.news, [Star(1)]);
        snapshot.remember(&[told]);
        assert_eq!(facts(&next(snapshot, |_| ())), []);
    }

    #[test]
    fn the_games_of_a_day_have_the_same_news() {
        let mut first = after(|marks| {
            marks.level = 22;
            project(marks, 0).stars = 341;
        });
        first.compare(BTreeSet::from(["paper-guild/atlas".to_owned()]));
        let expected = [Level { from: 22 }, Star(0)];
        let told = game(GAME, 0, &first);
        assert_eq!(told.news, expected);
        first.remember(&[told]);
        let text = serde_json::to_string(&first).unwrap();

        // The third game has the new project, which was new only in the first run of the day.
        for (turn, news) in [
            (0, &expected[..]),
            (2, &[New(2), Level { from: 22 }]),
            (0, &expected),
        ] {
            let mut again: Snapshot = serde_json::from_str(&text).unwrap();
            again.advance();
            again.compare(BTreeSet::new());
            let told = game(GAME, turn, &again);
            assert_eq!(told.news, news, "{turn}");
            again.remember(&[told]);
            if turn == 0 {
                assert_eq!(serde_json::to_string(&again).unwrap(), text);
            }
        }
        // Its place was not in the first one.
        assert_eq!(facts(&next(first, |_| ())), [New(2)]);
    }

    /// All there can be, with the first project.
    fn everything() -> Snapshot {
        let mut snapshot = after(|marks| {
            (marks.floor, marks.level, marks.streak) = (39, 22, 99);
            *marks.agents.get_mut("claude").unwrap() = Agent {
                level: 14,
                hearts: 4,
            };
            *project(marks, 0) = Project {
                stars: 1,
                issues: 99,
            };
        });
        let days = snapshot.days.len();
        snapshot.days[days - 2].count = 999;
        let name = snapshot.repos[0].name.clone();
        snapshot.compare(BTreeSet::from([name]));
        snapshot
    }

    #[test]
    fn a_game_tells_two_at_most_the_first_in_order() {
        let mut snapshot = everything();
        let agent = || "claude".to_owned();
        let all = [
            BestDay,
            New(0),
            Streak(100),
            Floor { from: 39 },
            Level { from: 22 },
            AgentLevel {
                agent: agent(),
                from: 14,
            },
            Heart(agent()),
            Issue(0),
            Star(0),
        ];
        assert_eq!(facts(&snapshot), all);
        let told = game(GAME, 0, &snapshot);
        assert_eq!(told.news, all[..2]);
        snapshot.remember(&[told]);
        // The others are lost, but for those of an agent and of a project.
        let quiet = |snapshot: &mut Snapshot| {
            snapshot.days.iter_mut().for_each(|day| day.count = 0);
        };
        snapshot = next(snapshot, quiet);
        assert_eq!(facts(&snapshot), all[5..]);
        for two in [&all[5..7], &all[7..]] {
            let told = game(GAME, 0, &snapshot);
            assert_eq!(told.news, two);
            snapshot.remember(&[told]);
            snapshot = next(snapshot, quiet);
        }
        assert_eq!(facts(&snapshot), []);
    }

    #[test]
    fn a_game_tells_only_what_it_has_a_screen_for() {
        let snapshot = everything();
        let kinds = |show, turn, snapshot: &Snapshot| {
            let all = news(show, turn, snapshot).into_iter();
            all.map(|one| format!("{one:?}")[..4].to_owned())
                .collect::<Vec<_>>()
                .join(" ")
        };
        for (show, turn, expected) in [
            ("title chart spells", 0, ""),
            ("fight", 0, "Best"),
            ("place title", 0, "Proj"),
            ("place title", 1, ""),
            ("party title", 0, "Stre Leve"),
            // The page of the agent is another one.
            ("party title", 1, "Stre Leve"),
            ("room title", 0, "Floo Issu"),
            ("room title", 1, "Floo"),
        ] {
            assert_eq!(kinds(show, turn, &snapshot), expected, "{show} {turn}");
        }

        // Nothing but a heart, on the first of three pages.
        let heart = after(|marks| marks.agents.get_mut("claude").unwrap().hearts = 4);
        for (show, turn, expected) in [
            ("party title", 0, "Hear"),
            ("party title", 1, ""),
            ("party title", 3, "Hear"),
            // By itself the party has them all.
            ("party", 1, "Hear"),
        ] {
            assert_eq!(kinds(show, turn, &heart), expected, "{show} {turn}");
        }

        // Nobody in the party, so there is no such screen.
        let mut alone = everything();
        alone.agents.clear();
        assert_eq!(kinds("party title", 0, &alone), "");
        // The foe sleeps in a week of rest, whatever its best day was.
        let mut rest = after(|_| ());
        rest.days.iter_mut().for_each(|day| day.count = 4);
        let days = rest.days.len();
        rest.days[days - 8..]
            .iter_mut()
            .for_each(|day| day.count = 0);
        rest.days[days - 2].count = 5;
        assert_eq!(facts(&rest), [BestDay]);
        for show in ["fight", "bug"] {
            assert_eq!(kinds(show, 0, &rest), "", "{show}");
        }
    }

    #[test]
    fn a_project_in_any_picture_of_a_run_is_seen() {
        let mut snapshot = after(|marks| {
            for at in 0..3 {
                project(marks, at).stars = 1;
            }
        });
        // Each picture compares with the same values, and one has the place without the room.
        let games = [("room title", 0), ("place title", 1), ("room title", 0)];
        let games = games.map(|(show, turn)| game(show, turn, &snapshot));
        let news = games.each_ref().map(|game| game.news.len());
        assert_eq!(news, [1, 0, 1]);
        snapshot.remember(&games);
        assert_eq!(facts(&next(snapshot, |_| ())), [Star(1), Star(2)]);
    }

    #[test]
    fn an_agent_waits_for_its_page_and_tells_the_whole_rise_once() {
        let mut snapshot = after(|marks| {
            *marks.agents.get_mut("cursor").unwrap() = Agent {
                level: 2,
                hearts: 1,
            };
        });
        let cursor = || "cursor".to_owned();
        let rise = |level| {
            let agent = cursor();
            [AgentLevel { agent, from: level }, Heart(cursor())]
        };
        // It is on the second page of three, and rises again while the others are shown.
        for (turn, pull_requests) in [(0, 25), (2, 36)] {
            let told = game(GAME, turn, &snapshot);
            assert_eq!((facts(&snapshot), &told.news), (rise(2).into(), &vec![]));
            snapshot.remember(&[told]);
            snapshot = next(snapshot, |snapshot| {
                snapshot.agents[3].pull_requests = pull_requests;
                snapshot.agents[3].merged = pull_requests;
                snapshot.advance();
            });
        }
        let told = game(GAME, 1, &snapshot);
        assert_eq!(told.news, rise(2));
        snapshot.remember(&[told]);
        assert_eq!(facts(&next(snapshot, |_| ())), []);
    }

    #[test]
    fn a_new_project_waits_for_its_place_unless_it_goes() {
        let atlas = "paper-guild/atlas".to_owned();
        let mut snapshot = after(|_| ());
        snapshot.compare(BTreeSet::from([atlas]));
        // Its room is not its place.
        for (show, turn) in [(GAME, 0), ("room title", 2), (GAME, 1)] {
            let told = game(show, turn, &snapshot);
            assert_eq!((facts(&snapshot), &told.news), (vec![New(2)], &vec![]));
            snapshot.remember(&[told]);
            snapshot = next(snapshot, |_| ());
        }
        let mut gone = snapshot.clone();
        let repo = gone.repos.remove(2);
        gone.remember(&[]);
        let back = next(gone, |gone| gone.repos.insert(2, repo.clone()));
        assert_eq!(facts(&back), []);
        let told = game(GAME, 2, &snapshot);
        assert_eq!(told.news, [New(2)]);
        snapshot.remember(&[told]);
        assert_eq!(facts(&next(snapshot, |_| ())), []);
    }

    #[test]
    fn what_waits_for_a_project_goes_with_its_name() {
        let mut snapshot = after(|marks| project(marks, 1).stars = 50);
        let names = [1, 2].map(|at| snapshot.repos[at].name.clone());
        snapshot.compare(BTreeSet::from([names[1].clone()]));
        snapshot.remember(&[game(GAME, 0, &snapshot)]);
        let moved = names.map(|name| (name.clone(), format!("{name}-2")));
        for (at, (_, name)) in (1..).zip(&moved) {
            snapshot.repos[at].name.clone_from(name);
        }
        snapshot.rename(&moved);
        assert_eq!(facts(&next(snapshot, |_| ())), [New(2), Star(1)]);
    }

    #[test]
    fn what_waits_for_a_screen_that_never_comes_does_not_pile_up() {
        let show = &Config::default().pictures[0].show.join(" ");
        // Three of them are still there at the end.
        let last = vec!["a/97", "a/98", "a/99"];
        for (show, waiting) in [("chart", last), (show, vec![])] {
            let mut snapshot = after(|_| ());
            for day in 0..100 {
                // Every day another project in place of one that was shown, and another agent, and all
                // the agents rise.
                let new = format!("a/{day}");
                snapshot = next(snapshot, |snapshot| {
                    snapshot.repos[(day * 2 % 6) as usize].name.clone_from(&new);
                    snapshot.agents[8].agent = format!("agent-{day}");
                    for used in &mut snapshot.agents {
                        used.pull_requests += 50;
                        used.merged += 50;
                    }
                    snapshot.advance();
                });
                snapshot.compare(BTreeSet::from([new]));
                snapshot.remember(&[game(show, day, &snapshot)]);
                let names: Vec<&String> = snapshot.repos.iter().map(|repo| &repo.name).collect();
                let Seen { before, after, .. } = snapshot.seen.as_ref().unwrap();
                for marks in before.iter().chain([after]) {
                    let kept = marks.projects.keys().chain(&marks.new);
                    let mut gone = kept.filter(|name| !names.contains(name));
                    assert_eq!(gone.next(), None, "{show} {day}");
                }
                assert_eq!(after.agents.len(), 9);
            }
            let new = &snapshot.seen.as_ref().unwrap().after.new;
            assert_eq!(new.iter().collect::<Vec<_>>(), waiting, "{show}");
        }
    }

    #[test]
    fn less_is_no_news_and_counts_from_there() {
        let mut snapshot = after(|marks| {
            (marks.floor, marks.level, marks.streak) = (99, 99, 400);
            for agent in marks.agents.values_mut() {
                (agent.level, agent.hearts) = (99, 5);
            }
            *project(marks, 0) = Project {
                stars: 400,
                issues: 1,
            };
        });
        assert_eq!(facts(&snapshot), []);
        snapshot.remember(&[game(GAME, 0, &snapshot)]);
        let changed = next(snapshot, |snapshot| {
            snapshot.repos[0].stars += 1;
            // An agent nobody knew of has no level it comes from.
            snapshot.agents.push(Usage {
                agent: "goose".to_owned(),
                pull_requests: 100,
                merged: 100,
            });
        });
        assert_eq!(facts(&changed), [Star(0)]);
    }

    #[test]
    fn a_number_that_is_missing_or_wrong_costs_the_news_alone() {
        let mut whole = everything();
        whole.remember(&[]);
        let whole = serde_json::to_value(whole).unwrap();
        for (table, key) in [
            ("/seen", "day"),
            ("/seen", "after"),
            ("/seen/before", "floor"),
            ("/seen/before", "projects"),
            ("/seen/before", "new"),
            ("/seen/before/agents/claude", "hearts"),
        ] {
            for wrong in [None, Some(serde_json::json!(-1))] {
                let mut damaged = whole.clone();
                let table = damaged.pointer_mut(table).unwrap().as_object_mut().unwrap();
                match wrong {
                    Some(wrong) => table.insert(key.to_owned(), wrong),
                    None => table.remove(key),
                };
                let mut read: Snapshot = serde_json::from_value(damaged).unwrap();
                assert_eq!(read.seen, None, "{key}");
                assert_eq!(read.level(), 23, "{key}");
                read.compare(BTreeSet::new());
                assert_eq!(facts(&read), [], "{key}");
            }
        }
        // Whatever the numbers and the days are.
        let most = |marks: &mut Marks| {
            (marks.floor, marks.level, marks.streak) = (u32::MAX, u32::MAX, u32::MAX);
            project(marks, 0).stars = u32::MAX;
        };
        let least = |marks: &mut Marks| (marks.floor, marks.level) = (0, 0);
        for mut snapshot in [after(most), after(least)] {
            snapshot.collected = "9999-12-31".to_owned();
            snapshot.remember(&[game(GAME, u64::MAX, &snapshot)]);
            snapshot.collected = "lately".to_owned();
            snapshot.compare(BTreeSet::new());
            facts(&snapshot);
        }
    }

    #[test]
    fn a_list_tells_only_of_the_numbers_it_has() {
        let snapshot = everything();
        let mut library = Library::load(None).unwrap();
        let game = |library: &Library| {
            let slides = slides(
                &["party".to_owned(), "chart".to_owned()],
                0,
                library,
                &snapshot,
            );
            told(&slides, 0, &Config::default(), library, &snapshot).news
        };
        assert_eq!(game(&library), [Streak(100), Level { from: 22 }]);
        // Without the level of the person, that of an agent has its place, and then its heart.
        let list = library.lists.get_mut("party").unwrap();
        list.common.title = "Party".to_owned();
        let agent = || "claude".to_owned();
        let level = AgentLevel {
            agent: agent(),
            from: 14,
        };
        assert_eq!(game(&library), [Streak(100), level]);
        let texts = &mut library.lists.get_mut("party").unwrap().item.text;
        texts.retain(|text| !text.say.contains("{agent.level}"));
        assert_eq!(game(&library), [Streak(100), Heart(agent())]);
    }

    #[test]
    fn what_was_before_is_what_was_seen() {
        let snapshot = after(|marks| {
            marks.streak = 5;
            marks.agents.get_mut("claude").unwrap().hearts = 3;
            project(marks, 0).stars = 340;
        });
        assert_eq!(undone(&snapshot, &[Streak(100)]).come().streak, 5);
        assert_eq!(hearts_before(&snapshot, "claude"), Some(3));
        assert_eq!(stars_before(&snapshot, 0), Some(340));
        assert_eq!(undone(&snapshot, &facts(&snapshot)).agents, snapshot.agents);
    }
}
