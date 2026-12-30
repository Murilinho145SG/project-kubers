//! What happens in the world, for programs to know. The other half is
//! `dispatch.rs` in `kubers-mod`.

use super::wire::Writer;
use crate::bytes::Place;
use crate::players::Player;

/// Someone that can be hurt, by what they go by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Being {
    /// With their name.
    Player(u128, String),
    /// With the full name of its kind.
    Mob(u128, String),
}

impl Being {
    pub(crate) fn name(&self) -> &str {
        let (Self::Player(_, name) | Self::Mob(_, name)) = self;
        name
    }
}

/// Something that happened, or is about to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Event {
    pub(super) kind: i32,
    pub(super) about: Vec<u8>,
}

/// The events of a block that a player has something to do with.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ByPlayer {
    Used = 1,
    Placed = 2,
    Broken = 3,
    SteppedOn = 7,
    MayBreak = 21,
    MayPlace = 22,
    MayUse = 23,
}

/// Those that come about by themselves.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ByItself {
    Timer = 4,
    /// Something beside it has changed.
    Updated = 8,
    /// Somebody else than the mod put something in it, or took it out.
    ContentsChanged = 14,
    /// It is not there any more.
    Gone = 28,
}

impl Event {
    fn new(kind: i32, about: Writer) -> Self {
        Self {
            kind,
            about: about.0,
        }
    }

    pub(crate) fn block(what: ByItself, block: &str, place: Place) -> Self {
        Self::new(what as i32, Writer::default().text(block).place(place))
    }

    pub(crate) fn by(what: ByPlayer, block: &str, place: Place, player: &Player) -> Self {
        let about = Writer::default().text(block).place(place);
        Self::new(what as i32, about.who(player.uuid, &player.name))
    }

    /// `place` is that of the block that it was used on, if any.
    pub(crate) fn item_used(item: &str, player: &Player, place: Option<Place>) -> Self {
        let about = Writer::default().text(item).who(player.uuid, &player.name);
        let about = about.number(place.is_some().into());
        let about = match place {
            Some(place) => about.place(place),
            None => about,
        };
        Self::new(5, about)
    }

    pub(crate) fn item_eaten(item: &str, player: &Player) -> Self {
        let about = Writer::default().text(item).who(player.uuid, &player.name);
        Self::new(6, about)
    }

    pub(crate) fn command(command: &str, words: &str, player: &Player) -> Self {
        let about = Writer::default().text(command).text(words);
        Self::new(9, about.who(player.uuid, &player.name))
    }

    pub(crate) fn joined(player: &Player) -> Self {
        Self::new(10, Writer::default().who(player.uuid, &player.name))
    }

    pub(crate) fn every_second() -> Self {
        Self::new(12, Writer::default())
    }

    /// `place` is that of the block whose screen it is, if any.
    pub(crate) fn button_pressed(
        screen: &str,
        button: &str,
        player: &Player,
        place: Option<Place>,
    ) -> Self {
        let about = Writer::default().text(screen).text(button);
        let about = about.who(player.uuid, &player.name);
        let about = about.number(place.is_some().into());
        let about = match place {
            Some(place) => about.place(place),
            None => about,
        };
        Self::new(13, about)
    }

    /// A block is being broken with one of the mod's items in the hand.
    pub(crate) fn item_mined(item: &str, block: &str, place: Place, player: &Player) -> Self {
        let about = Writer::default().text(item).text(block).place(place);
        Self::new(20, about.who(player.uuid, &player.name))
    }

    pub(crate) fn chat(text: &str, player: &Player) -> Self {
        let about = Writer::default().text(text);
        Self::new(26, about.who(player.uuid, &player.name))
    }

    /// A player killed a creature of whatever kind.
    pub(crate) fn mob_killed(kind: &str, place: Place, player: &Player) -> Self {
        let about = Writer::default().text(kind).place(place);
        Self::new(11, about.who(player.uuid, &player.name))
    }

    pub(crate) fn mob_used(mob: &Being, place: Place, player: &Player) -> Self {
        let about = Writer::default().mob(mob).place(place);
        Self::new(15, about.who(player.uuid, &player.name))
    }

    /// `lost` is what it cost of its health.
    pub(crate) fn mob_hurt(mob: &Being, place: Place, lost: f32, by: Option<&Player>) -> Self {
        let about = Writer::default().mob(mob).place(place).decimal(lost);
        let about = about.number(by.is_some().into());
        let about = match by {
            Some(player) => about.who(player.uuid, &player.name),
            None => about,
        };
        Self::new(16, about)
    }

    pub(crate) fn mob_died(mob: &Being, place: Place) -> Self {
        Self::new(17, Writer::default().mob(mob).place(place))
    }

    pub(crate) fn mob_thinks(mob: &Being, place: Place) -> Self {
        Self::new(18, Writer::default().mob(mob).place(place))
    }

    /// A player hit a creature with one of the mod's items.
    pub(crate) fn item_hit(
        item: &str,
        mob: &Being,
        place: Place,
        lost: f32,
        player: &Player,
    ) -> Self {
        let about = Writer::default().text(item).mob(mob).place(place);
        Self::new(19, about.decimal(lost).who(player.uuid, &player.name))
    }

    /// Something is about to hurt somebody. The answer is by how much.
    pub(crate) fn hurting(
        whom: &Being,
        place: Place,
        amount: f32,
        cause: &str,
        by: Option<&Being>,
    ) -> Self {
        let about = Writer::default().being(Some(whom)).place(place);
        Self::new(25, about.decimal(amount).text(cause).being(by))
    }

    /// It is not there any more, and does not come back.
    pub(crate) fn mob_gone(mob: &Being) -> Self {
        Self::new(29, Writer::default().mob(mob))
    }
}
