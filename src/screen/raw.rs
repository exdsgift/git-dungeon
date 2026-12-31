//! What the files say, before anything is checked. Every key may be missing here, so that a file
//! that lacks three gets three problems.

use super::Kind;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Reads `$name`, which derives with `remote = "Self"`, from a table only: serde would also take a
/// list of its values, in order.
macro_rules! table_only {
    ($name:ident, $what:expr) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<$name, D::Error> {
                struct Table;
                impl<'de> serde::de::Visitor<'de> for Table {
                    type Value = $name;

                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str($what)
                    }

                    fn visit_map<A>(self, map: A) -> Result<$name, A::Error>
                    where
                        A: serde::de::MapAccess<'de>,
                    {
                        $name::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                from.deserialize_any(Table)
            }
        }
    };
}
pub(crate) use table_only;

/// The keys of a whole file of this kind. The ink of a foe is not here: its pictures have one too.
pub fn keys(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Title | Kind::Place | Kind::Room => &[
            "kind", "title", "count", "sign", "wall", "floor", "trees", "seed", "map", "path",
            "chest",
        ],
        Kind::List(_) => &[
            "kind", "title", "count", "sign", "of", "per_page", "at", "step", "every",
        ],
        Kind::Fight => &["kind", "title", "count", "sign"],
        Kind::Foe => &["name", "every", "arena"],
    }
}

/// What every screen says, and all that a fight does. The other screens repeat these keys: serde
/// cannot share them and still refuse the unknown ones.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCommon {
    pub kind: Option<String>,
    pub title: Option<String>,
    pub count: Option<String>,
    pub sign: Option<String>,
    #[serde(default)]
    pub art: Vec<RawArt>,
    #[serde(default)]
    pub text: Vec<RawText>,
}

/// A title, a place or a room.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawPlace {
    pub kind: Option<String>,
    pub title: Option<String>,
    pub count: Option<String>,
    pub sign: Option<String>,
    pub wall: Option<Vec<String>>,
    pub floor: Option<String>,
    pub trees: Option<Vec<String>>,
    pub seed: Option<i64>,
    pub map: Option<String>,
    pub path: Option<Vec<Vec<i32>>>,
    pub chest: Option<Vec<i32>>,
    #[serde(default)]
    pub things: BTreeMap<String, RawThing>,
    #[serde(default)]
    pub art: Vec<RawArt>,
    #[serde(default)]
    pub text: Vec<RawText>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawList {
    pub kind: Option<String>,
    pub title: Option<String>,
    pub count: Option<String>,
    pub sign: Option<String>,
    pub of: Option<String>,
    pub per_page: Option<i64>,
    pub at: Option<Vec<i32>>,
    pub step: Option<Vec<i32>>,
    pub every: Option<i64>,
    #[serde(default)]
    pub item: RawItem,
    #[serde(default)]
    pub cursor: RawCursor,
    #[serde(default)]
    pub art: Vec<RawArt>,
    #[serde(default)]
    pub text: Vec<RawText>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawFoe {
    pub name: Option<String>,
    pub ink: Option<String>,
    pub every: Option<i64>,
    pub arena: Option<String>,
    #[serde(default)]
    pub pose: Vec<RawArt>,
    #[serde(default)]
    pub art: Vec<RawArt>,
}

#[derive(Deserialize)]
#[serde(remote = "Self", deny_unknown_fields)]
pub struct RawThing {
    pub glyph: Option<String>,
    pub ink: Option<String>,
    #[serde(default)]
    pub flicker: Vec<String>,
}

table_only!(
    RawThing,
    "a glyph and an ink, as in { glyph = \"⧇\", ink = \"gold\" }"
);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, expecting = "a table with at, glyphs and inks")]
pub struct RawArt {
    pub at: Option<Vec<i32>>,
    pub glyphs: Option<Vec<String>>,
    pub inks: Option<Vec<String>>,
    pub ink: Option<String>,
    pub grounds: Option<Vec<String>>,
    #[serde(default)]
    pub flicker: Vec<String>,
    pub every: Option<i64>,
    /// Anything, so that what is no beat can be told in our own words.
    pub beat: Option<toml::Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, expecting = "a table with at, ink and say")]
pub struct RawText {
    pub at: Option<Vec<i32>>,
    pub ink: Option<String>,
    pub say: Option<String>,
    #[serde(default)]
    pub center: bool,
    pub blink: Option<String>,
    #[serde(default)]
    pub shine: bool,
    pub zero: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(
    deny_unknown_fields,
    expecting = "a table with box, box_ink, box_active, art and text"
)]
pub struct RawItem {
    #[serde(rename = "box")]
    pub size: Option<Vec<i32>>,
    pub box_ink: Option<String>,
    pub box_active: Option<String>,
    #[serde(default)]
    pub art: Vec<RawArt>,
    #[serde(default)]
    pub text: Vec<RawText>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, expecting = "a table with at, glyph and ink")]
pub struct RawCursor {
    pub at: Option<Vec<i32>>,
    pub glyph: Option<String>,
    pub ink: Option<String>,
}
