//! What happens in the game, as mods get to know it.

use crate::wire::Reader;
use crate::{Block, Button, Item, Mob, Mod, Place, Player, ask};

/// A player using a block.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BlockUse {
    /// Which of the mod's blocks it is, or any block when the mod is asked
    /// whether they may.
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
    /// Which of the mod's blocks it is, or any block when the mod is asked
    /// whether they may.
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
    /// Which of the mod's blocks it is, or any block when the mod is asked
    /// whether they may.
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

/// A player pressing a button on a screen.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ButtonPress {
    /// Which one, of all that the mod's screens have.
    pub button: Button,
    /// The block whose screen it is, or `None` when it belongs to none.
    pub place: Option<Place>,
    /// Who pressed it.
    pub player: Player,
}

/// Items or fluids coming to a block, or leaving it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ContentsChange {
    /// Which of the mod's blocks it is.
    pub block: Block,
    /// Where it is.
    pub place: Place,
}

/// A player using a creature.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MobUse {
    /// Which of the mod's creatures it is.
    pub mob: Mob,
    /// Where it is.
    pub place: Place,
    /// Who used it.
    pub player: Player,
}

/// A creature that was hurt.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct MobHurt {
    /// Which of the mod's creatures it is.
    pub mob: Mob,
    /// Where it is.
    pub place: Place,
    /// How many half hearts it lost.
    pub half_hearts: f32,
    /// Who did it, or `None` when it was no player.
    pub by: Option<Player>,
}

/// A creature that died.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MobDeath {
    /// Which of the mod's creatures it was.
    pub mob: Mob,
    /// Where it died.
    pub place: Place,
}

/// A creature that may do something.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MobThink {
    /// Which of the mod's creatures it is.
    pub mob: Mob,
    /// Where it is.
    pub place: Place,
}

/// A player hitting a creature with an item.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ItemHit {
    /// Which of the mod's items it is.
    pub item: Item,
    /// Any creature, not only one of the mod's.
    pub mob: Mob,
    /// Where it is.
    pub place: Place,
    /// How many half hearts it lost.
    pub half_hearts: f32,
    /// Who hit it.
    pub player: Player,
}

/// A player breaking a block with an item.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ItemMine {
    /// Which of the mod's items it is.
    pub item: Item,
    /// Any block, not only one of the mod's.
    pub block: Block,
    /// Where it is.
    pub place: Place,
    /// Who breaks it.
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
        15 => mob_use(&mut about).map(|used| made.mob_used(used)),
        21.. => ask::ask(made, kind, &mut about),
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
        13 => {
            let button = format!("{}/{}", about.text()?, about.text()?).into();
            let player = about.player()?;
            made.button_pressed(ButtonPress {
                button,
                place: place_or_none(about),
                player,
            });
        }
        14 => made.contents_changed(ContentsChange {
            block: about.text()?.into(),
            place: about.place()?,
        }),
        16 => made.mob_hurt(MobHurt {
            mob: about.mob()?,
            place: about.place()?,
            half_hearts: about.decimal()?,
            by: if about.number()? == 0 {
                None
            } else {
                Some(about.player()?)
            },
        }),
        17 => made.mob_died(MobDeath {
            mob: about.mob()?,
            place: about.place()?,
        }),
        18 => made.mob_thinks(MobThink {
            mob: about.mob()?,
            place: about.place()?,
        }),
        19 => made.item_hit(ItemHit {
            item: about.text()?.into(),
            mob: about.mob()?,
            place: about.place()?,
            half_hearts: about.decimal()?,
            player: about.player()?,
        }),
        20 => made.item_mined(ItemMine {
            item: about.text()?.into(),
            block: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
        _ => return None,
    }
    Some(())
}

fn block(about: &mut Reader<'_>) -> Option<(Block, Place, Player)> {
    Some((about.text()?.into(), about.place()?, about.player()?))
}

fn mob_use(about: &mut Reader<'_>) -> Option<MobUse> {
    Some(MobUse {
        mob: about.mob()?,
        place: about.place()?,
        player: about.player()?,
    })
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
    Some(ItemUse {
        item,
        place: place_or_none(about),
        player,
    })
}

/// A place that is only there when a number other than 0 says so.
fn place_or_none(about: &mut Reader<'_>) -> Option<Place> {
    match about.number()? {
        0 => None,
        _ => about.place(),
    }
}
