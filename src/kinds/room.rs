//! A project as a room in the tunnels, which the party walks through.

use super::{Hero, Scene, encounter};
use crate::data::Repo;
use crate::encounter::{self as meetings, Encounter};
use crate::grid::{Grid, SIDE};
use crate::paint::{self, Zone};
use crate::palette::Ink;
use crate::screen::{Letter, Map, Place, Room};
use crate::slots::{Pal, Scope};
use crate::story::room::Visit;

/// How many moments the party stands by the chest.
const REST: usize = 20;

/// How many moments after they stop the chest opens.
pub const OPENS: usize = 3;

/// How many moments after they stop a new star lands, and how many it takes for each cell.
const LANDS: usize = 4;
const FALL: usize = 2;

/// How many moments after they stop they strike the skull of a closed issue, how many the blow flies at
/// most, how many the skull is still there and how many its dust.
const STRIKES: usize = 5;
const FLIES: usize = 5;
const STANDS: usize = 8;
const DUST: usize = 2;

/// What is said of it, the longest that has room.
const CLOSED: [&str; 2] = ["Issue closed", "Closed!"];

/// Where the minimap has its projects, in their order: the second row goes back.
const MINIMAP: [(i32, i32); 6] = [(1, 1), (2, 1), (3, 1), (3, 2), (2, 2), (1, 2)];

/// Where the floor is written.
const DEPTH: (i32, i32) = (1, 4);

/// Draws the `visit` of the project of `scope` as `room`, made by the hero and the first two of `pals`,
/// from the moment they come in. The project is the one at `place`, counted from 0, of the `of` shown.
pub fn draw(
    room: &Room,
    visit: &Visit,
    scope: &Scope,
    pals: &[Pal],
    hero: &Hero,
    place: usize,
    of: usize,
) -> Scene {
    let frames = (0..visit.way.len() * 2 + REST).map(|t| {
        let mut grid = moment(room, visit, scope, pals, hero, t);
        minimap(&mut grid, place, of);
        grid
    });
    let mut frames: Vec<Grid> = frames.collect();
    if visit.beats
        && let Some((x, y, words)) = closed(room)
    {
        for grid in frames.iter_mut().skip(visit.stop * 2 + STRIKES + FLIES) {
            grid.say(x, y, words, Ink::CREAM, Ink::BLACK);
        }
    }
    depth(&mut frames, &room.place.map, scope.snapshot.come().floor);
    Scene { frames }
}

/// The same scene as a loop of its own. The room comes out of the dark and goes back into it, which
/// hides the jump from the way out to the way in.
pub fn alone(room: &Room, visit: &Visit, mut scene: Scene) -> Scene {
    let last = scene.frames.len() - 1;
    for (t, share) in [(0, 0.65), (1, 0.3), (last, 0.5)] {
        paint::dark(&mut scene.frames[t], room.place.seed, share);
    }
    scene.frames.rotate_left(still(room, visit));
    scene
}

/// The moment for whoever turns animations off, who sees only the first picture of a loop: not the dark, but
/// the open chest, and what is new has happened.
pub fn still(room: &Room, visit: &Visit) -> usize {
    let bites = if is_mimic(room) { encounter::BITES } else { 0 };
    let lands = visit.falls.map_or(0, |_| LANDS);
    let hits = if visit.beats { STRIKES + FLIES } else { 0 };
    visit.stop * 2 + (OPENS + bites).max(lands).max(hits)
}

/// The ink of the hero where the ground is of some zones. Agents never have the colour of the ground, but one
/// may choose it for the hero, who then is khaki.
pub fn hero_ink<'a>(hero: &Hero, zones: impl IntoIterator<Item = &'a Zone>) -> Ink {
    let mut soils = zones.into_iter().map(|zone| zone.soil.unwrap_or(Ink::NAVY));
    let is_hidden = soils.any(|soil| soil == hero.ink);
    if is_hidden { Ink::KHAKI } else { hero.ink }
}

fn is_mimic(room: &Room) -> bool {
    let meeting = room.meeting.as_ref();
    meeting.is_some_and(|meeting| meeting.encounter == Encounter::Mimic)
}

fn moment(room: &Room, visit: &Visit, scope: &Scope, pals: &[Pal], hero: &Hero, t: usize) -> Grid {
    let stops = visit.stop * 2;
    let is_here = t >= stops && (t < stops + REST || !visit.leaves);
    let reached = match t {
        _ if is_here => visit.stop,
        _ if t < stops => t / 2,
        _ => (t - REST) / 2,
    };
    // How long ago the party came to what it meets here.
    let meeting = room.meeting.as_ref();
    let since = meeting.and_then(|meeting| {
        let rest = if meeting.step > visit.stop { REST } else { 0 };
        t.checked_sub(meeting.step * 2 + rest)
    });
    let opened = meeting.and_then(|meeting| meeting.opened.as_ref());
    let opened = opened.filter(|_| since.is_some_and(|since| since >= encounter::OPENS));
    let opened = opened.map(|map| Place {
        map: map.clone(),
        ..room.place.clone()
    });

    let place = opened.as_ref().unwrap_or(&room.place);
    let (map, seed) = (&place.map, place.seed);
    // The skull that falls is there too, over those of the open issues.
    let one_more = scope.repo.map(|repo| Repo {
        issues: repo.issues.saturating_add(u32::from(visit.beats)),
        ..repo.clone()
    });
    let repo = one_more.as_ref();
    let mut skulls = super::skulls(map, &Scope { repo, ..*scope });
    let (left, top) = room.chest;
    // In the tunnels shadows fall straight down, and the party casts none.
    let shaded = skulls.iter().map(|&(spot, _)| spot).chain([room.chest]);
    let shaded = shaded.flat_map(|(x, y)| [(x, y), (x, y + 1)]);
    let met = meeting.into_iter().flat_map(|meeting| &meeting.cells);
    let shaded = shaded.chain(met.copied()).collect();

    let mut grid = Grid::new();
    paint::cave_water(&mut grid, &super::cells(map, Letter::Water), seed, t);
    let zone = paint::zone(scope.snapshot.come().floor);
    paint::tunnel(&mut grid, map, zone, seed);
    super::land(&mut grid, place, &shaded, zone.soil, t);

    let is_open = t >= stops + OPENS;
    let bites = is_mimic(room) && is_open && t < stops + OPENS + encounter::BITES;
    if bites {
        // An eye above, and jaws that open and close.
        let jaws = if t / 2 % 2 == 0 { '⋒' } else { '⊔' };
        grid.put(left, top, jaws, Ink::WINE, Ink::BLACK);
        grid.put(left, top - 1, '◉', Ink::CREAM, Ink::BLACK);
        grid.put(left, top + 1, '!', Ink::GOLD, Ink::BLACK);
    } else {
        let chest = if is_open { '⊔' } else { '⧇' };
        grid.put(left, top, chest, Ink::GOLD, Ink::BLACK);
    }
    if is_open && !bites && is_here && visit.star && visit.falls.is_none() {
        let ink = if t % 2 == 0 { Ink::GOLD } else { Ink::CREAM };
        grid.put(left, top - 1, '★', ink, Ink::BLACK);
    }

    let spots: Vec<(i32, i32)> = skulls.iter().map(|&(spot, _)| spot).collect();
    let beaten = beaten(visit, &spots);
    let blow = beaten.and_then(|(_, flies)| Some((t.checked_sub(stops + STRIKES)?, flies)));
    // Where the open issues fill every spot, another takes its place at once.
    let issues = scope.repo.map_or(0, |repo| repo.issues as usize);
    let is_full = issues >= map.spots(Letter::Foe).len();
    if let Some((since, flies)) = blow
        && since >= flies
        && !(is_full && since >= flies + STANDS)
    {
        skulls.retain(|&(spot, _)| Some(spot) != beaten.map(|(spot, _)| spot));
    }
    for (i, ((x, y), skull)) in skulls.into_iter().enumerate() {
        let step = t / 12 % 2 == i % 2 && (t + i * 4) / 5 % 2 == 0;
        paint::creature(&mut grid, x, y, skull, Ink::PINK, step);
    }
    let mut party = vec![(hero.glyph, hero_ink(hero, [zone]))];
    party.extend(pals.iter().take(2).map(|pal| (pal.glyph, pal.ink)));
    if let Some(meeting) = meeting {
        let walk = (reached, party.len());
        encounter::draw(&mut grid, meeting, map, &visit.way, walk, since, t);
    }
    // Whoever is ahead is drawn later, over the others.
    for (i, (glyph, ink)) in party.into_iter().enumerate().rev() {
        if let Some(behind) = reached.checked_sub(i * 2) {
            let (x, y) = visit.way[behind];
            let jumps = meeting.is_some_and(|meeting| encounter::is_in_the_air(meeting, behind));
            let y = y - i32::from(jumps);
            let step = !is_here && (t + i * 3) / 5 % 2 == 0;
            paint::creature(&mut grid, x, y, glyph, ink, step);
        }
    }
    if let (Some((spot, _)), Some((since, flies))) = (beaten, blow) {
        let lasts = STANDS + if is_full { 0 } else { DUST };
        if since < flies + lasts {
            beat(&mut grid, visit.way[visit.stop], spot, since, flies);
        }
    }
    let landed = t.checked_sub(stops + LANDS);
    if visit.falls.is_some() {
        star(&mut grid, landing(room, visit, &spots), t, stops + LANDS);
    }
    // The star counts as soon as it has landed.
    let earlier = scope.repo.map(|repo| Repo {
        stars: visit
            .falls
            .filter(|_| landed.is_none())
            .unwrap_or(repo.stars),
        ..repo.clone()
    });
    let repo = earlier.as_ref();
    super::common(&mut grid, &place.common, &Scope { repo, ..*scope }, t);
    if visit.falls.is_some() && landed.is_some_and(|since| since < 8 && since / 2 % 2 == 0) {
        for x in SIDE / 2..SIDE {
            grid.dye(x, 0, |ink| if ink == Ink::GOLD { Ink::WHITE } else { ink });
        }
    }
    if let Some(meeting) = meeting {
        encounter::words(&mut grid, meeting, since);
    }
    grid
}

/// Where there is rock to say that an issue was closed, as low as can be, and in which words.
fn closed(room: &Room) -> Option<(i32, i32, &'static str)> {
    let rows = |words| (1..=meetings::WORDS_ROW).rev().map(move |y| (words, y));
    let mut places = CLOSED.into_iter().flat_map(rows);
    places.find_map(|(words, y)| {
        let x = meetings::words(room, None, words, y)?;
        Some((x, y, words))
    })
}

/// The skull that the party beats, the one more than there are open issues, and how many moments the blow flies
/// there from where the party stands by the chest.
fn beaten(visit: &Visit, spots: &[(i32, i32)]) -> Option<((i32, i32), usize)> {
    let (x, y) = visit.way[visit.stop];
    let far = |&(to_x, to_y): &(i32, i32)| (to_x - x).abs().max((to_y - y).abs());
    let spot = spots.last().filter(|_| visit.beats)?;
    Some((*spot, (far(spot) as usize).min(FLIES)))
}

/// The blow that flies from the hero to a skull, and how that vanishes.
fn beat(grid: &mut Grid, from: (i32, i32), (x, y): (i32, i32), since: usize, flies: usize) {
    let Some(since) = since.checked_sub(flies) else {
        let part =
            |from: i32, to: i32| from + (to - from) * (since + 1) as i32 / (flies + 1) as i32;
        let (x, y) = (part(from.0, x), part(from.1, y));
        return grid.put(x, y, '✕', Ink::GOLD, Ink::BLACK);
    };
    match since {
        ..2 => {
            paint::creature(grid, x, y, '✕', Ink::WHITE, false);
        }
        2..STANDS => {
            let ink = if since / 2 % 2 == 0 {
                Ink::STONE
            } else {
                Ink::ASH
            };
            paint::creature(grid, x, y, '☠', ink, true);
        }
        _ => grid.put(x, y, '∘', Ink::KHAKI, Ink::BLACK),
    }
    // As a blow in a fight.
    grid.say(x, y - 1, "-1", Ink::GOLD, Ink::BLACK);
}

/// Where a new star lands: beside the chest, where nobody walks and nothing is, or else on it.
fn landing(room: &Room, visit: &Visit, spots: &[(i32, i32)]) -> (i32, i32) {
    let (x, y) = room.chest;
    let beside = [(1, 0), (-1, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)];
    let mut beside = beside.into_iter().map(|(dx, dy)| (x + dx, y + dy));
    let covered = meetings::covered(room);
    let is_free = |&(x, y): &(i32, i32)| {
        let mut taken = visit.way.iter().chain(spots);
        let is_taken = taken.any(|&(left, top)| left == x && (top == y || top + 1 == y));
        meetings::is_bare(&room.place.map, (x, y)) && !is_taken && !covered.contains(&(x, y))
    };
    beside.find(is_free).unwrap_or((x, y - 1))
}

/// A star that comes down to a cell, where it is at the moment `lands`, and stays there.
fn star(grid: &mut Grid, (x, y): (i32, i32), t: usize, lands: usize) {
    let up = (lands.saturating_sub(t)).div_ceil(FALL) as i32;
    let mut put = |x: i32, y: i32, glyph, ink| {
        if (1..SIDE - 1).contains(&y) && !meetings::is_corner(x, y) {
            grid.put(x, y, glyph, ink, Ink::BLACK);
        }
    };
    if up > 0 {
        put(x, y - up - 2, '∙', Ink::KHAKI);
        put(x, y - up - 1, '∙', Ink::GOLD);
    } else if t < lands + 4 {
        for dx in [-1, 1] {
            put(x + dx, y - 1, '∙', Ink::GOLD);
        }
    }
    let ink = if t % 2 == 0 { Ink::GOLD } else { Ink::CREAM };
    put(x, y - up, '★', ink);
}

/// Draws the six projects around this one: behind the party, here, and still dark.
fn minimap(grid: &mut Grid, place: usize, of: usize) {
    let (page, here) = (place / MINIMAP.len(), place % MINIMAP.len());
    let count = of.saturating_sub(page * MINIMAP.len()).min(MINIMAP.len());
    let shown = &MINIMAP[..count];
    for (x, y) in (1..=3).flat_map(|y| (1..=4).map(move |x| (x, y))) {
        // Each cell draws the lines above it and at its left; the last ones close the map.
        let (glyph, ground) = match shown.iter().position(|&cell| cell == (x, y)) {
            Some(project) if project < here => ('🭽', Ink::ASH),
            Some(project) if project == here => ('🭽', Ink::MOSS),
            Some(_) => ('🭽', Ink::BLACK),
            None if shown.contains(&(x - 1, y)) => ('▏', Ink::BLACK),
            None if shown.contains(&(x, y - 1)) => ('▔', Ink::BLACK),
            None => (' ', Ink::BLACK),
        };
        grid.put(x, y, glyph, Ink::KHAKI, ground);
    }
}

/// Writes below the minimap which floor this is, whole and always there or not at all: only where there is
/// rock, and nothing that the file of the room ever puts over it.
fn depth(frames: &mut [Grid], map: &Map, floor: u32) {
    // Every room has rock in three cells there: the arrow leaves its own to a third digit.
    let label = match floor {
        ..100 => format!("↓{floor}"),
        _ => floor.to_string(),
    };
    let (left, row) = DEPTH;
    let zone = paint::zone(floor);
    let is_bare = |(x, _)| {
        let is_rock = |grid: &Grid| paint::is_rock(grid, x, row, zone);
        map.at(x, row) == Letter::Rock && frames.iter().all(is_rock)
    };
    if (left..).zip(label.chars()).all(is_bare) {
        for grid in frames {
            grid.say(left, row, &label, Ink::CREAM, Ink::BLACK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::AGENTS;
    use crate::data::{Repo, Snapshot};
    use crate::dig;
    use crate::encode::encode;
    use crate::kinds::check;
    use crate::kinds::tests::{HERO, on_floor, pals, repo, save, says, scope};
    use crate::paint::tests::cell;
    use crate::paint::{Cells, shadow};
    use crate::screen::{Art, Library, Mark, Text, Thing, Tint};
    use crate::story::room::visit;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;

    fn rooms() -> BTreeMap<String, Room> {
        Library::load(None).unwrap().rooms
    }

    fn at(room: &Room, repo: &Repo, pals: &[Pal], t: usize) -> Grid {
        let snapshot = Snapshot::example();
        let visit = visit(room, repo.stars);
        moment(room, &visit, &scope(&snapshot, repo), pals, &HERO, t)
    }

    #[test]
    fn the_party_stops_at_the_chest() {
        let hold = &rooms()["hold"];
        let [closed, open] = ['⧇', '⊔'].map(|glyph| cell(glyph, Ink::GOLD, Ink::BLACK));
        let hero = cell('⚇', Ink::GREEN, Ink::BLACK);
        let feet = cell('ˆ', Ink::GREEN, Ink::BLACK);
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        for t in 0..48 {
            let [bare, starred] = [0, 3].map(|stars| at(hold, &repo("atlas", stars, 0), &[], t));
            // Two moments a step, and twenty by the chest.
            let x = match t {
                0..18 => 1 + t / 2,
                18..38 => 10,
                _ => 1 + (t - 20) / 2,
            } as i32;
            assert_eq!(bare.get(x, 7), hero, "{t}");
            if (18..38).contains(&t) {
                assert_eq!(bare.get(x, 8), feet, "{t}");
            }
            let chest = if t < 21 { closed } else { open };
            assert_eq!(bare.get(10, 5), chest, "{t}");
            assert_eq!(starred.get(10, 5), chest, "{t}");
            assert!(!stars.contains(&bare.get(10, 4)), "{t}");
            let is_out = stars.contains(&starred.get(10, 4));
            assert_eq!(is_out, (21..38).contains(&t), "{t}");
        }
    }

    #[test]
    fn nobody_leaves_where_the_way_ends_by_the_chest() {
        let cells = &rooms()["cells"];
        let last = visit(cells, 3).way.len() * 2 + REST - 1;
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        for t in 8..=last {
            let grid = at(cells, &repo("atlas", 3, 0), &pals(2), t);
            assert_eq!(stars.contains(&grid.get(8, 5)), t >= 11, "{t}");
            for (x, ink) in [(10, Ink::GREEN), (12, Ink::GOLD), (14, Ink::BLUE)] {
                assert_eq!(grid.get(x, 8), cell('ˆ', ink, Ink::BLACK), "{t}");
            }
        }
    }

    #[test]
    fn a_loop_begins_at_the_open_chest() {
        let snapshot = Snapshot::example();
        let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
        let mimic = dig::room_with(Encounter::Mimic, 0, 0).unwrap();
        for (name, room) in rooms().into_iter().chain([("mimic".to_owned(), mimic)]) {
            for count in [0, 3] {
                let repo = repo("atlas", count, 0);
                let visit = visit(&room, count);
                let scope = scope(&snapshot, &repo);
                let scene = draw(&room, &visit, &scope, &pals(2), &HERO, 2, 6);
                let first = &alone(&room, &visit, scene).frames[0];
                let (x, y) = room.chest;
                assert_eq!(first.get(x, y), cell('⊔', Ink::GOLD, Ink::BLACK), "{name}");
                assert_eq!(stars.contains(&first.get(x, y - 1)), count > 0, "{name}");
                let (x, y) = visit.way[visit.stop];
                assert_eq!(first.get(x, y), cell('⚇', Ink::GREEN, Ink::BLACK), "{name}");
            }
        }
    }

    #[test]
    fn a_room_shows_all_it_is_made_of() {
        let snapshot = Snapshot::example();
        let garden = &rooms()["garden"];
        let map = &garden.place.map;
        let repo = repo("atlas", 3, 9);
        let visit = visit(garden, 3);
        let scope = scope(&snapshot, &repo);
        let scene = draw(garden, &visit, &scope, &pals(2), &HERO, 1, 6);
        let grid = &scene.frames[6];
        assert_eq!(grid.get(2, 1), cell('🭽', Ink::KHAKI, Ink::MOSS));
        let (x, y) = map.spots(Letter::Foe)[0];
        assert_eq!(grid.get(x, y), cell('🕱', Ink::PINK, Ink::BLACK));
        let (x, y) = map.spots(Letter::Water)[0];
        assert_eq!(grid.get(x, y), cell('⬓', Ink::INDIGO, Ink::BLACK));
    }

    #[test]
    fn the_chest_and_the_skulls_shade_the_floor_below_them() {
        let hold = &rooms()["hold"];
        let hatch = |glyph| cell(glyph, Ink::NAVY, Ink::BLACK);
        let (snapshot, repo) = (on_floor(1), repo("atlas", 3, 4));
        let grid = moment(
            hold,
            &visit(hold, 3),
            &scope(&snapshot, &repo),
            &[],
            &HERO,
            0,
        );
        assert_eq!(grid.get(10, 6), Grid::new().get(10, 6));
        assert_eq!(grid.get(9, 6), hatch('🮌'));
        // Not to the right, as in a place: a skull stands at 8, 4.
        assert_eq!(grid.get(9, 5), hatch('🮏'));
    }

    #[test]
    fn the_agents_follow_two_steps_behind() {
        let hold = &rooms()["hold"];
        let glyphs = [('⚇', Ink::GREEN), ('⌤', Ink::GOLD), ('🕱', Ink::BLUE)];
        let looks = glyphs.map(|(glyph, ink)| cell(glyph, ink, Ink::BLACK));
        for agents in 0..=3 {
            for (t, columns) in [(0, [1, -1, -3]), (6, [4, 2, 0]), (20, [10, 8, 6])] {
                let grid = at(hold, &repo("atlas", 3, 0), &pals(agents), t);
                for (i, (x, look)) in columns.into_iter().zip(looks).enumerate() {
                    let is_there = (1..=14).filter(|&x| grid.get(x, 7) == look);
                    let expected = (i <= agents && x > 0).then_some(x);
                    assert_eq!(is_there.collect::<Vec<_>>(), Vec::from_iter(expected));
                }
            }
        }
    }

    #[test]
    fn the_minimap_shows_where_this_project_is() {
        // The ground of each cell in the order of the projects; none where there is no project.
        let shown = |place, of| {
            let mut grid = Grid::new();
            minimap(&mut grid, place, of);
            MINIMAP.map(|(x, y)| {
                let here = grid.get(x, y);
                let grounds = [Ink::ASH, Ink::MOSS, Ink::BLACK];
                grounds
                    .into_iter()
                    .find(|&ground| here == cell('🭽', Ink::KHAKI, ground))
            })
        };
        let [ash, moss, black] = [Ink::ASH, Ink::MOSS, Ink::BLACK].map(Some);
        assert_eq!(shown(2, 6), [ash, ash, moss, black, black, black]);
        assert_eq!(shown(2, 4), [ash, ash, moss, black, None, None]);
        assert_eq!(shown(0, 1), [moss, None, None, None, None, None]);
        // With more than six it turns the page.
        assert_eq!(shown(5, 8), [ash, ash, ash, ash, ash, moss]);
        assert_eq!(shown(7, 8), [ash, moss, None, None, None, None]);
        // Whoever counts wrong gets an empty map.
        assert_eq!(shown(6, 3), [None; 6]);
    }

    #[test]
    fn what_stands_in_a_room_has_not_the_colour_of_the_ground_in_any_zone() {
        // Those that somebody may draw: one with a thing in each colour, too.
        let mut own = rooms()["hold"].clone();
        let mut inks = crate::palette::NAMES
            .iter()
            .map(|n| Ink::named(n.0).unwrap());
        inks.next();
        let mut rows = [['.'; 14]; 14];
        for (at, ink) in inks.enumerate() {
            let letter = char::from(b'a' + at as u8);
            rows[at / 14][at % 14] = letter;
            let thing = Thing {
                glyph: '♦',
                ink,
                flicker: if at % 2 == 0 { vec![] } else { vec![ink; 2] },
            };
            own.place.things.insert(letter, thing);
        }
        own.place.map = Map::new(&rows.map(Vec::from));
        let dug = (0..60).map(|seed| dig::room(seed).unwrap());
        let all: Vec<Room> = rooms().into_values().chain(dug).chain([own]).collect();

        let repo = repo("atlas", 3, 9);
        for floor in [11, 21, 31] {
            let soil = paint::zone(floor).soil.unwrap();
            let others = AGENTS.iter().map(|agent| agent.ink);
            let mut others = others.chain([HERO.ink, Ink::PINK, Ink::GOLD, Ink::CREAM]);
            assert!(others.all(|ink| ink != soil), "{floor}: {soil:?}");
            let snapshot = on_floor(floor);
            for room in &all {
                let map = &room.place.map;
                let visit = visit(room, 3);
                let grid = moment(room, &visit, &scope(&snapshot, &repo), &pals(2), &HERO, 0);
                let ink = |(x, y): (i32, i32)| grid.get(x, y).unwrap().ink;
                let things = room.place.things.iter();
                let things = things.filter(|(_, thing)| thing.glyph != ' ');
                let mut spots = things.flat_map(|(&letter, _)| map.cells(Letter::Thing(letter)));
                assert!(spots.all(|spot| ink(spot) != soil), "{floor}");
                let ground = [Letter::Ground, Letter::Floor].map(|letter| map.cells(letter));
                let walked = ground.concat().into_iter().map(ink);
                let bare = walked.filter(|&ink| ink == soil).count();
                assert!(bare > 5, "{floor}: {bare}");
            }
        }
    }

    #[test]
    fn a_hero_with_the_colour_of_the_ground_is_khaki_in_every_zone() {
        let (hold, repo) = (&rooms()["hold"], repo("atlas", 3, 0));
        let visit = visit(hold, 3);
        let (x, y) = visit.way[0];
        for (floor, ground) in [
            (1, Ink::NAVY),
            (11, Ink::TEAL),
            (21, Ink::INDIGO),
            (31, Ink::CLAY),
        ] {
            let snapshot = on_floor(floor);
            for (ink, shown) in [(ground, Ink::KHAKI), (Ink::GREEN, Ink::GREEN)] {
                let hero = Hero { ink, ..HERO };
                let grid = moment(hold, &visit, &scope(&snapshot, &repo), &[], &hero, 0);
                assert_eq!(grid.get(x, y), cell('⚇', shown, Ink::BLACK), "{floor}");
                assert_eq!(grid.get(x, y + 1).unwrap().ink, shown, "{floor}");
            }
        }
    }

    #[test]
    fn rock_walls_ground_and_floor_take_each_the_colours_of_the_zone() {
        let (hold, repo) = (&rooms()["hold"], repo("atlas", 0, 0));
        let (visit, snapshot) = (visit(hold, 0), on_floor(11));
        let grid = moment(hold, &visit, &scope(&snapshot, &repo), &[], &HERO, 0);
        let inks = |letter| -> BTreeSet<Ink> {
            let cells = hold.place.map.cells(letter).into_iter();
            cells.map(|(x, y)| grid.get(x, y).unwrap().ink).collect()
        };
        // The feet of the hero are on one of the walls.
        let walls = &inks(Letter::Wall) - &[Ink::MOSS, Ink::OLIVE, Ink::TEAL, HERO.ink].into();
        // Things, the chest and the hero stand on the ground too.
        let walked = [Letter::Ground, Letter::Floor].map(|letter| {
            let inks = inks(letter);
            (inks.contains(&Ink::TEAL), inks.contains(&Ink::NAVY))
        });
        assert_eq!(
            (inks(Letter::Rock), walls, walked),
            ([Ink::PINE].into(), [].into(), [(true, false); 2])
        );
    }

    #[test]
    fn the_floor_is_written_below_the_minimap_where_there_is_rock() {
        let repo = repo("atlas", 3, 0);
        let written = |room: &Room, floor: u32, label: &str| {
            let snapshot = on_floor(floor);
            let (visit, scope) = (visit(room, 3), scope(&snapshot, &repo));
            let frames = draw(room, &visit, &scope, &[], &HERO, 0, 1).frames;
            let whole = frames
                .iter()
                .filter(|grid| says(grid, 1, 4, label, Ink::CREAM));
            let begun = |grid: &&Grid| grid.get(1, 4).unwrap().ink == Ink::CREAM;
            let (whole, begun) = (whole.count(), frames.iter().filter(begun).count());
            // Always there, or never a part of it.
            assert!(
                whole == begun && [0, frames.len()].contains(&whole),
                "{label}"
            );
            whole > 0
        };
        let (hold, arena) = (&rooms()["hold"], &rooms()["arena"]);
        for (floor, label) in [
            (7, "↓7"),
            (46, "↓46"),
            (99, "↓99"),
            (100, "100"),
            (999, "999"),
            (1_000, "1000"),
        ] {
            assert!(written(hold, floor, label), "{label}");
            // A wall is in the fourth column there.
            assert_eq!(written(arena, floor, label), floor < 1_000, "{label}");
        }
        assert!(!written(hold, u32::MAX, "4294967295"));
        for seed in 0..60 {
            assert!(written(&dig::room(seed).unwrap(), 100, "100"), "{seed}");
        }

        // A file may have put something in the third cell, on its map or over it.
        let mut walled = hold.clone();
        let mut cells = vec![vec!['>'; 14]; 14];
        cells[3][2] = '#';
        walled.place.map = Map::new(&cells);
        let mut signed = hold.clone();
        signed.place.common.text.push(Text {
            at: (3, 4),
            ink: Tint::Ink(Ink::GOLD),
            say: "!".to_owned(),
            center: false,
            blink: None,
            shine: false,
            zero: None,
        });
        // Also what comes and goes, and looks like rock but for its ink.
        let mut hatched = hold.clone();
        hatched.place.common.art.push(Art {
            at: (3, 4),
            rows: vec![vec![Mark {
                glyph: '▒',
                ink: Tint::Ink(Ink::GOLD),
                ground: Ink::BLACK,
                is_steady: false,
            }]],
            flicker: vec![],
            every: 12,
            beat: (2, 2),
        });
        for room in [walled, signed, hatched] {
            assert!(written(&room, 7, "↓7"));
            assert!(!written(&room, 46, "↓46") && !written(&room, 100, "100"));
        }
    }

    #[test]
    fn a_room_comes_out_of_the_dark_and_goes_back_into_it() {
        let snapshot = Snapshot::example();
        for (name, room) in rooms() {
            let repo = repo("atlas", 3, 9);
            let visit = visit(&room, 3);
            let scope = scope(&snapshot, &repo);
            let scene = draw(&room, &visit, &scope, &pals(2), &HERO, 2, 6);
            let black = |grid: &Grid| {
                let cells = (1..=14).flat_map(|x| (1..=14).map(move |y| (x, y)));
                cells
                    .filter(|&(x, y)| grid.get(x, y) == Grid::new().get(x, y))
                    .count()
            };
            let mut frames = alone(&room, &visit, scene).frames;
            // Back to the moment the party comes in.
            frames.rotate_right(visit.stop * 2 + 3);
            let black: Vec<_> = frames.iter().map(black).collect();
            let last = black.len() - 1;
            assert!(
                black[0] > black[1] + 30 && black[1] > black[2] + 30,
                "{name}: {black:?}"
            );
            assert!(black[last] > black[last - 1] + 50, "{name}: {black:?}");
        }
    }

    #[test]
    fn every_shipped_room_is_pure_and_fits() {
        let snapshot = Snapshot::example();
        let long = "a-name-of-thirty-two-letters-odd";
        assert_eq!(long.len(), 32);
        let cases = [
            (repo("atlas", 5, 0), 3, 0, 1),
            (repo("atlas", 0, 9), 2, 2, 4),
            (repo("atlas", 11_000, 9), 0, 5, 6),
            (repo(long, 128, 2), 1, 11, 12),
        ];
        for (name, room) in rooms() {
            for (repo, agents, place, of) in &cases {
                let scope = scope(&snapshot, repo);
                let visit = visit(&room, repo.stars);
                let scene = draw(&room, &visit, &scope, &pals(*agents), &HERO, *place, *of);
                assert_eq!(scene.frames.len(), visit.way.len() * 2 + REST, "{name}");
                check(&alone(&room, &visit, scene), &[]);
            }
        }
    }

    #[test]
    fn nobody_is_in_the_way_in_a_shipped_room() {
        for (name, room) in rooms() {
            let map = &room.place.map;
            let foes = map.spots(Letter::Foe);
            assert!(foes.len() >= 2, "{name}");
            let party = [Letter::Agent, Letter::Hero].map(|letter| map.spots(letter).len());
            assert_eq!(party, [0, 0], "{name}");
            let open = [Letter::Ground, Letter::Floor, Letter::Path];
            // The cells the party takes on its way, feet included.
            let mut taken = Cells::new();
            for (x, y) in visit(&room, 0).way {
                assert!(open.contains(&map.at(x, y)), "{name}: a wall at {x}, {y}");
                taken.extend([(x, y), (x, y + 1)]);
            }
            // The chest, the star above it and its shadow below.
            let (x, y) = room.chest;
            let chest = [(x, y - 1), (x, y), (x, y + 1)];
            for (x, y) in chest
                .into_iter()
                .chain(foes.iter().flat_map(|&(x, y)| shadow(x, y)))
            {
                assert!(taken.insert((x, y)), "{name}: two things at {x}, {y}");
            }
            for (x, y) in foes {
                assert!(open.contains(&map.at(x, y + 1)), "{name}: feet of {x}, {y}");
            }
        }
    }

    /// The numbers and the moments are those of the approved screens: near the entrance, at the
    /// chest and near the exit. `-full` shows every spot taken, in the first room of four.
    #[test]
    #[ignore = "draws out/rooms/*.ppm and *.gif, to be looked at"]
    fn pictures_of_every_room() {
        let snapshot = Snapshot::example();
        fs::create_dir_all("out/rooms").unwrap();
        for (place, name, stars, issues) in [
            (0, "hold", 3, 4),
            (1, "arena", 5, 0),
            (2, "ruins", 6, 0),
            (3, "tower", 4, 0),
            (4, "garden", 5, 2),
            (5, "cells", 0, 0),
        ] {
            let room = &rooms()[name];
            for (kind, issues, place, of) in [("", issues, place, 6), ("-full", 9, 0, 4)] {
                let repo = repo(name, stars, issues);
                let visit = visit(room, stars);
                let scope = scope(&snapshot, &repo);
                let scene = draw(room, &visit, &scope, &pals(2), &HERO, place, of);
                for t in [6, visit.stop * 2 + 5, scene.frames.len() - 4] {
                    save(&format!("out/rooms/{name}{kind}-{t}"), &scene.frames[t]);
                }
                let gif = encode(&[alone(room, &visit, scene).frames]).unwrap();
                println!("{name}{kind}: {} KB", gif.len() / 1024);
                fs::write(format!("out/rooms/{name}{kind}.gif"), gif).unwrap();
            }
        }
    }

    /// The shipped rooms, and some of those that no file has.
    fn many() -> Vec<Room> {
        let dug = (0..60).filter_map(dig::room);
        rooms().into_values().chain(dug).collect()
    }

    #[test]
    fn a_new_star_lands_where_nobody_walks_and_then_counts() {
        let snapshot = Snapshot::example();
        let repo = repo("atlas", 342, 2);
        let mut on_the_chest = 0;
        for room in many() {
            let mut visit = visit(&room, 342);
            visit.falls = Some(340);
            let scene = draw(
                &room,
                &visit,
                &scope(&snapshot, &repo),
                &pals(2),
                &HERO,
                0,
                6,
            );
            check(&scene, &[]);
            let skulls: Vec<_> = room.place.map.spots(Letter::Foe);
            let (x, y) = landing(&room, &visit, &skulls);
            on_the_chest += usize::from((x, y) == (room.chest.0, room.chest.1 - 1));
            let lands = visit.stop * 2 + LANDS;
            let is_there = |t: usize| {
                let stars = [Ink::GOLD, Ink::CREAM].map(|ink| cell('★', ink, Ink::BLACK));
                stars.contains(&scene.frames[t].get(x, y))
            };
            assert!((lands..scene.frames.len()).all(is_there));
            assert!(!is_there(lands - 1));
            let digit = |t: usize, c| {
                let inks = [Ink::GOLD, Ink::WHITE].map(|ink| cell(c, ink, Ink::BLACK));
                inks.contains(&scene.frames[t].get(14, 0))
            };
            assert!(digit(lands - 1, '0') && digit(lands, '2'));
        }
        assert!(on_the_chest < 10, "{on_the_chest}");
    }

    #[test]
    fn nothing_new_covers_the_small_map() {
        let snapshot = Snapshot::example();
        let repo = repo("atlas", 342, 2);
        for room in many() {
            let mut visit = visit(&room, 342);
            let scope = scope(&snapshot, &repo);
            let drawn = |visit: &Visit| draw(&room, visit, &scope, &pals(2), &HERO, 0, 6).frames;
            let bare = drawn(&visit);
            (visit.falls, visit.beats) = (Some(341), true);
            for (now, bare) in drawn(&visit).iter().zip(&bare) {
                let corner = (1..=4).flat_map(|x| (1..=4).map(move |y| (x, y)));
                // Below the small map a room may have its own things, which the news do not touch.
                for (x, y) in corner {
                    assert_eq!(now.get(x, y), bare.get(x, y), "{x}, {y}");
                }
            }
        }
    }

    #[test]
    fn a_closed_issue_is_a_skull_more_that_vanishes() {
        let snapshot = Snapshot::example();
        let mut said = 0;
        for room in many() {
            let spots = room.place.map.spots(Letter::Foe);
            for issues in [0, 1, 99] {
                let repo = repo("atlas", 3, issues);
                let mut visit = visit(&room, 3);
                visit.beats = true;
                let scene = draw(
                    &room,
                    &visit,
                    &scope(&snapshot, &repo),
                    &pals(2),
                    &HERO,
                    0,
                    6,
                );
                check(&scene, &[]);
                let skulls = |t: usize| {
                    let pink = ['🕱', '☠'].map(|c| cell(c, Ink::PINK, Ink::BLACK));
                    let is_skull =
                        |&&(x, y): &&(i32, i32)| pink.contains(&scene.frames[t].get(x, y));
                    spots.iter().filter(is_skull).count()
                };
                let shown = spots.len().min(issues as usize + 1);
                assert_eq!(skulls(2), shown);
                let hit = visit.stop * 2 + STRIKES + FLIES;
                assert_eq!(skulls(hit), shown - 1);
                // The open issues still fill a room that is full, and the first skull is never beaten for another.
                assert_eq!(skulls(hit + STANDS), spots.len().min(issues as usize));
                let first = cell('🕱', Ink::PINK, Ink::BLACK);
                let (x, y) = spots[0];
                assert_eq!(scene.frames[hit].get(x, y) == first, shown > 1);
            }
            said += usize::from(closed(&room).is_some());
        }
        // Most have some rock to say it on.
        assert!(said > 50, "{said}");
    }
}
