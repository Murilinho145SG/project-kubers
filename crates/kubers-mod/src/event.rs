//! What happens in the game, as mods get to know it.

use crate::wire::Reader;
use crate::{Block, Item, Mod, Place, Player};

/// A player using a block.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockUse {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
    /// Who used it.
    pub player: Player,
}

/// A player putting a block somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockPlace {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is now.
    pub place: Place,
    /// Who put it there.
    pub player: Player,
}

/// A player breaking a block.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockBreak {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
    /// Who breaks it.
    pub player: Player,
}

/// A block whose time has come.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockTimer {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
}

/// A player using an item.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItemUse {
    /// Which of the mod's items it is.
    pub item: Item,
    /// The block that it was used on, or `None` when the player pointed at none.
    pub place: Option<Place>,
    /// Who used it.
    pub player: Player,
}

/// A player eating an item.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItemEat {
    /// Which of the mod's items it was.
    pub item: Item,
    /// Who ate it.
    pub player: Player,
}

/// A player walking over a block.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockStep {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
    /// Who walks there.
    pub player: Player,
}

/// A block beside which something has changed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockUpdate {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
}

/// A player using a command.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandUse {
    /// Which of the mod's commands it is, without the slash.
    pub command: String,
    /// What the player wrote after it, which may be nothing.
    pub words: String,
    /// Who used it.
    pub player: Player,
}

/// A player killing a creature.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MobKill {
    /// Which kind it was, such as `minecraft:zombie`.
    pub mob: String,
    /// Where it died.
    pub place: Place,
    /// Who killed it.
    pub player: Player,
}

/// Has the mod know what happened, and gives whether it did anything. `kind` is
/// one of the numbers in `Event.java` of `kubers-krs`. One that is not here is
/// from a newer kubers, and none of the mod's business.
pub(crate) fn tell(made: &mut impl Mod, kind: i32, about: &[u8]) -> bool {
    let mut about = Reader(about);
    let did = match kind {
        1 => block(&mut about).map(|(block, place, player)| {
            made.block_used(BlockUse {
                block,
                place,
                player,
            })
        }),
        2 => block(&mut about).map(|(block, place, player)| {
            made.block_placed(BlockPlace {
                block,
                place,
                player,
            });
            true
        }),
        3 => block(&mut about).map(|(block, place, player)| {
            made.block_broken(BlockBreak {
                block,
                place,
                player,
            });
            true
        }),
        4 => timer(&mut about).map(|timer| {
            made.block_timer(timer);
            true
        }),
        5 => item(&mut about).map(|used| made.item_used(used)),
        _ => tell_more(made, kind, &mut about).map(|()| true),
    };
    did.unwrap_or(false)
}

/// The same for those that the mod has nothing to answer to.
fn tell_more(made: &mut impl Mod, kind: i32, about: &mut Reader<'_>) -> Option<()> {
    match kind {
        6 => made.item_eaten(ItemEat {
            item: about.text()?.into(),
            player: about.player()?,
        }),
        7 => {
            let (block, place, player) = block(about)?;
            made.block_stepped_on(BlockStep {
                block,
                place,
                player,
            });
        }
        8 => made.block_updated(BlockUpdate {
            block: about.text()?.into(),
            place: about.place()?,
        }),
        9 => made.command_used(CommandUse {
            command: about.text()?,
            words: about.text()?,
            player: about.player()?,
        }),
        10 => made.player_joined(about.player()?),
        11 => made.mob_killed(MobKill {
            mob: about.text()?,
            place: about.place()?,
            player: about.player()?,
        }),
        12 => made.every_second(),
        _ => return None,
    }
    Some(())
}

fn block(about: &mut Reader<'_>) -> Option<(Block, Place, Player)> {
    Some((about.text()?.into(), about.place()?, about.player()?))
}

fn timer(about: &mut Reader<'_>) -> Option<BlockTimer> {
    Some(BlockTimer {
        block: about.text()?.into(),
        place: about.place()?,
    })
}

fn item(about: &mut Reader<'_>) -> Option<ItemUse> {
    let item = about.text()?.into();
    let player = about.player()?;
    let place = match about.number()? {
        0 => None,
        _ => Some(about.place()?),
    };
    Some(ItemUse {
        item,
        place,
        player,
    })
}
