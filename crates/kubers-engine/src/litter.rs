//! Items that lie around, as they are in the game's own files.

use crate::catalog::Catalog;
use crate::fall::Fall;
use crate::nbt::{Compound, Tag};
use crate::stack::Stack;

/// What items are called among creatures and things.
const ITEM: &str = "minecraft:item";

/// Items that somebody left somewhere.
#[derive(Debug, Clone)]
pub(crate) struct Left {
    pub(crate) uuid: u128,
    pub(crate) stack: Stack,
    pub(crate) fall: Fall,
    /// The ticks that they have been there.
    pub(crate) age: i32,
    /// The ticks until they can be taken up.
    pub(crate) delay: i32,
    /// Who threw them.
    pub(crate) by: Option<u128>,
    /// All that the file says of them.
    pub(crate) written: Compound,
}

/// Reads one of them, unless it is no item or one that nothing is known of.
pub(crate) fn left(written: &Compound, catalog: &Catalog) -> Option<Left> {
    if written.get("id")?.as_text()? != ITEM {
        return None;
    }
    let number = |name| written.get(name).and_then(Tag::as_int);
    let motion = written.get("Motion").and_then(Tag::as_doubles);
    Some(Left {
        uuid: written.get("UUID")?.as_uuid()?,
        stack: Stack::from_file(written.get("Item")?.as_compound()?, catalog)?,
        fall: Fall {
            at: written.get("Pos")?.as_doubles()?,
            motion: motion.unwrap_or_default(),
            is_on_ground: false,
        },
        age: number("Age").unwrap_or_default(),
        delay: number("PickupDelay").unwrap_or_default(),
        by: written.get("Thrower").and_then(Tag::as_uuid),
        written: written.clone(),
    })
}

impl Left {
    pub(crate) fn to_file(&self, catalog: &Catalog) -> Compound {
        let mut file = self.written.clone();
        file.set("id", Tag::name(ITEM));
        file.set("UUID", Tag::uuid(self.uuid));
        file.set("Item", Tag::Compound(self.stack.to_file(catalog)));
        file.set("Pos", Tag::doubles(&self.fall.at));
        file.set("Motion", Tag::doubles(&self.fall.motion));
        file.set("OnGround", Tag::byte(self.fall.is_on_ground.into()));
        let short = |number: i32| Tag::short(i16::try_from(number).unwrap_or(i16::MAX));
        file.set("Age", short(self.age));
        file.set("PickupDelay", short(self.delay));
        if file.get("Health").is_none() {
            // As much as the game gives them.
            file.set("Health", Tag::short(5));
        }
        if let Some(by) = self.by {
            file.set("Thrower", Tag::uuid(by));
        }
        file
    }
}
