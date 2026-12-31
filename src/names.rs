//! The names of the screens, as `show` and `--screen` write them.

use crate::screen::{Library, NOT_LISTS};
use std::collections::BTreeSet;

/// What a name asks for. Which project is next, and which foe has the week, is for the game to say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked<'a> {
    Title,
    Chart,
    /// The foe of the week.
    Fight,
    /// The next project from above, then in its room.
    NextProject,
    NextPlace,
    NextRoom,
    /// From here on, by the name of the file.
    List(&'a str),
    Place(&'a str),
    Room(&'a str),
    Foe(&'a str),
}

/// The screen a person means by `name`, or what to write instead. The file of a place, of a room or
/// of a foe goes by its name alone, too, unless a screen before it in this order has the same one.
pub fn find<'a>(name: &'a str, library: &Library) -> Result<Asked<'a>, String> {
    let is_place = |one: &str| library.places.contains_key(one);
    // A place without a room of its own borrows one.
    let is_room = |one: &str| library.rooms.contains_key(one) || is_place(one);
    let is_foe = |one: &str| library.foes.contains_key(one);
    Ok(match (name, name.split_once('/')) {
        ("title", _) => Asked::Title,
        ("chart", _) => Asked::Chart,
        ("fight", _) => Asked::Fight,
        ("project", _) => Asked::NextProject,
        ("place", _) => Asked::NextPlace,
        ("room", _) => Asked::NextRoom,
        (_, Some(("places", one))) if is_place(one) => Asked::Place(one),
        (_, Some(("rooms", one))) if is_room(one) => Asked::Room(one),
        (_, Some(("foes", one))) if is_foe(one) => Asked::Foe(one),
        _ if library.lists.contains_key(name) => Asked::List(name),
        _ if is_place(name) => Asked::Place(name),
        _ if is_room(name) => Asked::Room(name),
        _ if is_foe(name) => Asked::Foe(name),
        _ => return Err(unknown(name, library)),
    })
}

fn unknown(name: &str, library: &Library) -> String {
    let list = |names: BTreeSet<&String>| {
        let names: Vec<_> = names.into_iter().map(String::as_str).collect();
        names.join(", ")
    };
    let lists = list(library.lists.keys().collect());
    let places = list(library.places.keys().collect());
    let is_apart = |room: &&String| !library.places.contains_key(*room);
    let rooms = match list(library.rooms.keys().filter(is_apart).collect()) {
        rooms if rooms.is_empty() => rooms,
        rooms => format!("a room ({rooms}), "),
    };
    let foes = list(library.foes.keys().collect());
    let others = NOT_LISTS.join(", ");
    format!(
        "no screen is called {name:?}; use {others}, {lists}, a place ({places}), its room as \
         rooms/tower, {rooms}or a foe ({foes})"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped screens, and a room that no place goes with.
    fn library() -> Library {
        let mut library = Library::load(None).unwrap();
        let crypt = library.rooms["hold"].clone();
        library.rooms.insert("crypt".to_owned(), crypt);
        library
    }

    #[test]
    fn a_screen_is_found_by_its_name_or_by_that_of_its_file() {
        let mut library = library();
        let harbour = library.places["hold"].clone();
        library.places.insert("harbour".to_owned(), harbour);
        for (name, asked) in [
            ("title", Asked::Title),
            ("chart", Asked::Chart),
            ("fight", Asked::Fight),
            ("project", Asked::NextProject),
            ("place", Asked::NextPlace),
            ("room", Asked::NextRoom),
            ("spells", Asked::List("spells")),
            ("tower", Asked::Place("tower")),
            ("places/tower", Asked::Place("tower")),
            ("rooms/tower", Asked::Room("tower")),
            ("rooms/harbour", Asked::Room("harbour")),
            ("crypt", Asked::Room("crypt")),
            ("bug", Asked::Foe("bug")),
            ("foes/bug", Asked::Foe("bug")),
        ] {
            assert_eq!(find(name, &library), Ok(asked), "{name}");
        }
        for name in NOT_LISTS {
            assert!(find(name, &library).is_ok(), "{name}");
        }
    }

    #[test]
    fn a_name_that_two_files_have_is_a_list_then_a_place_a_room_and_a_foe() {
        let mut library = library();
        let bug = library.foes["bug"].clone();
        library.foes.insert("crypt".to_owned(), bug);
        assert_eq!(find("crypt", &library), Ok(Asked::Room("crypt")));
        let tower = library.places["tower"].clone();
        library.places.insert("crypt".to_owned(), tower);
        assert_eq!(find("crypt", &library), Ok(Asked::Place("crypt")));
        let party = library.lists["party"].clone();
        library.lists.insert("crypt".to_owned(), party);
        assert_eq!(find("crypt", &library), Ok(Asked::List("crypt")));
        // Each of the others still has a name of its own.
        assert_eq!(find("places/crypt", &library), Ok(Asked::Place("crypt")));
        assert_eq!(find("rooms/crypt", &library), Ok(Asked::Room("crypt")));
        assert_eq!(find("foes/crypt", &library), Ok(Asked::Foe("crypt")));
    }

    #[test]
    fn a_room_without_a_place_is_not_offered_as_one() {
        let what = find("places/crypt", &library()).unwrap_err();
        let (places, rest) = what
            .split_once("a place (")
            .unwrap()
            .1
            .split_once(')')
            .unwrap();
        assert!(!places.contains("crypt"), "{what}");
        assert!(rest.contains("a room (crypt)"), "{what}");
        // With a place for each room there is nothing to add.
        let what = find("towr", &Library::load(None).unwrap()).unwrap_err();
        assert!(!what.contains("a room ("), "{what}");
    }

    #[test]
    fn a_name_of_nothing_is_told_what_there_is() {
        for wrong in [
            "towr",
            "foes/tower",
            "places/crypt",
            "fight/bug",
            "title/fire",
            "foes/",
            "",
        ] {
            let what = find(wrong, &library()).unwrap_err();
            assert!(what.starts_with(&format!("no screen is called {wrong:?}")));
            for known in ["title", "chart", "party", "crypt", "tower", "bug"] {
                assert!(what.contains(known), "{known}: {what}");
            }
        }
    }
}
