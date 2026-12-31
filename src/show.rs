//! Which screens a game shows of a profile, what they look like and how long each one stays.

use crate::agents;
use crate::config::Config;
use crate::data::{Repo, Snapshot};
use crate::dig;
use crate::encounter::{encounters, meet};
use crate::game;
use crate::grid::Grid;
use crate::kinds::list::{self, Items, Rise};
use crate::kinds::rest::Rest;
use crate::kinds::{Scene, chart, fight, place, rest, room, stairs, title};
use crate::languages::tongues;
use crate::names::{self, Asked};
use crate::news::{self, News, Told, told};
use crate::noise::noise;
use crate::screen::{Library, List, Of, Room, shipped};
use crate::slots::Scope;
use crate::story::{self, fight::Chapter, look::Look, room::Visit};
use crate::weather::{Weather, is_winter, weather};
use std::collections::BTreeSet;
use std::fmt;

/// One screen of a profile. A project is told by its position among those shown, the rest by the
/// names of their files.
#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Title(String),
    Place {
        project: usize,
        place: String,
        weather: Weather,
        /// Whether it was asked for by the name of a file, and then is plain, for whoever looks at that file.
        is_named: bool,
    },
    Room {
        project: usize,
        room: String,
        is_named: bool,
    },
    /// A room made for this project in this game, which no file has; or that of a file, with something the
    /// party meets in it.
    Dug {
        project: usize,
        room: Box<Room>,
        file: Option<String>,
    },
    List(String),
    Chart,
    /// The fight with this foe, which sleeps in a week of rest.
    Fight(String),
    /// What there is instead of the fight in a week of rest, also for the foe.
    Rest {
        rest: Rest,
        foe: String,
    },
}

/// The screens that `names`, which are all of screens there are, ask for in the game of a turn, counted
/// from 0. Each `project`, `place` and `room` takes the next project.
pub fn slides(names: &[String], turn: u64, library: &Library, snapshot: &Snapshot) -> Vec<Slide> {
    let repos = &snapshot.repos;
    let places = repos.iter().map(|repo| place_of(repo, library, snapshot));
    let places: Vec<&str> = places.collect();
    let place = |project: usize, place: &str, is_named: bool| {
        let (place, weather) = (place.to_owned(), Weather::Clear);
        Slide::Place {
            project,
            place,
            weather,
            is_named,
        }
    };
    let room = |project: usize, place: &str| {
        let room = room_of(place, &repos[project], library).to_owned();
        Slide::Room {
            project,
            room,
            is_named: true,
        }
    };
    let next_room = |project, place| next_room(project, place, turn, library, snapshot);
    // A place named by hand is that of the project it belongs to, or else of the first.
    let owner = |one: &str| {
        let own = places.iter().position(|&place| place == one);
        own.or((!repos.is_empty()).then_some(0))
    };
    let asked = names.iter().map(|name| names::find(name, library));
    let asked: Vec<Asked> = asked
        .collect::<Result<_, _>>()
        .expect("the configuration names only screens there are");
    let takes_one =
        |one: &&Asked| matches!(one, Asked::NextProject | Asked::NextPlace | Asked::NextRoom);
    let entries = asked.iter().filter(takes_one).count();
    let mut next = projects(turn, entries, repos.len()).map(|at| (at, places[at]));

    let chapter = story::fight::chapter(&snapshot.days, &snapshot.collected);
    let mut slides = Vec::new();
    for one in asked {
        match one {
            Asked::Title => {
                let titles: Vec<&String> = library.titles.keys().collect();
                let title = titles[(turn % titles.len() as u64) as usize];
                slides.push(Slide::Title(title.clone()));
            }
            Asked::Chart => slides.push(Slide::Chart),
            Asked::Fight => {
                let foes: Vec<&str> = library.foes.keys().map(String::as_str).collect();
                let foe = foes[story::fight::foe_of(&foes, &snapshot.collected)];
                let foe = foe.to_owned();
                slides.push(match chapter {
                    Chapter::Rest => {
                        // One after the other by game, so they change also while nothing else does.
                        let rest = Rest::ALL[(turn % Rest::ALL.len() as u64) as usize];
                        Slide::Rest { rest, foe }
                    }
                    _ => Slide::Fight(foe),
                });
            }
            Asked::Foe(foe) => slides.push(Slide::Fight(foe.to_owned())),
            Asked::NextProject => {
                if let Some((at, own)) = next.next() {
                    slides.extend([place(at, own, false), next_room(at, own)]);
                }
            }
            Asked::NextPlace => slides.extend(next.next().map(|(at, own)| place(at, own, false))),
            Asked::NextRoom => slides.extend(next.next().map(|(at, own)| next_room(at, own))),
            Asked::Place(one) => slides.extend(owner(one).map(|at| place(at, one, true))),
            Asked::Room(one) => slides.extend(owner(one).map(|at| room(at, one))),
            Asked::List(name) => slides.push(Slide::List(name.to_owned())),
        }
    }
    slides
}

/// The projects of a game with `entries` for them, by their position among the `of` shown. Each game
/// goes on where the one before ended, and none has the same project twice.
fn projects(turn: u64, entries: usize, of: usize) -> impl Iterator<Item = usize> {
    let first = turn.checked_rem(of as u64).unwrap_or(0) as usize * entries;
    (first..first + entries.min(of)).map(move |at| at % of)
}

/// By the name that asks for it.
impl fmt::Display for Slide {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            // Not which one: that is the turn's to say, and no name asks for it.
            Slide::Title(_) => f.write_str("title"),
            Slide::Place { place, .. } => write!(f, "places/{place}"),
            Slide::Room { room, .. } => write!(f, "rooms/{room}"),
            Slide::Dug {
                file: Some(room), ..
            } => write!(f, "rooms/{room}"),
            // It has no file to ask for: the next one is another.
            Slide::Dug { file: None, .. } => f.write_str("room"),
            Slide::List(name) => f.write_str(name),
            Slide::Chart => f.write_str("chart"),
            Slide::Fight(foe) => write!(f, "foes/{foe}"),
            // Its turn says which one, as for a title.
            Slide::Rest { .. } => f.write_str("fight"),
        }
    }
}

/// The place a project was given, or the first one if it has none or the file is gone.
fn place_of<'a>(repo: &Repo, library: &'a Library, snapshot: &'a Snapshot) -> &'a str {
    let given = snapshot.places.get(&repo.name);
    let given = given.filter(|&place| library.places.contains_key(place));
    let first = || library.places.keys().next();
    given.or_else(first).expect("some places are shipped")
}

/// The room of a project, which has this place, in a game: one's own for the place whenever there is
/// one, else one that nobody has seen. Each project, in its own turn out of seven, has a shipped one.
fn next_room(
    project: usize,
    place: &str,
    turn: u64,
    library: &Library,
    snapshot: &Snapshot,
) -> Slide {
    let repo = &snapshot.repos[project];
    let file = |room: &str| {
        let room = room.to_owned();
        Slide::Room {
            project,
            room,
            is_named: false,
        }
    };
    if library.own_rooms.contains(place) {
        return file(place);
    }
    let person = format!("{} {}", snapshot.login, repo.name);
    // The shipped ones take turns, one every seven games: none comes back before all the others.
    let (seven, game) = (turn / 7, turn % 7);
    let chance = hash(&person);
    if (noise(chance, seven as u32) * 7.0) as u64 == game {
        let rooms = shipped("rooms");
        let room = rooms[((chance as u64 + seven) % rooms.len() as u64) as usize];
        // One of the same name in the folder is for its place only.
        if !library.own_rooms.contains(room) {
            return file(room);
        }
    }
    let seed = hash(&format!("{person} {} {turn}", snapshot.collected));
    match dig::room(seed) {
        Some(room) => {
            let (room, file) = (Box::new(room), None);
            Slide::Dug {
                project,
                room,
                file,
            }
        }
        None => file(room_of(place, repo, library)),
    }
}

/// Adds to the screens of a game what comes by chance: one weather over all the places, unless it `is_clear`, and
/// an encounter in one of the rooms, in the first that has space for it. What was asked for by its name stays
/// plain, and a room where something new happens, which is in `busy` by its position, has enough of that.
fn surprise(
    slides: &mut [Slide],
    busy: &BTreeSet<usize>,
    is_clear: bool,
    turn: u64,
    library: &Library,
    snapshot: &Snapshot,
) {
    let person = hash(&snapshot.login);
    let day = &snapshot.collected;
    let game = |what: &str| hash(&format!("{} {day} {turn} {what}", snapshot.login));

    let sky = match weather(person, game("weather"), turn, is_winter(day)) {
        _ if is_clear => Weather::Clear,
        sky => sky,
    };
    let mut rooms = Vec::new();
    for (nth, slide) in slides.iter_mut().enumerate() {
        match slide {
            Slide::Place {
                weather,
                is_named: false,
                ..
            } => *weather = sky,
            Slide::Room {
                is_named: false, ..
            }
            | Slide::Dug { .. }
                if !busy.contains(&nth) =>
            {
                rooms.push(nth);
            }
            _ => {}
        }
    }
    let (seed, spot) = (game("encounter"), game("spot"));
    // Not always the first of them.
    if noise(seed, 9) < 0.5 {
        rooms.reverse();
    }
    for encounter in encounters(person, seed, turn) {
        for &nth in &rooms {
            let met = match &slides[nth] {
                Slide::Dug { project, room, .. } => {
                    let met = dig::room_with(encounter, room.place.seed, spot);
                    met.map(|room| (*project, room, None))
                }
                Slide::Room { project, room, .. } => {
                    let met = meet(&library.rooms[room], encounter, spot, None);
                    met.map(|met| (*project, met, Some(room.clone())))
                }
                _ => None,
            };
            if let Some((project, room, file)) = met {
                let room = Box::new(room);
                slides[nth] = Slide::Dug {
                    project,
                    room,
                    file,
                };
                return;
            }
        }
    }
}

/// A number that depends only on the text, from 0 up to the largest there is in 32 bits.
fn hash(text: &str) -> i64 {
    let mix = |hash, byte| (noise(hash, u32::from(byte)) * f64::from(u32::MAX)) as i64;
    text.bytes().fold(0, mix)
}

/// The room of a place. One without a room borrows a shipped one, which depends on the project
/// alone: it stays the same when others come and go.
fn room_of<'a>(place: &'a str, repo: &Repo, library: &Library) -> &'a str {
    if library.rooms.contains_key(place) {
        return place;
    }
    let rooms = shipped("rooms");
    rooms[hash(&repo.name) as usize % rooms.len()]
}

/// The game of a turn, counted from 0: its screens, by the names that ask for them, what each one shows,
/// moment by moment, and what the game tells of what is new, for
/// [`remember`](Snapshot::remember). The first moments of the first screen may come last, as a loop. A screen without data is left out, and there is none when all of them are.
/// `names` are those of a [`Picture`](crate::Picture), read or made with this same `library`, and the
/// projects of `snapshot` are settled in their places.
pub fn play(
    names: &[String],
    turn: u64,
    config: &Config,
    library: &Library,
    snapshot: &Snapshot,
) -> Option<(Vec<String>, Vec<Vec<Grid>>, Told)> {
    let mut slides = slides(names, turn, library, snapshot);
    // Only what is drawn can tell something.
    slides.retain(|slide| match slide {
        Slide::List(name) => !items(&library.lists[name], config, snapshot).is_empty(),
        _ => true,
    });
    let mut told = told(&slides, turn, config, library, snapshot);
    if config.is_plain {
        (told.news, told.screens) = Default::default();
    }
    let mut news = vec![Vec::new(); slides.len()];
    for (&nth, one) in told.screens.iter().zip(&told.news) {
        news[nth].push(one.clone());
    }
    if !config.is_plain {
        let busy = (0..slides.len()).filter(|&nth| !news[nth].is_empty());
        // These move much of the screen, and with the weather they would weigh too much.
        let is_great = |one: &News| {
            use News::{BestDay, Floor, Project, Streak};
            matches!(one, BestDay | Project(_) | Streak(_) | Floor { .. })
        };
        let is_clear = told.news.iter().any(is_great);
        surprise(
            &mut slides,
            &busy.collect(),
            is_clear,
            turn,
            library,
            snapshot,
        );
    }
    let slides = slides.into_iter().zip(news);
    let (names, screens) = run(slides.collect(), turn, config, library, snapshot)?;
    Some((names, screens, told))
}

/// Draws the screens of a game, each with its news, and joins them.
fn run(
    slides: Vec<(Slide, Vec<News>)>,
    turn: u64,
    config: &Config,
    library: &Library,
    snapshot: &Snapshot,
) -> Option<(Vec<String>, Vec<Vec<Grid>>)> {
    let drawn = slides.into_iter().filter_map(|(slide, news)| {
        let scene = draw(&slide, &news, turn, config, library, snapshot)?;
        Some(((slide, news), scene))
    });
    let (slides, scenes): (Vec<(Slide, Vec<News>)>, Vec<Scene>) = drawn.unzip();
    let is_alone = slides.len() == 1;
    let whole = |slide: &Slide, news: &[News], scene: Scene, snapshot: &Snapshot| {
        if is_alone {
            alone(slide, news, scene, library, snapshot)
        } else {
            part(slide, scene, turn, library)
        }
    };
    let screens = slides.iter().zip(scenes).map(|((slide, news), scene)| {
        let now = whole(slide, news, scene, snapshot);
        let Slide::List(name) = slide else {
            return now;
        };
        if news.is_empty() {
            return now;
        }
        let list = &library.lists[name];
        let rises = rises(list, news, is_alone, config, snapshot);
        let stage = |past: usize| {
            let left: Vec<News> = rises[past..].iter().map(|rise| rise.news.clone()).collect();
            let before = news::undone(snapshot, &left);
            let mut items = items(list, config, &before);
            if let Items::Agents(pals) = &mut items {
                for pal in pals
                    .iter_mut()
                    .filter(|pal| left.contains(&News::Heart(pal.id.to_owned())))
                {
                    pal.hearts = news::hearts_before(snapshot, pal.id).unwrap_or(pal.hearts);
                }
            }
            let scene = list::draw(list, &person(&before), &items);
            whole(slide, news, scene.expect("as many as now"), &before)
        };
        let mut stages: Vec<Vec<Grid>> = (0..rises.len()).map(stage).collect();
        stages.push(now);
        list::rise(list, &stages, &rises)
    });
    let mut screens: Vec<Vec<Grid>> = match slides.len() {
        0 => return None,
        1 => screens.collect(),
        _ => game::join(screens),
    };
    // Whoever turns animations off sees the first picture alone, which has to show what is new. What comes
    // before that goes to the end of the loop.
    let (slide, news) = &slides[0];
    let still = still(slide, news, is_alone, config, library, snapshot);
    if still > 0 {
        let early = screens[0].drain(..still).collect();
        screens.push(early);
    }
    let names = slides.iter().map(|(slide, _)| slide.to_string());
    Some((names.collect(), screens))
}

/// How many moments of the first screen of a loop pass before all its news are there. A room by itself has
/// already seen to it, but for the way down.
fn still(
    slide: &Slide,
    news: &[News],
    is_alone: bool,
    config: &Config,
    library: &Library,
    snapshot: &Snapshot,
) -> usize {
    match slide {
        _ if news.is_empty() => 0,
        Slide::Place { .. } => place::STILL,
        Slide::List(name) => {
            let rises = rises(&library.lists[name], news, is_alone, config, snapshot);
            rises.last().map_or(0, |rise| rise.at + list::GLEAM)
        }
        _ if new_floor(news).is_some() => stairs::STILL,
        _ if is_alone => 0,
        _ => room_in(slide, library).map_or(0, |(room, project)| {
            room::still(room, &visit(room, project, news, snapshot))
        }),
    }
}

/// The floor the person was on before a new one, if that is among the news.
fn new_floor(news: &[News]) -> Option<u32> {
    news.iter().find_map(|one| match one {
        News::Floor { from } => Some(*from),
        _ => None,
    })
}

/// When each piece of news shows in a list of agents: one after the other from when its page is seen.
fn rises<'a>(
    list: &List,
    news: &'a [News],
    is_alone: bool,
    config: &Config,
    snapshot: &Snapshot,
) -> Vec<Rise<'a>> {
    let pals = agents::choose(&config.agents, &snapshot.agents);
    let pals = pals.expect("the configuration names no unknown agent");
    let rise = |(nth, one): (usize, &'a News)| {
        let item = match one {
            News::AgentLevel { agent, .. } | News::Heart(agent) => {
                pals.iter().position(|pal| pal.id == agent)
            }
            _ => None,
        };
        // Only by itself a list goes through all its pages.
        let page = item.filter(|_| is_alone).unwrap_or(0) / list.per_page;
        let long = list.per_page.saturating_mul(list.every).max(LEAST);
        Rise {
            at: page * long + FIRST_NEWS + nth * NEXT_NEWS,
            item,
            news: one,
        }
    };
    let mut rises: Vec<Rise> = news.iter().enumerate().map(rise).collect();
    rises.sort_by_key(|rise| rise.at);
    rises
}

/// How long the shortest screen of a game stays: as a page of three agents.
const LEAST: usize = 36;

/// When the first piece of news shows in the page of a list, and how long after it the next.
const FIRST_NEWS: usize = 8;
const NEXT_NEWS: usize = 12;

/// What a game shows of a screen: how long each kind stays is said here. By itself it may go on for
/// longer.
fn part(slide: &Slide, scene: Scene, turn: u64, library: &Library) -> Vec<Grid> {
    let all = scene.frames.len();
    let (start, length) = match slide {
        // Nothing happens there: four seconds are enough to look around.
        Slide::Title(_) | Slide::Place { .. } => (0, 40),
        // A story, from its beginning to its end.
        Slide::Room { .. } | Slide::Dug { .. } | Slide::Fight(_) | Slide::Rest { .. } => (0, all),
        // The last day, the best one and one more.
        Slide::Chart => (0, 3 * chart::STAY),
        // The next page at each game.
        Slide::List(name) => {
            let list = &library.lists[name];
            let page = list.per_page.saturating_mul(list.every);
            let pages = all.div_ceil(page) as u64;
            ((turn % pages) as usize * page, page)
        }
    };
    let moments = scene.frames.into_iter().skip(start).take(length);
    let end = match slide {
        Slide::List(name) => library.lists[name].every,
        _ => 2,
    };
    last(moments.collect(), end)
}

/// Makes some moments last as long as the shortest screen. They go on with their `end`: the last item active,
/// or the star blinking over the chest.
fn last(mut moments: Vec<Grid>, end: usize) -> Vec<Grid> {
    while moments.len() < LEAST {
        moments.push(moments[moments.len() - end].clone());
    }
    moments
}

/// The room of a screen that shows one, and the position of its project.
pub fn room_in<'a>(slide: &'a Slide, library: &'a Library) -> Option<(&'a Room, usize)> {
    match slide {
        Slide::Room { project, room, .. } => Some((library.rooms.get(room)?, *project)),
        Slide::Dug { project, room, .. } => Some((room, *project)),
        _ => None,
    }
}

/// The visit of a project, by its position among those shown, to a room where these news happen.
fn visit(room: &Room, project: usize, news: &[News], snapshot: &Snapshot) -> Visit {
    let stars = snapshot.repos[project].stars;
    let falls = news.contains(&News::Star(project));
    Visit {
        falls: falls.then(|| news::stars_before(snapshot, project).unwrap_or(stars)),
        beats: news.contains(&News::Issue(project)),
        ..story::room::visit(room, stars)
    }
}

/// The whole of a screen that is the only one, as a loop.
fn alone(
    slide: &Slide,
    news: &[News],
    scene: Scene,
    library: &Library,
    snapshot: &Snapshot,
) -> Vec<Grid> {
    if let Slide::List(name) = slide
        && !news.is_empty()
    {
        // Each page lasts long enough for the news on it.
        let list = &library.lists[name];
        let pages = scene
            .frames
            .chunks(list.per_page.saturating_mul(list.every));
        return pages
            .flat_map(|page| last(page.to_vec(), list.every))
            .collect();
    }
    let scene = match room_in(slide, library) {
        // The way down comes before the room, whose loop would begin at the open chest.
        Some((room, project)) if new_floor(news).is_none() => {
            room::alone(room, &visit(room, project, news, snapshot), scene)
        }
        _ => scene,
    };
    scene.frames
}

/// What a screen that is about nobody else says.
fn person(snapshot: &Snapshot) -> Scope<'_> {
    Scope {
        snapshot,
        level: snapshot.level(),
        repo: None,
        agent: None,
        language: None,
        page: (1, 1),
    }
}

/// What a list lists.
fn items(list: &List, config: &Config, snapshot: &Snapshot) -> Items {
    let pals = agents::choose(&config.agents, &snapshot.agents);
    match list.of {
        Of::Agents => Items::Agents(pals.expect("the configuration names no unknown agent")),
        Of::Languages => Items::Languages(tongues(config, snapshot)),
    }
}

/// Draws a screen of the game of a turn with its news, if there is something to show on it. Those of a list
/// come later, as they are about how it was before.
fn draw(
    slide: &Slide,
    news: &[News],
    turn: u64,
    config: &Config,
    library: &Library,
    snapshot: &Snapshot,
) -> Option<Scene> {
    let pals = agents::choose(&config.agents, &snapshot.agents);
    let pals = pals.expect("the configuration names no unknown agent");
    let hero = &config.hero;
    // Two of them go with the hero, as in a room.
    let friends = &pals[..pals.len().min(2)];
    let mut party = vec![(hero.glyph, hero.ink)];
    party.extend(friends.iter().map(|pal| (pal.glyph, pal.ink)));
    let person = person(snapshot);
    let about = |project: usize| {
        let repo = Some(snapshot.repos.get(project)?);
        Some(Scope { repo, ..person })
    };
    Some(match slide {
        Slide::Title(name) => title::draw(library.titles.get(name)?, &person, &pals, hero),
        Slide::Place {
            project,
            place,
            weather,
            ..
        } => {
            let place = library.places.get(place)?;
            let mut scene = place::draw(place, *weather, &about(*project)?, &pals, hero);
            if news.iter().any(|one| matches!(one, News::Project(_))) {
                place::open(&mut scene.frames);
            }
            scene
        }
        Slide::Room { .. } | Slide::Dug { .. } => {
            let (room, project) = room_in(slide, library)?;
            let visit = visit(room, project, news, snapshot);
            let (of, about) = (snapshot.repos.len(), about(project)?);
            let mut scene = room::draw(room, &visit, &about, &pals, hero, project, of);
            if let Some(from) = new_floor(news) {
                // It is one screen with the room: to go into the dark once more would weigh too much.
                let down = stairs::draw(from, &about, &pals, hero).frames;
                scene.frames.splice(0..0, down);
            }
            scene
        }
        Slide::List(name) => {
            let list = library.lists.get(name)?;
            return list::draw(list, &person, &items(list, config, snapshot));
        }
        Slide::Chart => {
            let issues = snapshot.repos.iter().map(|repo| repo.issues);
            chart::draw(&person, issues.sum())
        }
        Slide::Fight(foe) => {
            let foe = library.foes.get(foe)?;
            let fight = library.fights.get(&foe.arena)?;
            let merged: Vec<u32> = friends.iter().map(|pal| pal.merged).collect();
            let mut story = story::fight::fight(&snapshot.days, &snapshot.collected, &merged);
            let seed = hash(&format!("{} {} {turn}", snapshot.login, snapshot.collected));
            story.is_best = news.contains(&News::BestDay);
            story.look = Look::new(seed, turn, snapshot.come().streak, story.chapter);
            fight::draw(fight, foe, &story, &party, &person)
        }
        Slide::Rest { rest, foe } => {
            let stage = library.rests.get(rest.name())?;
            rest::draw(*rest, stage, library.foes.get(foe)?, &party, &person)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::AGENTS;
    use crate::data::civil_date;
    use crate::encode::encode;
    use crate::encounter::Encounter;
    use crate::kinds::tests::{repo, says};
    use crate::kinds::{Hero, check};
    use crate::paint::tests::cell;
    use crate::palette::Ink;
    use crate::scratch::{scratch, write};
    use crate::screen::{Letter, Map, NOT_LISTS};
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::time::Instant;

    /// A place with its room for each project of the example, and some foes. What comes with the
    /// program besides them, now or later, does not change what is tested here.
    const PLACES: [&str; 6] = ["arena", "cells", "garden", "hold", "ruins", "tower"];
    const FOES: [&str; 3] = ["bug", "flaky", "leak"];

    fn library() -> Library {
        let mut library = Library::load(None).unwrap();
        let some = |name: &String| PLACES.contains(&name.as_str());
        library.places.retain(|name, _| some(name));
        library.rooms.retain(|name, _| some(name));
        library.foes.retain(|name, _| FOES.contains(&name.as_str()));
        library
    }

    /// The example, whose six projects have the places in the order of their names.
    fn example(library: &Library) -> Snapshot {
        let mut snapshot = Snapshot::example();
        let places: Vec<&str> = library.places.keys().map(String::as_str).collect();
        snapshot.assign(&places, &BTreeMap::new());
        snapshot
    }

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    /// The shipped one.
    fn title() -> Slide {
        Slide::Title("fire".to_owned())
    }

    fn place(project: usize, place: &str) -> Slide {
        let (place, weather) = (place.to_owned(), Weather::Clear);
        Slide::Place {
            project,
            place,
            weather,
            is_named: false,
        }
    }

    fn room(project: usize, room: &str) -> Slide {
        let room = room.to_owned();
        Slide::Room {
            project,
            room,
            is_named: false,
        }
    }

    /// The same, asked for by its name.
    fn named(mut slide: Slide) -> Slide {
        if let Slide::Place { is_named, .. } | Slide::Room { is_named, .. } = &mut slide {
            *is_named = true;
        }
        slide
    }

    /// The screens of a game without news.
    fn bare(slides: &[Slide]) -> Vec<(Slide, Vec<News>)> {
        let slides = slides.iter().cloned();
        slides.map(|slide| (slide, Vec::new())).collect()
    }

    fn names(slides: &[Slide]) -> Vec<String> {
        slides.iter().map(Slide::to_string).collect()
    }

    /// The screens of a game, where any room of a project will do.
    fn any_room(slides: Vec<Slide>) -> Vec<Slide> {
        let any = |slide| match slide {
            Slide::Room { project, .. } | Slide::Dug { project, .. } => room(project, "any"),
            other => other,
        };
        slides.into_iter().map(any).collect()
    }

    /// Without what comes by chance, to compare a game with its screens.
    fn plain() -> Config {
        Config {
            is_plain: true,
            ..Config::default()
        }
    }

    /// What `show` becomes at a turn, with nothing configured and nothing by chance.
    fn played(show: &[&str], turn: u64, snapshot: &Snapshot) -> Option<(Vec<String>, Vec<Grid>)> {
        let show = owned(show);
        let (names, screens, _) = play(&show, turn, &plain(), &library(), snapshot)?;
        Some((names, screens.concat()))
    }

    /// How many cells inside the frame are in the dark.
    fn dark(grid: &Grid) -> usize {
        let cells = (1..15).flat_map(|x| (1..15).map(move |y| (x, y)));
        let is_dark = |&(x, y): &(i32, i32)| grid.get(x, y) == Grid::new().get(x, y);
        cells.filter(is_dark).count()
    }

    #[test]
    fn a_game_shows_two_projects_and_the_next_game_the_next_two() {
        let library = library();
        let snapshot = example(&library);
        let show = &Config::default().pictures[0].show;
        let game = |turn| names(&any_room(slides(show, turn, &library, &snapshot)));
        let expected = [
            "title",
            "party",
            "places/arena",
            "rooms/any",
            "foes/flaky",
            "places/cells",
            "rooms/any",
            "spells",
            "chart",
        ];
        assert_eq!(game(0), expected);
        for (turn, first, second) in [(1, "garden", "hold"), (2, "ruins", "tower")] {
            let next = expected.map(|name| name.replace("arena", first).replace("cells", second));
            assert_eq!(game(turn), next);
        }
        assert_eq!(game(3), expected);
        // The last there is, which three divides.
        assert_eq!(game(u64::MAX), expected);
    }

    #[test]
    fn each_entry_takes_the_next_project_whichever_way_it_shows_it() {
        let library = library();
        let snapshot = example(&library);
        let show = owned(&["place", "chart", "room", "project"]);
        let game = |turn| any_room(slides(&show, turn, &library, &snapshot));
        let expected = [
            place(0, "arena"),
            Slide::Chart,
            room(1, "any"),
            place(2, "garden"),
            room(2, "any"),
        ];
        assert_eq!(game(0), expected);
        assert_eq!(game(1)[4], room(5, "any"));
        // One named by hand does not take a turn.
        let show = owned(&["places/tower", "place"]);
        let shown = slides(&show, 1, &library, &snapshot);
        assert_eq!(shown, [named(place(5, "tower")), place(1, "cells")]);
    }

    #[test]
    fn turns_bring_every_project_round() {
        for (of, entries) in (1..=7).flat_map(|of| (1..=3).map(move |entries| (of, entries))) {
            let games = (0..of as u64).map(|turn| projects(turn, entries, of).collect());
            let games: Vec<Vec<usize>> = games.collect();
            for game in &games {
                let different: BTreeSet<_> = game.iter().collect();
                assert_eq!((game.len(), different.len()), (entries.min(of), game.len()));
            }
            // One after the other in every game, and from one game to the next, without a gap. Where
            // there are fewer than asked for, each game has them all.
            if entries <= of {
                let all = games.concat();
                let round = (0..of).cycle().take(all.len());
                assert_eq!(all, round.collect::<Vec<_>>(), "{entries} of {of}");
            }
            let again = projects(u64::MAX / of as u64 * of as u64, entries, of);
            assert_eq!(again.collect::<Vec<_>>(), games[0]);
        }
        assert_eq!(projects(3, 2, 0).count(), 0);
    }

    #[test]
    fn titles_take_turns_by_game_in_the_order_of_their_names() {
        let mut library = library();
        let snapshot = example(&library);
        let show = owned(&["title", "chart"]);
        // The place of the hero tells which one it is.
        let mut camp = library.titles["fire"].clone();
        let rows = vec![vec!['@'; 14]; 14];
        camp.place.map = Map::new(&rows);
        library.titles.insert("camp".to_owned(), camp);
        let is_camp = |turn| {
            let (_, screens, _) =
                play(&show, turn, &Config::default(), &library, &snapshot).unwrap();
            let hero = cell('⚇', Ink::GREEN, Ink::BLACK);
            screens[0][0].get(1, 1) == hero
        };
        assert_eq!([0, 1, 2, 3].map(is_camp), [true, false, true, false]);
    }

    #[test]
    fn a_week_of_rest_has_another_scene_in_each_game() {
        let library = library();
        let mut snapshot = example(&library);
        let shown = |name: &str, turn, snapshot: &Snapshot| {
            let slides = slides(&owned(&[name]), turn, &library, snapshot);
            <[Slide; 1]>::try_from(slides)
                .unwrap()
                .into_iter()
                .next()
                .unwrap()
        };
        let flaky = Slide::Fight("flaky".to_owned());
        assert_eq!(shown("fight", 0, &snapshot), flaky);
        snapshot.days.clear();
        let all = Rest::ALL.len() as u64;
        for (turn, rest) in (0..).zip(Rest::ALL) {
            let foe = "flaky".to_owned();
            let slide = shown("fight", turn, &snapshot);
            assert_eq!(slide, Slide::Rest { rest, foe });
            assert_eq!(slide.to_string(), "fight");
            assert_eq!(slide, shown("fight", turn + all, &snapshot));
        }
        // A foe that is named is always there.
        for name in ["foes/bug", "bug"] {
            assert_eq!(shown(name, 3, &snapshot), Slide::Fight("bug".to_owned()));
        }
    }

    #[test]
    fn a_fight_is_drawn_in_the_arena_of_its_foe() {
        let mut library = library();
        let snapshot = example(&library);
        let mut bare = library.fights["altar"].clone();
        bare.common.art.clear();
        library.fights.insert("crypt".to_owned(), bare);
        library.foes.get_mut("bug").unwrap().arena = "crypt".to_owned();
        let wall = |foe: &str| {
            let show = owned(&[foe]);
            let (_, screens, _) = play(&show, 0, &Config::default(), &library, &snapshot).unwrap();
            screens[0][0].get(1, 5) == cell('│', Ink::NAVY, Ink::BLACK)
        };
        assert_eq!((wall("bug"), wall("leak")), (false, true));
    }

    #[test]
    fn each_game_has_its_own_look_of_the_same_fight() {
        let library = library();
        let snapshot = example(&library);
        let fight = |turn, snapshot: &Snapshot| {
            let (_, moments) = played(&["foes/bug"], turn, snapshot).unwrap();
            moments
        };
        let games: Vec<Vec<Grid>> = (0..12).map(|turn| fight(turn, &snapshot)).collect();
        for (turn, game) in (0..).zip(&games) {
            assert!(*game == fight(turn, &snapshot), "{turn}");
            assert_eq!(game.len(), games[0].len());
            for (t, (now, first)) in game.iter().zip(&games[0]).enumerate() {
                // The party, its word and the numbers, whatever the foe looks like.
                for (x, y) in (0..16).flat_map(|x| (11..16).map(move |y| (x, y))) {
                    assert_eq!(now.get(x, y), first.get(x, y), "{turn}, {t}: {x}, {y}");
                }
            }
        }
        assert!(games.windows(2).all(|pair| pair[0] != pair[1]));
        // The guide says that the first of the invented profile has the plain foe.
        assert!(says(&games[0][0], 9, 2, "Bug", Ink::WINE));
        assert_eq!(games[0][0].get(8, 7), cell('◉', Ink::GOLD, Ink::BLACK));
        // Another day and another person have others at the same turn. The odd ones are never plain.
        let foe = |grid: &Grid| {
            let cells = (6..=11).flat_map(|x| (5..=9).map(move |y| (x, y)));
            cells.map(|(x, y)| grid.get(x, y)).collect::<Vec<_>>()
        };
        let mut others = [snapshot.clone(), snapshot.clone()];
        others[0].login = "someone".to_owned();
        others[1].collected = "2026-12-31".to_owned();
        for other in others {
            assert!(
                [1, 3, 5]
                    .iter()
                    .any(|&turn| foe(&fight(turn, &other)[0]) != foe(&games[turn as usize][0]))
            );
        }
    }

    #[test]
    fn with_few_projects_the_other_entries_are_left_out() {
        let library = library();
        let mut snapshot = example(&library);
        snapshot.repos.truncate(1);
        let show = owned(&["project", "title", "project", "room"]);
        for turn in 0..3 {
            let shown = any_room(slides(&show, turn, &library, &snapshot));
            assert_eq!(shown, [place(0, "arena"), room(0, "any"), title()]);
        }
        snapshot.repos.clear();
        assert_eq!(slides(&show, 5, &library, &snapshot), [title()]);
    }

    #[test]
    fn a_game_shows_each_screen_from_its_start_moment_by_moment() {
        let (config, library) = (plain(), library());
        let snapshot = example(&library);
        let show = &config.pictures[0].show;
        let (_, screens, _) = play(show, 0, &config, &library, &snapshot).unwrap();
        let slides = slides(show, 0, &library, &snapshot);
        let (land, party, spells, chart) = (40, 36, 88, 48);
        let (room, fight) = (usize::MAX, usize::MAX);
        let lengths = [land, party, land, room, fight, land, room, spells, chart];
        assert_eq!(slides.len(), lengths.len());
        for (nth, (slide, length)) in slides.iter().zip(lengths).enumerate() {
            let whole = draw(slide, &[], 0, &config, &library, &snapshot)
                .unwrap()
                .frames;
            let (length, now) = (length.min(whole.len()), &screens[nth]);
            assert_eq!(now.len(), length.max(36), "{slide}");
            for (t, (now, whole)) in now.iter().zip(&whole[..length]).enumerate() {
                let is_dark = (nth > 0 && t < 2) || t + 2 >= length.max(36);
                assert_eq!(now != whole, is_dark, "{slide}, {t}");
                assert!(dark(now) >= dark(whole), "{slide}, {t}");
            }
        }
    }

    /// What the party shows in a game when these are the agents, out of the moments of it alone. The
    /// two at each end are in the dark, and left out.
    fn page(agents: &str, turn: u64, library: &Library) -> (Vec<Grid>, Vec<Grid>) {
        let config = Config {
            agents: agents.to_owned(),
            ..Config::default()
        };
        let (show, snapshot) = (owned(&["party", "chart"]), example(library));
        let (_, screens, _) = play(&show, turn, &config, library, &snapshot).unwrap();
        let party = Slide::List("party".to_owned());
        let whole = draw(&party, &[], 0, &config, library, &snapshot)
            .unwrap()
            .frames;
        assert_eq!(screens[0].len(), 36);
        (screens[0][2..34].to_vec(), whole)
    }

    #[test]
    fn a_list_turns_a_page_at_each_game() {
        let library = library();
        let agents = "claude, codex, copilot, cursor, devin, goose, pi, amp";
        for (turn, start) in [(0, 0), (1, 36), (3, 0), (4, 36)] {
            let (shown, whole) = page(agents, turn, &library);
            assert!(shown == whole[start + 2..start + 34], "{turn}");
        }
        // The last page has two agents: the second stays active for as long as a third would.
        let (shown, whole) = page(agents, 2, &library);
        assert_eq!(whole.len(), 96);
        assert!(shown == [&whole[74..96], &whole[84..94]].concat());
    }

    #[test]
    fn no_screen_of_a_game_is_over_at_once() {
        let mut library = library();
        let party = library.lists.get_mut("party").unwrap();
        party.per_page = 1;
        // One agent a page, three times over.
        let (shown, whole) = page("claude, codex", 1, &library);
        assert_eq!(whole.len(), 24);
        assert!(shown == [&whole[14..24], &whole[12..24], &whole[12..22]].concat());

        // Without active days the map has one day to visit.
        let (config, mut snapshot) = (Config::default(), example(&library));
        snapshot.days.clear();
        let show = owned(&["title", "chart", "title"]);
        let (_, screens, _) = play(&show, 0, &config, &library, &snapshot).unwrap();
        assert_eq!(screens[1].len(), 36);
        assert!(screens[1][2..34].iter().all(|grid| *grid == screens[1][2]));
        // By itself it stays no longer.
        let (_, screens, _) = play(&owned(&["chart"]), 0, &config, &library, &snapshot).unwrap();
        assert_eq!(screens[0].len(), 16);
    }

    #[test]
    fn a_page_may_have_room_for_any_number() {
        let mut library = library();
        let party = library.lists.get_mut("party").unwrap();
        // Twelve moments each: together more than can be counted.
        party.per_page = usize::MAX / 4 + 1;
        for turn in [0, 1, u64::MAX] {
            let (shown, whole) = page("claude, codex, pi", turn, &library);
            assert!(shown == whole[2..34]);
        }
    }

    #[test]
    fn a_game_begins_with_a_whole_picture() {
        let (config, library) = (plain(), library());
        let snapshot = example(&library);
        for show in [
            &["title", "chart"][..],
            &["project"],
            &["room", "title"],
            &["party", "title"],
            &["fight", "title"],
            &["chart", "title"],
        ] {
            let show = owned(show);
            let first = &slides(&show, 0, &library, &snapshot)[0];
            let whole = draw(first, &[], 0, &config, &library, &snapshot).unwrap();
            let (_, screens, _) = play(&show, 0, &config, &library, &snapshot).unwrap();
            assert!(screens[0][0] == whole.frames[0], "{show:?}");
        }
    }

    #[test]
    fn a_screen_that_is_the_only_one_is_shown_whole() {
        let (config, library) = (plain(), library());
        let mut snapshot = example(&library);
        let whole = |slide: &Slide, snapshot: &Snapshot| {
            draw(slide, &[], 1, &config, &library, snapshot)
                .unwrap()
                .frames
        };
        for name in ["title", "place", "chart", "fight", "party", "spells"] {
            let slide = &slides(&owned(&[name]), 1, &library, &snapshot)[0];
            let (_, moments) = played(&[name], 1, &snapshot).unwrap();
            assert!(moments == whole(slide, &snapshot), "{name}");
        }
        // A room begins where the chest is open, and hides the jump in the dark.
        for (name, told) in [("rooms/cells", "rooms/cells"), ("room", "room")] {
            let (names, moments) = played(&[name], 1, &snapshot).unwrap();
            assert_eq!(names, [told]);
            let slide = &slides(&owned(&[name]), 1, &library, &snapshot)[0];
            let (shown, project) = room_in(slide, &library).unwrap();
            let frames = whole(slide, &snapshot);
            let visit = visit(shown, project, &[], &snapshot);
            let expected = room::alone(shown, &visit, Scene { frames });
            assert!(moments == expected.frames, "{name}");
        }
        // So is the last one left, when the others have no data.
        snapshot.agents.clear();
        let (names, moments) = played(&["party", "chart"], 0, &snapshot).unwrap();
        assert_eq!(names, ["chart"]);
        assert!(moments == whole(&Slide::Chart, &snapshot));
    }

    #[test]
    fn a_project_without_a_place_of_the_library_has_the_first_one() {
        let library = library();
        let mut snapshot = Snapshot::example();
        let gone = (snapshot.repos[1].name.clone(), "swamp".to_owned());
        snapshot.places = [gone].into();
        let shown = slides(&owned(&["place", "place"]), 0, &library, &snapshot);
        assert_eq!(shown, [place(0, "arena"), place(1, "arena")]);
    }

    #[test]
    fn a_screen_without_data_is_left_out() {
        let library = library();
        let mut snapshot = example(&library);
        let shown = |show: &[&str], snapshot: &Snapshot| Some(played(show, 0, snapshot)?.0);
        snapshot.agents.clear();
        let show = ["party", "spells", "project", "chart"];
        let left = ["spells", "places/arena", "room", "chart"];
        assert_eq!(shown(&show, &snapshot).unwrap(), left);
        // Nobody walks beside the hero, who is there all the same.
        for name in ["places/tower", "rooms/tower", "room"] {
            let (_, frames) = played(&[name], 0, &snapshot).unwrap();
            check(&Scene { frames }, &[]);
        }
        snapshot.languages.clear();
        assert_eq!(shown(&show, &snapshot).unwrap(), left[1..]);
        snapshot.repos.clear();
        for show in [&["party", "spells", "project"][..], &["place"], &[]] {
            assert!(shown(show, &snapshot).is_none(), "{show:?}");
        }
    }

    #[test]
    fn an_almost_empty_profile_still_has_a_picture() {
        let (config, library) = (Config::default(), library());
        let mut snapshot = Snapshot::example();
        snapshot.repos.clear();
        snapshot.agents.clear();
        snapshot.languages.clear();
        snapshot.days.clear();
        (snapshot.stars, snapshot.merged_week) = (0, 0);
        let show = &config.pictures[0].show;
        let (names, screens, _) = play(show, 0, &config, &library, &snapshot).unwrap();
        assert_eq!(names, ["title", "fight", "chart"]);
        for frames in screens {
            check(&Scene { frames }, &[]);
        }
    }

    #[test]
    fn two_pictures_count_their_projects_on_their_own() {
        let library = library();
        let snapshot = example(&library);
        let shown = |show: &[&str], turn| any_room(slides(&owned(show), turn, &library, &snapshot));
        let one = [0, 1, 6].map(|turn| shown(&["place"], turn));
        let [arena, cells] = [(0, "arena"), (1, "cells")].map(|(at, name)| [place(at, name)]);
        assert_eq!(one, [arena.clone(), cells, arena]);
        let two = [0, 1].map(|turn| shown(&["room", "room"], turn));
        let expected = [
            [room(0, "any"), room(1, "any")],
            [room(2, "any"), room(3, "any")],
        ];
        assert_eq!(two, expected);
    }

    #[test]
    fn one_place_or_room_can_be_named() {
        let mut library = library();
        let mut snapshot = example(&library);
        let one = |name: &str, library: &Library, snapshot: &Snapshot| {
            slides(&owned(&[name]), 0, library, snapshot)
        };
        assert_eq!(
            one("places/tower", &library, &snapshot),
            [named(place(5, "tower"))]
        );
        assert_eq!(
            one("rooms/garden", &library, &snapshot),
            [named(room(2, "garden"))]
        );
        // The first of the projects that have it.
        let name = snapshot.repos[3].name.clone();
        snapshot.places.insert(name, "tower".to_owned());
        assert_eq!(
            one("places/tower", &library, &snapshot),
            [named(place(3, "tower"))]
        );
        // Nobody has it: the first project lends itself.
        assert_eq!(
            one("places/hold", &library, &snapshot),
            [named(place(0, "hold"))]
        );
        let crypt = library.rooms["hold"].clone();
        library.rooms.insert("crypt".to_owned(), crypt);
        assert_eq!(
            one("rooms/crypt", &library, &snapshot),
            [named(room(0, "crypt"))]
        );
        snapshot.repos.clear();
        assert_eq!(one("places/tower", &library, &snapshot), []);
    }

    #[test]
    fn what_is_told_of_a_screen_asks_for_it() {
        let mut library = library();
        let crypt = library.rooms["hold"].clone();
        library.rooms.insert("crypt".to_owned(), crypt);
        let snapshot = example(&library);
        let bug = Slide::Fight("bug".to_owned());
        for (short, full, slide) in [
            ("tower", "places/tower", named(place(5, "tower"))),
            ("rooms/tower", "rooms/tower", named(room(5, "tower"))),
            ("crypt", "rooms/crypt", named(room(0, "crypt"))),
            ("bug", "foes/bug", bug),
            ("title", "title", title()),
            ("chart", "chart", Slide::Chart),
            ("spells", "spells", Slide::List("spells".to_owned())),
        ] {
            assert_eq!(slide.to_string(), full);
            for name in [short, full] {
                let shown = slides(&owned(&[name]), 0, &library, &snapshot);
                assert_eq!(shown, std::slice::from_ref(&slide), "{name}");
            }
        }
        for all in NOT_LISTS {
            assert_ne!(slides(&owned(&[all]), 0, &library, &snapshot), [], "{all}");
        }
    }

    #[test]
    fn a_place_without_its_room_borrows_one() {
        let mut library = library();
        let harbour = library.places["hold"].clone();
        library.places.insert("harbour".to_owned(), harbour);
        let mut snapshot = example(&library);
        snapshot.repos = (0..60).map(|n| repo(&format!("p{n}"), 1, 0)).collect();
        let borrowed = |library: &Library, snapshot: &Snapshot| {
            let room = |repo: &Repo| room_of("harbour", repo, library).to_owned();
            let rooms = snapshot
                .repos
                .iter()
                .map(|repo| (repo.name.clone(), room(repo)));
            rooms.collect::<BTreeMap<_, _>>()
        };
        let rooms = borrowed(&library, &snapshot);
        // Among many projects each of the shipped rooms has its turn.
        let lent: BTreeSet<_> = rooms.values().map(String::as_str).collect();
        assert_eq!(lent, shipped("rooms").into_iter().collect());
        // Neither the order of the projects nor a new room changes what a project has.
        snapshot.repos.reverse();
        let another = library.rooms["hold"].clone();
        library.rooms.insert("a-crypt".to_owned(), another.clone());
        assert_eq!(borrowed(&library, &snapshot), rooms);
        let shown = slides(&owned(&["rooms/harbour"]), 0, &library, &snapshot);
        let lent = room(0, &rooms[&snapshot.repos[0].name]);
        assert_eq!(shown, [named(lent)]);
        // Until the place has a room of its own.
        library.rooms.insert("harbour".to_owned(), another);
        let mut all = borrowed(&library, &snapshot).into_values();
        assert!(all.all(|room| room == "harbour"));
    }

    /// The room of the first project at a turn.
    fn first_room(turn: u64, library: &Library, snapshot: &Snapshot) -> Slide {
        next_room(0, "arena", turn, library, snapshot)
    }

    #[test]
    fn a_project_has_a_new_room_in_each_game() {
        let library = library();
        let snapshot = example(&library);
        let first = first_room(1, &library, &snapshot);
        assert!(matches!(first, Slide::Dug { .. }), "{first}");
        assert_eq!(first, first_room(1, &library, &snapshot));
        // Another turn, another day, another project and another person.
        let mut others = [(); 4].map(|()| snapshot.clone());
        others[1].collected = "2027-01-01".to_owned();
        others[2].repos.remove(0);
        others[3].login = "octo-friend".to_owned();
        for (turn, other) in [2, 1, 1, 1].into_iter().zip(&others) {
            assert_ne!(first_room(turn, &library, other), first, "{turn}");
        }
        // What the project has or did changes nothing.
        let mut busy = snapshot.clone();
        (busy.repos[0].stars, busy.repos[0].issues) = (7, 0);
        busy.days.clear();
        assert_eq!(first_room(1, &library, &busy), first);
    }

    #[test]
    fn no_project_has_a_room_twice_in_a_month() {
        let library = library();
        let mut snapshot = example(&library);
        let (mut shipped, mut all) = (0, 0);
        for project in 0..12 {
            snapshot.repos[0].name = format!("octo-hero/p{project}");
            let mut rooms: Vec<Slide> = Vec::new();
            for day in 0..30 {
                snapshot.collected = civil_date(20_817 + day);
                let slide = first_room(100 + day as u64, &library, &snapshot);
                shipped += usize::from(matches!(slide, Slide::Room { .. }));
                // By what one sees of it: the seed alone would make two rooms different.
                let mut slide = slide;
                if let Slide::Dug { room, .. } = &mut slide {
                    room.place.seed = 0;
                }
                assert!(!rooms.contains(&slide), "{project}, day {day}: {slide}");
                rooms.push(slide);
            }
            all += rooms.len();
        }
        // About one in seven.
        assert!((all / 9..all / 5).contains(&shipped), "{shipped} of {all}");
    }

    /// The screens of the game of a turn, with what comes by chance.
    fn game(show: &[&str], turn: u64, library: &Library, snapshot: &Snapshot) -> Vec<Slide> {
        let show = owned(show);
        let mut slides = slides(&show, turn, library, snapshot);
        surprise(
            &mut slides,
            &BTreeSet::new(),
            false,
            turn,
            library,
            snapshot,
        );
        slides
    }

    /// The weather of a game, which is one for all its places.
    fn sky(slides: &[Slide]) -> Weather {
        let skies = slides.iter().filter_map(|slide| match slide {
            Slide::Place { weather, .. } => Some(*weather),
            _ => None,
        });
        let skies: BTreeSet<Weather> = skies.collect();
        assert_eq!(skies.len(), 1, "{skies:?}");
        *skies.first().unwrap()
    }

    /// What the party meets in a game, once at most.
    fn met(slides: &[Slide]) -> Option<Encounter> {
        let rooms = slides.iter().filter_map(|slide| match slide {
            Slide::Dug { room, .. } => room.meeting.as_ref(),
            _ => None,
        });
        let met: Vec<Encounter> = rooms.map(|meeting| meeting.encounter).collect();
        assert!(met.len() < 2, "{met:?}");
        met.first().copied()
    }

    #[test]
    fn half_of_the_games_have_weather_and_as_many_an_encounter() {
        const DAYS: usize = 120;
        let library = library();
        let mut snapshot = example(&library);
        let (mut before, mut skies, mut meetings) = ((Weather::Clear, None), 0, 0);
        let mut seen = (BTreeSet::new(), BTreeSet::new());
        for day in 0..DAYS {
            snapshot.collected = civil_date(20_817 + day as i64);
            let slides = game(&["project", "project"], day as u64, &library, &snapshot);
            let again = game(&["project", "project"], day as u64, &library, &snapshot);
            assert_eq!(slides, again);
            let now = (sky(&slides), met(&slides));
            assert!(
                now.0 == Weather::Clear || now.0 != before.0,
                "{day}: {now:?}"
            );
            assert!(now.1.is_none() || now.1 != before.1, "{day}: {now:?}");
            skies += usize::from(now.0 != Weather::Clear);
            meetings += usize::from(now.1.is_some());
            seen.0.insert(now.0);
            seen.1.extend(now.1);
            before = now;
        }
        let half = DAYS / 3..=DAYS * 2 / 3;
        assert!(
            half.contains(&skies) && half.contains(&meetings),
            "{skies}, {meetings}"
        );
        assert_eq!((seen.0.len(), seen.1.len()), (5, 6));
    }

    #[test]
    fn what_is_asked_for_by_its_name_is_plain() {
        let mut library = library();
        let harbour = library.places["hold"].clone();
        library.places.insert("harbour".to_owned(), harbour);
        let snapshot = example(&library);
        let named = ["places/tower", "rooms/hold", "arena"];
        let (mut skies, mut meetings) = (0, 0);
        for turn in 0..40 {
            assert_eq!(
                game(&named, turn, &library, &snapshot),
                slides(&owned(&named), turn, &library, &snapshot)
            );
            // The room that a place without its own borrows, too, whichever other screens there are.
            let show = ["rooms/harbour", "project", "places/tower", "project"];
            let shown = game(&show, turn, &library, &snapshot);
            assert_eq!(
                shown[0],
                slides(&owned(&show), turn, &library, &snapshot)[0]
            );
            let seen = shown.iter().filter_map(|slide| match slide {
                Slide::Place {
                    weather, is_named, ..
                } => Some((*is_named, *weather)),
                _ => None,
            });
            let seen: BTreeSet<_> = seen.collect();
            // One for the projects, also for that of the tower, and none for what is named.
            assert!(
                seen.len() == 2 && seen.contains(&(true, Weather::Clear)),
                "{seen:?}"
            );
            // As are all the screens that are shown alone, to look at them.
            let bare = |name: &str| {
                let config = Config::default().only(name, &library).unwrap();
                let (names, screens, _) =
                    play(&owned(&[name]), turn, &config, &library, &snapshot).unwrap();
                let shown = (names, screens);
                shown
                    == run(
                        bare(&slides(&owned(&[name]), turn, &library, &snapshot)),
                        turn,
                        &config,
                        &library,
                        &snapshot,
                    )
                    .unwrap()
            };
            assert!(turn > 2 || (bare("place") && bare("room")), "{turn}");
            // A picture of one screen is a game all the same.
            skies +=
                usize::from(sky(&game(&["place"], turn, &library, &snapshot)) != Weather::Clear);
            meetings += usize::from(met(&game(&["room"], turn, &library, &snapshot)).is_some());
        }
        assert!(skies > 10 && meetings > 8, "{skies}, {meetings}");
    }

    #[test]
    fn an_encounter_in_a_room_of_a_file_leaves_it_as_it_is() {
        let mut library = library();
        library.own_rooms = library.rooms.keys().cloned().collect();
        let snapshot = example(&library);
        let mut meetings = 0;
        for turn in 0..60 {
            let shown = game(&["room", "room"], turn, &library, &snapshot);
            meetings += usize::from(met(&shown).is_some());
            // Neither the report nor the map tells it from the room of the file.
            let plain = slides(&owned(&["room", "room"]), turn, &library, &snapshot);
            assert_eq!(names(&shown), names(&plain));
            for (slide, plain) in shown.iter().zip(&plain) {
                let [(room, _), (own, _)] =
                    [slide, plain].map(|slide| room_in(slide, &library).unwrap());
                assert_eq!(room.place, own.place);
            }
        }
        assert!(meetings > 10, "{meetings}");
    }

    #[test]
    fn a_room_of_ones_own_is_always_the_one_of_its_place() {
        let dir = scratch("own-rooms");
        let hold = include_str!("../assets/rooms/hold.toml");
        write(&dir, "rooms/arena.toml", hold);
        let library = Library::load(Some(&dir)).unwrap();
        fs::remove_dir_all(dir).unwrap();
        let snapshot = example(&library);
        for turn in 0..100 {
            assert_eq!(first_room(turn, &library, &snapshot), room(0, "arena"));
            // It is nobody else's.
            let other = next_room(1, "cells", turn, &library, &snapshot);
            assert_ne!(other, room(1, "arena"), "{turn}");
        }
    }

    #[test]
    fn custom_places_and_foes_join_in() {
        let mut library = library();
        let harbour = library.places["hold"].clone();
        library.places.insert("harbour".to_owned(), harbour);
        let intern = library.foes["bug"].clone();
        library.foes.insert("intern".to_owned(), intern);
        let mut snapshot = example(&library);
        let shown = slides(&owned(&["place"]), 3, &library, &snapshot);
        assert_eq!(shown, [place(3, "harbour")]);
        let config = Config::default();
        assert!(draw(&shown[0], &[], 0, &config, &library, &snapshot).is_some());
        // Every foe has its week, also the new one.
        let mut foes = BTreeSet::new();
        for week in 0..library.foes.len() as i64 {
            snapshot.collected = civil_date(20_817 + week * 7);
            let shown = slides(&owned(&["fight"]), 0, &library, &snapshot);
            assert!(draw(&shown[0], &[], 0, &config, &library, &snapshot).is_some());
            let [Slide::Fight(foe) | Slide::Rest { foe, .. }] = &shown[..] else {
                panic!("{shown:?} is no fight");
            };
            foes.insert(foe.clone());
        }
        assert!(foes.iter().eq(library.foes.keys()));
    }

    #[test]
    fn a_screen_shows_the_profile_as_the_configuration_wants_it() {
        let library = library();
        let snapshot = example(&library);
        let config = Config {
            agents: "goose, auto".to_owned(),
            hero: Hero {
                glyph: '★',
                ink: Ink::PINK,
            },
            skip_languages: owned(&["Jupyter Notebook"]),
            ..Config::default()
        };
        let first = |slide: &Slide| {
            let scene = draw(slide, &[], 0, &config, &library, &snapshot).unwrap();
            alone(slide, &[], scene, &library, &snapshot).swap_remove(0)
        };
        let hero = cell('★', Ink::PINK, Ink::BLACK);
        let goose = cell('♪', Ink::WHITE, Ink::BLACK);

        for (slide, map) in [
            (title(), &library.titles["fire"].place.map),
            (place(2, "tower"), &library.places["tower"].map),
        ] {
            let grid = first(&slide);
            for (letter, look) in [(Letter::Hero, hero), (Letter::Agent, goose)] {
                let (x, y) = map.spots(letter)[0];
                assert_eq!(grid.get(x, y), look, "{slide:?}: {letter:?}");
            }
        }
        assert!(says(&first(&place(2, "tower")), 1, 0, "atlas", Ink::CREAM));
        // The third of the projects shown has the third cell of the minimap.
        let grid = first(&room(2, "hold"));
        assert_eq!(grid.get(3, 1), cell('🭽', Ink::KHAKI, Ink::MOSS));
        assert_eq!(grid.get(3, 2), cell('🭽', Ink::KHAKI, Ink::BLACK));
        assert_eq!(grid.get(10, 7), hero);

        let grid = first(&Slide::List("party".to_owned()));
        let level = format!("Ŀ{}", snapshot.level());
        assert!(says(&grid, 1, 0, &level, Ink::CREAM));
        assert!(says(&grid, 5, 3, "Goose", Ink::WHITE));
        let grid = first(&Slide::List("spells".to_owned()));
        assert_eq!(grid.get(3, 10), cell('⊡', Ink::GOLD, Ink::BLACK));
        // The open issues of the six projects.
        assert!(says(&first(&Slide::Chart), 2, 9, "31", Ink::PINK));
        let grid = first(&Slide::Fight("leak".to_owned()));
        assert!(says(&grid, 8, 2, "Leak", Ink::GREEN));
    }

    /// Each kind of screen has a test of its own, so that cargo weighs them side by side. They print
    /// the size of each, with `--nocapture`, and see that the same turn always plays the same.
    /// The example, with what the games before this one left when `change` is done to what they saw.
    fn with_news(library: &Library, change: &[(&str, serde_json::Value)]) -> Snapshot {
        let mut snapshot = example(library);
        snapshot.advance();
        let day = std::mem::replace(&mut snapshot.collected, "2026-12-29".to_owned());
        snapshot.compare(BTreeSet::new());
        let rooms = owned(&["room"; 6]);
        let (_, _, told) = play(&rooms, 0, &Config::default(), library, &snapshot).unwrap();
        snapshot.remember(&[told]);
        snapshot.collected = day;
        let mut seen = serde_json::to_value(snapshot.seen.take()).unwrap();
        for (key, value) in change {
            *seen.pointer_mut(&format!("/after/{key}")).unwrap() = value.clone();
        }
        snapshot.seen = serde_json::from_value(seen).unwrap();
        snapshot.compare(BTreeSet::new());
        snapshot
    }

    #[test]
    fn a_game_shows_the_news_it_tells() {
        let library = library();
        let floor = ("floor", serde_json::json!(39));
        let star = ("projects/octo-hero~1lantern/stars", serde_json::json!(1));
        let new = ("new", serde_json::json!(["octo-hero/lantern"]));
        let game = |show: &[&str], turn, config: &Config, snapshot: &Snapshot| {
            play(&owned(show), turn, config, &library, snapshot).unwrap()
        };
        let config = Config::default();
        let old = with_news(&library, &[]);
        let snapshot = with_news(&library, &[floor.clone(), star.clone()]);
        let show = ["title", "project"];
        let (names, screens, told) = game(&show, 0, &config, &snapshot);
        assert_eq!(told.news, [News::Floor { from: 39 }, News::Star(0)]);
        let (others, without, told) = game(&show, 0, &config, &old);
        assert_eq!((others, told.news.len()), (names, 0));
        // The way down comes before the room, by itself too.
        assert_eq!(screens[2].len(), without[2].len() + 40);
        let alone = game(&["room"], 0, &config, &snapshot).1;
        assert_eq!(alone.concat().len(), screens[2].len());

        // The door opens within the time of any other place.
        let snapshot = with_news(&library, &[new, star, floor]);
        let (_, screens, told) = game(&["title", "place"], 0, &config, &snapshot);
        assert_eq!((told.news, screens[1].len()), (vec![News::Project(0)], 40));

        // What is asked for by its name shows none, and neither does a plain game.
        for name in ["places/arena", "rooms/arena"] {
            let told = game(&["title", name], 0, &config, &snapshot).2;
            assert_eq!(told.news, [], "{name}");
        }
        let (names, _, told) = game(&show, 0, &plain(), &snapshot);
        assert_eq!((names.len(), told.news.len()), (3, 0));
    }

    #[test]
    fn a_room_with_news_has_no_encounter() {
        let library = library();
        let stars = |at: usize| {
            let name = Snapshot::example().repos[at].name.replace('/', "~1");
            format!("projects/{name}/stars")
        };
        let star = stars(0);
        let snapshot = with_news(&library, &[(&star, serde_json::json!(1))]);
        let show = owned(&["project", "project"]);
        let mut elsewhere = 0;
        // The first project is in every third game.
        for turn in (0..60).step_by(3) {
            let mut slides = slides(&show, turn, &library, &snapshot);
            surprise(
                &mut slides,
                &BTreeSet::from([1]),
                false,
                turn,
                &library,
                &snapshot,
            );
            let met = slides
                .iter()
                .map(|slide| matches!(slide, Slide::Dug { room, .. } if room.meeting.is_some()));
            let met: Vec<bool> = met.collect();
            assert!(!met[1], "{turn}");
            elsewhere += usize::from(met[3]);
            let game = play(&show, turn, &Config::default(), &library, &snapshot).unwrap();
            assert_eq!(game.2.news, [News::Star(0)], "{turn}");
            assert!(
                game.1
                    == run(
                        slides
                            .into_iter()
                            .enumerate()
                            .map(|(nth, slide)| {
                                let news = if nth == 1 {
                                    vec![News::Star(0)]
                                } else {
                                    Vec::new()
                                };
                                (slide, news)
                            })
                            .collect(),
                        turn,
                        &Config::default(),
                        &library,
                        &snapshot,
                    )
                    .unwrap()
                    .1,
                "{turn}"
            );
        }
        assert!(elsewhere > 3, "{elsewhere}");
    }

    #[test]
    fn a_game_with_great_news_is_clear() {
        let library = library();
        let snapshot = example(&library);
        let show = owned(&["project", "project"]);
        let skies = |is_clear| {
            let all = (0..30).flat_map(|turn| {
                let mut slides = slides(&show, turn, &library, &snapshot);
                let busy = BTreeSet::new();
                surprise(&mut slides, &busy, is_clear, turn, &library, &snapshot);
                slides.into_iter().filter_map(|slide| match slide {
                    Slide::Place { weather, .. } => Some(weather),
                    _ => None,
                })
            });
            all.filter(|&sky| sky != Weather::Clear).count()
        };
        assert_eq!(skies(true), 0);
        assert!(skies(false) > 10);
        // At some turn there is weather, which a star leaves and a new floor does not.
        let star = ("projects/octo-hero~1lantern/stars", serde_json::json!(1));
        let floor = ("floor", serde_json::json!(39));
        let streak = ("streak", serde_json::json!(99));
        let show = owned(&["place", "room", "room", "party"]);
        let place = |news: &[(&str, serde_json::Value)], turn| {
            let snapshot = with_news(&library, news);
            play(&show, turn, &Config::default(), &library, &snapshot)
                .unwrap()
                .1
                .swap_remove(0)
        };
        let turns = |news: &[(&str, serde_json::Value)]| {
            (0..12)
                .filter(|&turn| place(news, turn) != place(&[], turn))
                .count()
        };
        assert_eq!(turns(&[star]), 0);
        assert!(turns(&[floor]) > 2 && turns(&[streak]) > 2);
    }

    #[test]
    fn the_first_picture_shows_what_is_new() {
        let library = library();
        let new = |key: &str, value| with_news(&library, &[(key, value)]);
        let star = new("projects/octo-hero~1lantern/stars", serde_json::json!(340));
        let floor = new("floor", serde_json::json!(39));
        let door = new("new", serde_json::json!(["octo-hero/lantern"]));
        let level = new("level", serde_json::json!(21));
        let old = with_news(&library, &[]);
        let game = |show: &[&str], snapshot| {
            let config = Config::default();
            let (_, screens, told) = play(&owned(show), 0, &config, &library, snapshot).unwrap();
            (screens, told.news.len())
        };
        for (show, snapshot, has_landed) in [
            // 342 stars, one of which has come down.
            (&["room"][..], &star, Some(true)),
            (&["room", "chart"], &star, Some(true)),
            (&["room"], &floor, None),
            (&["room", "chart"], &floor, None),
            (&["place", "chart"], &door, None),
            (&["party", "chart"], &level, None),
            (&["party"], &level, None),
        ] {
            let ((screens, told), (_, none)) = (game(show, snapshot), game(show, &old));
            assert_eq!((told, none), (1, 0), "{show:?}");
            let first = &screens[0][0];
            let digit = |x, c, inks: &[Ink]| {
                inks.iter()
                    .any(|&ink| first.get(x, 0) == cell(c, ink, Ink::BLACK))
            };
            match (show[0], has_landed) {
                (_, Some(_)) => assert!(digit(14, '2', &[Ink::GOLD, Ink::WHITE])),
                ("room", _) => assert!(says(first, 4, 13, "Floor 40", Ink::GOLD)),
                ("party", _) => assert!(digit(3, '3', &[Ink::CREAM])),
                // Its door has gone.
                _ => {
                    let slide = place(0, "arena");
                    let clear = draw(&slide, &[], 0, &Config::default(), &library, &old);
                    assert!(*first == clear.unwrap().frames[place::STILL]);
                }
            }
            // Nothing is lost: what comes before is at the end of the loop.
            assert_eq!(
                screens.len(),
                show.len() + 1 - usize::from(show == ["room"] && has_landed.is_some())
            );
        }
    }

    #[test]
    fn a_party_of_one_has_time_for_two_pieces_of_news() {
        let library = library();
        let mut snapshot = with_news(
            &library,
            &[
                ("agents/claude/level", serde_json::json!(12)),
                ("agents/claude/hearts", serde_json::json!(3)),
            ],
        );
        snapshot.agents.truncate(1);
        for show in [&["party"][..], &["party", "chart"]] {
            let (_, screens, told) =
                play(&owned(show), 0, &Config::default(), &library, &snapshot).unwrap();
            assert_eq!(told.news.len(), 2);
            // From the first one, at the end of the loop, to the second, two hearts more in one go.
            let early = &screens[screens.len() - 1];
            let party = [&early[..], &screens[0][..]].concat();
            assert_eq!(party.len(), 36, "{show:?}");
            let hearts = |c| {
                let inks = [Ink::WINE, Ink::WHITE, Ink::GOLD];
                let is = |grid: &&Grid| {
                    inks.iter()
                        .any(|&ink| grid.get(10, 4) == cell(c, ink, Ink::BLACK))
                };
                party[..34].iter().filter(is).count()
            };
            assert_eq!(
                (hearts('3'), hearts('4'), hearts('5')),
                (20, 0, 14),
                "{show:?}"
            );
            // The pull requests are those there are, all the time.
            let count = |grid: &Grid| says(grid, 6, 5, "200", Ink::CREAM);
            assert!(party[..34].iter().all(count), "{show:?}");
        }
    }

    #[test]
    fn the_party_alone_tells_of_an_agent_on_its_page() {
        let library = library();
        // The fifth agent is on the second page of three, from moment 36 on.
        let level = ("agents/devin/level", serde_json::json!(1));
        let snapshot = with_news(&library, &[level]);
        let party = owned(&["party"]);
        let played = |snapshot| play(&party, 0, &Config::default(), &library, snapshot).unwrap();
        let (_, news, told) = played(&snapshot);
        assert_eq!(told.news.len(), 1);
        let (_, plain, _) = played(&with_news(&library, &[]));
        // The first picture is that with all the news, and what comes before is at the end.
        assert_eq!((news[0].len(), news[1].len()), (108 - 56, 56));
        let news = [&news[1][..], &news[0][..]].concat();
        let changed = (0..news.len()).filter(|&t| news[t] != plain[0][t]);
        let changed: Vec<usize> = changed.collect();
        assert_eq!((changed[0], changed[changed.len() - 1]), (36, 71));
        // Nor is it told where a list of nobody leaves the party with others.
        let game = owned(&["party", "spells"]);
        let (names, _, told) = play(&game, 0, &Config::default(), &library, &snapshot).unwrap();
        assert_eq!((names.len(), told.news.len()), (2, 0));
        let mut mute = snapshot;
        mute.languages.clear();
        let (names, _, told) = play(&game, 0, &Config::default(), &library, &mute).unwrap();
        assert_eq!((names.len(), told.news.len()), (1, 1));
    }

    mod weight {
        use super::*;

        const SCREEN: usize = 2_000_000;
        const GAME: usize = 5_000_000;

        /// Every project has this many stars and issues: 99 take every spot of a map, and 0 none.
        fn filled(count: u32) -> Snapshot {
            let mut snapshot = example(&Library::load(None).unwrap());
            for repo in &mut snapshot.repos {
                (repo.stars, repo.issues) = (count, count);
            }
            snapshot
        }

        /// Draws a game of the shipped screens as a GIF, which must be below `most` bytes.
        fn weigh(
            show: &[String],
            turn: u64,
            config: &Config,
            snapshot: &Snapshot,
            most: usize,
        ) -> Vec<u8> {
            let library = Library::load(None).unwrap();
            let played = || {
                let (names, screens, _) = play(show, turn, config, &library, snapshot).unwrap();
                (names, screens)
            };
            weigh_game_of(&show.join(" "), turn, snapshot, &played, most)
        }

        /// What `played` gives must be the same each time, and below `most` bytes.
        fn weigh_game_of(
            what: &str,
            turn: u64,
            snapshot: &Snapshot,
            played: &dyn Fn() -> (Vec<String>, Vec<Vec<Grid>>),
            most: usize,
        ) -> Vec<u8> {
            let start = Instant::now();
            let game = played();
            assert!(game == played(), "{what}, turn {turn}: it changes");
            let gif = encode(&game.1).unwrap();
            let issues = snapshot.repos[0].issues;
            let (size, time) = (gif.len(), start.elapsed().as_secs_f32());
            let kilobytes = size.div_ceil(1000);
            println!("| {what}, turn {turn}, {issues} issues | {kilobytes} KB | {time:.1} s |");
            assert!(size < most, "{what}, turn {turn}, {issues} issues: {size}");
            let moments: usize = game.1.iter().map(Vec::len).sum();
            assert!(moments < 600, "{what}, turn {turn}: more than a minute");
            gif
        }

        fn weigh_each(names: impl Iterator<Item = String>, snapshot: &Snapshot) {
            for name in names {
                weigh(&[name], 0, &Config::default(), snapshot, SCREEN);
            }
        }

        /// The game there is when nothing is configured, with every spot taken.
        fn weigh_game(turn: u64) -> Vec<u8> {
            let config = Config::default();
            let show = &config.pictures[0].show;
            weigh(show, turn, &config, &filled(99), GAME)
        }

        /// Places or rooms, with every spot taken and with none.
        fn weigh_maps(names: impl Iterator<Item = String> + Clone) {
            weigh_each(names.clone(), &filled(99));
            let mut bare = filled(0);
            bare.agents.clear();
            weigh_each(names, &bare);
        }

        #[test]
        #[ignore = "encodes every shipped place, best in release"]
        fn every_place_is_light() {
            let places = Library::load(None).unwrap().places;
            weigh_maps(places.keys().map(|name| format!("places/{name}")));
        }

        #[test]
        #[ignore = "encodes every shipped room, best in release"]
        fn every_room_is_light() {
            let rooms = Library::load(None).unwrap().rooms;
            weigh_maps(rooms.keys().map(|name| format!("rooms/{name}")));
            // Some of those that no file has.
            for turn in 1..=12 {
                weigh(
                    &owned(&["room"]),
                    turn,
                    &Config::default(),
                    &filled(99),
                    SCREEN,
                );
            }
        }

        #[test]
        #[ignore = "encodes every shipped fight, best in release"]
        fn every_fight_is_light() {
            let foes = Library::load(None).unwrap().foes.into_keys();
            weigh_each(foes.map(|name| format!("foes/{name}")), &filled(99));
            // The largest one in some of its looks, with the strongest aura, up to a triumph and its loot.
            let mut long = filled(99);
            let last = long.days.len() - 8;
            long.days[last..].iter_mut().for_each(|day| day.count = 99);
            let mut come = long.come();
            come.streak = 365;
            long.progress = Some(come);
            for turn in 1..=4 {
                let backlog = owned(&["foes/backlog"]);
                weigh(&backlog, turn, &Config::default(), &long, SCREEN);
            }
        }

        #[test]
        #[ignore = "encodes every rest and every chapter, best in release"]
        fn every_rest_and_every_chapter_is_light() {
            let mut snapshot = filled(99);
            let fight = owned(&["fight"]);
            let last = snapshot.days.len() - 8;
            for count in [30, 3, 1] {
                snapshot.days[last..]
                    .iter_mut()
                    .for_each(|day| day.count = count);
                weigh(&fight, 0, &Config::default(), &snapshot, SCREEN);
            }
            snapshot.days.clear();
            for turn in 0..Rest::ALL.len() as u64 {
                weigh(&fight, turn, &Config::default(), &snapshot, SCREEN);
            }
        }

        #[test]
        #[ignore = "encodes every other shipped screen, best in release"]
        fn every_title_and_list_and_the_chart_are_light() {
            let (library, snapshot) = (Library::load(None).unwrap(), filled(99));
            for turn in 0..library.titles.len() as u64 {
                let title = owned(&["title"]);
                weigh(&title, turn, &Config::default(), &snapshot, SCREEN);
            }
            let chart = "chart".to_owned();
            weigh_each(library.lists.into_keys().chain([chart]), &snapshot);
        }

        const SKIES: [Weather; 4] = [Weather::Rain, Weather::Snow, Weather::Fog, Weather::Night];

        #[test]
        #[ignore = "encodes every place in every weather and every encounter, best in release"]
        fn every_weather_and_every_encounter_is_light() {
            let (config, snapshot) = (Config::default(), filled(99));
            let library = Library::load(None).unwrap();
            let weigh = |what: &str, slide: &Slide| {
                let played = || {
                    run(
                        bare(std::slice::from_ref(slide)),
                        0,
                        &config,
                        &library,
                        &snapshot,
                    )
                    .unwrap()
                };
                weigh_game_of(what, 0, &snapshot, &played, SCREEN);
            };
            for (name, weather) in library
                .places
                .keys()
                .flat_map(|name| SKIES.map(|weather| (name, weather)))
            {
                let place = Slide::Place {
                    project: 0,
                    place: name.clone(),
                    weather,
                    is_named: false,
                };
                weigh(&format!("places/{name}, {weather:?}"), &place);
            }
            for encounter in Encounter::ALL {
                weigh(&format!("{encounter:?}"), &meeting(encounter));
            }
        }

        /// A room with an encounter.
        fn meeting(encounter: Encounter) -> Slide {
            let room = (0..).find_map(|seed| dig::room_with(encounter, seed, seed));
            Slide::Dug {
                project: 0,
                room: Box::new(room.unwrap()),
                file: None,
            }
        }

        /// The usual game with the heaviest of all that chance may bring, and the largest foe burst by a
        /// whole year of streak.
        #[test]
        #[ignore = "encodes eleven games, best in release"]
        fn the_heaviest_games_are_light() {
            let config = Config::default();
            let library = Library::load(None).unwrap();
            let mut snapshot = filled(99);
            let last = snapshot.days.len() - 8;
            snapshot.days[last..]
                .iter_mut()
                .for_each(|day| day.count = 30);
            let mut come = snapshot.come();
            (come.streak, come.floor) = (365, 41);
            snapshot.progress = Some(come);
            let show = &config.pictures[0].show;
            // The record is on the last day, whose blow may be of gold.
            snapshot.days[last + 6].count = 31;
            // The great ones have a clear sky. The snapshot is on the first floor of a zone.
            let floor = || News::Floor { from: 40 };
            let level = || News::Level { from: 1 };
            let clear = [
                [News::Project(0), floor()],
                [News::BestDay, floor()],
                [News::BestDay, News::Project(0)],
                [News::Streak(365), News::Star(0)],
                [News::Streak(365), level()],
            ];
            let skies = SKIES.map(|sky| (sky, [News::Issue(0), News::Star(0)]));
            // The heaviest two that leave the weather as it is. This agent is on the page of the turn.
            let rise = || News::AgentLevel {
                agent: "cursor".to_owned(),
                from: 1,
            };
            let pair = [Weather::Fog, Weather::Rain].map(|sky| (sky, [rise(), News::Star(0)]));
            let games = skies.into_iter().chain(pair);
            let games = games.chain(clear.map(|two| (Weather::Clear, two)));
            for (sky, two) in games {
                let mut slides = slides(show, 1, &library, &snapshot);
                let mut places = ["arena", "ruins"].into_iter();
                for slide in &mut slides {
                    match slide {
                        Slide::Place { place, weather, .. } => {
                            *place = places.next().unwrap().to_owned();
                            *weather = sky;
                        }
                        Slide::Fight(foe) => *foe = "backlog".to_owned(),
                        _ => {}
                    }
                }
                let room = slides
                    .iter()
                    .rposition(|slide| matches!(slide, Slide::Dug { .. }));
                slides[room.unwrap()] = meeting(Encounter::Secret);
                let mut slides = bare(&slides);
                for one in &two {
                    let nth = slides.iter().position(|(slide, _)| match one {
                        News::Project(_) => matches!(slide, Slide::Place { .. }),
                        News::BestDay => matches!(slide, Slide::Fight(_)),
                        News::Star(_) | News::Issue(_) | News::Floor { .. } => {
                            room_in(slide, &library).is_some()
                        }
                        // Those of the party.
                        _ => matches!(slide, Slide::List(_)),
                    });
                    let (slide, news) = &mut slides[nth.unwrap()];
                    // The first room is of whichever project has this turn.
                    news.push(match (one, room_in(slide, &library)) {
                        (News::Issue(_), Some((_, project))) => News::Issue(project),
                        (News::Star(_), Some((_, project))) => News::Star(project),
                        _ => one.clone(),
                    });
                }
                let played = || run(slides.clone(), 1, &config, &library, &snapshot).unwrap();
                weigh_game_of(
                    &format!("the usual game, {sky:?}, {two:?}"),
                    1,
                    &snapshot,
                    &played,
                    GAME,
                );
            }
        }

        // Three games have all six projects.

        #[test]
        #[ignore = "encodes a game twice, best in release"]
        fn the_first_game_is_light_and_always_the_same() {
            assert!(weigh_game(0) == weigh_game(0), "it changes");
        }

        #[test]
        #[ignore = "encodes a game, best in release"]
        fn the_second_game_is_light() {
            weigh_game(1);
        }

        #[test]
        #[ignore = "encodes a game, best in release"]
        fn the_third_game_is_light() {
            weigh_game(2);
        }

        #[test]
        #[ignore = "encodes a game, best in release"]
        fn a_game_with_every_agent_is_light() {
            let everybody = Config {
                agents: AGENTS.each_ref().map(|agent| agent.id).join(", "),
                ..Config::default()
            };
            let snapshot = example(&Library::load(None).unwrap());
            let show = &everybody.pictures[0].show;
            weigh(show, 0, &everybody, &snapshot, GAME);
        }
    }
}
