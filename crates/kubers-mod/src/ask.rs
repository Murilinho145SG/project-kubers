//! What the game asks mods before it does something. `asks` in `mod.toml` says
//! which of these questions the mod wants to have.

use crate::wire::{Reader, Writer};
use crate::{BlockBreak, BlockPlace, BlockUse, Mob, MobKind, Mod, Place, Player, hook, host};

/// A player or a creature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Being {
    /// A player.
    Player(Player),
    /// A creature.
    Mob(Mob),
}

/// Someone about to be hurt.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Harm {
    /// Who it is.
    pub whom: Being,
    /// Where they are.
    pub place: Place,
    /// How many half hearts it would take, before armor and the like.
    pub half_hearts: f32,
    /// What does it, as the game calls it, such as `minecraft:fall`.
    pub cause: String,
    /// Who does it, or `None` when it was nobody.
    pub by: Option<Being>,
}

/// A creature about to come by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MobSpawn {
    /// Which kind it is.
    pub kind: MobKind,
    /// Where it would be.
    pub place: Place,
}

/// A player about to say something to all.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ChatLine {
    /// What they wrote.
    pub text: String,
    /// Who it is.
    pub player: Player,
}

/// Asks the mod, and gives whether it has something against it or has left
/// another answer. So a mod that does not know a question has none.
pub(crate) fn ask(made: &mut impl Mod, kind: i32, about: &mut Reader<'_>) -> Option<bool> {
    Some(match kind {
        21 => !made.may_break(BlockBreak {
            block: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
        22 => !made.may_place(BlockPlace {
            block: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
        23 => !made.may_use(BlockUse {
            block: about.text()?.into(),
            place: about.place()?,
            player: about.player()?,
        }),
        24 => !made.may_spawn(MobSpawn {
            kind: about.text()?.into(),
            place: about.place()?,
        }),
        25 => {
            let harm = Harm {
                whom: being(about)?,
                place: about.place()?,
                half_hearts: about.decimal()?,
                cause: about.text()?,
                by: being(about),
            };
            let before = harm.half_hearts;
            let after = made.hurting(harm);
            host::answer(Writer::default().decimal(after));
            after.to_bits() != before.to_bits()
        }
        26 => {
            let line = ChatLine {
                text: about.text()?,
                player: about.player()?,
            };
            let before = line.text.clone();
            let after = made.chat(line);
            let is_changed = after.as_ref() != Some(&before);
            // Without an answer, nobody gets to see it.
            if let Some(after) = after {
                host::answer(Writer::default().text(&after));
            }
            is_changed
        }
        27 => hook::ask(made, about)?,
        _ => return None,
    })
}

/// A number says first what comes: 0 for nobody, 1 for a player.
fn being(about: &mut Reader<'_>) -> Option<Being> {
    Some(match about.number()? {
        0 => return None,
        1 => Being::Player(about.player()?),
        _ => Being::Mob(about.mob()?),
    })
}
