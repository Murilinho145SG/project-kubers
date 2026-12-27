//! What happens to the things that a mod adds, and the traits that take it in.

use crate::{Block, Button, Mob, Place, Player, Result, host};

macro_rules! events {
    ($($(#[$about:meta])* $name:ident { $($(#[$field_about:meta])* $field:ident: $of:ty,)* })*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub struct $name {
            $($(#[$field_about])* pub $field: $of,)*
        }
    )*};
}

events! {
    /// A player used the block, with a right click.
    Used {
        /// Where the block is.
        place: Place,
        /// Who used it.
        player: Player,
    }
    /// A player put the block somewhere.
    Placed {
        /// Where the block is now.
        place: Place,
        /// Who put it there.
        player: Player,
    }
    /// A player is breaking the block, which is still there.
    Broken {
        /// Where the block is.
        place: Place,
        /// Who breaks it.
        player: Player,
    }
    /// The time of the block has come.
    Tick {
        /// Where the block is.
        place: Place,
    }
    /// A player is walking over the block.
    Stepped {
        /// Where the block is.
        place: Place,
        /// Who walks there.
        player: Player,
    }
    /// Something beside the block has changed.
    Updated {
        /// Where the block is.
        place: Place,
    }
    /// Something was put in the block, or taken out.
    Changed {
        /// Where the block is.
        place: Place,
    }
    /// A player pressed a button on a screen.
    Pressed {
        /// Which one: equal to the field that stands for it.
        button: Button,
        /// Who pressed it.
        player: Player,
    }
    /// A player used the item, with a right click.
    ItemUsed {
        /// The block that it was used on, or `None` when the player pointed at
        /// none.
        place: Option<Place>,
        /// Who used it.
        player: Player,
    }
    /// A player ate the item.
    Eaten {
        /// Who ate it.
        player: Player,
    }
    /// A player hit a creature with the item.
    Hit {
        /// Any creature, not only one of the mod's.
        mob: Mob,
        /// Where it is.
        place: Place,
        /// How many half hearts it lost.
        half_hearts: f32,
        /// Who hit it.
        player: Player,
    }
    /// A player is breaking a block with the item. The block is still there.
    Mined {
        /// Any block, not only one of the mod's.
        block: Block,
        /// Where it is.
        place: Place,
        /// Who breaks it.
        player: Player,
    }
    /// A player used the creature, with a right click.
    MobUsed {
        /// The creature.
        mob: Mob,
        /// Where it is.
        place: Place,
        /// Who used it.
        player: Player,
    }
    /// The creature was hurt, and lives.
    MobHurt {
        /// The creature.
        mob: Mob,
        /// Where it is.
        place: Place,
        /// How many half hearts it lost.
        half_hearts: f32,
        /// Who did it, or `None` when it was no player.
        by: Option<Player>,
    }
    /// The creature died, of whatever it was.
    Died {
        /// The creature.
        mob: Mob,
        /// Where it died.
        place: Place,
    }
    /// Another second in the life of the creature.
    Think {
        /// The creature.
        mob: Mob,
        /// Where it is.
        place: Place,
    }
}

/// What came of a player using something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The mod did something, so nothing else happens.
    Done,
    /// The block shows its screen.
    OpenScreen,
    /// All goes on as if the mod was not asked: a block with a screen shows it,
    /// and others have the player use what they hold.
    Pass,
}

/// It was tried, so it is [`Action::Done`] even when it failed.
impl From<Result> for Action {
    fn from(result: Result) -> Self {
        report(result);
        Self::Done
    }
}

/// Has the author know of mistakes. That something is full, empty or gone is in
/// the nature of things.
pub(crate) fn report(result: Result) {
    use crate::WorldError::{NotYours, TooMany, UnknownName};
    if let Err(error @ (NotYours | TooMany | UnknownName)) = result {
        host::log(&format!("something was not done: {error}"));
    }
}

/// What a kind of block does. All of it is optional.
///
/// `self` is the very block that it is about, with what it remembers. What fails
/// with `?` ends there: the game goes on, and mistakes are in its log.
#[expect(unused_variables, reason = "they are there for those who do something")]
pub trait BlockEvents {
    /// A player used it, with a right click.
    fn used(&mut self, e: &Used) -> Action {
        Action::Pass
    }

    /// A player put it somewhere.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn placed(&mut self, e: &Placed) -> Result {
        Ok(())
    }

    /// A player is breaking it. Not called for what else takes blocks away, such
    /// as explosions. What it remembers goes with it either way.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn broken(&mut self, e: &Broken) -> Result {
        Ok(())
    }

    /// Its time has come: again and again with `ticks` in its `#[block]`, or once
    /// after each [`Place::wake_after`].
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn tick(&mut self, e: &Tick) -> Result {
        Ok(())
    }

    /// Players or pipes put items or fluids in it, or took some out. What the mod
    /// itself does there is not told, nor what energy comes and goes.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn changed(&mut self, e: &Changed) -> Result {
        Ok(())
    }

    /// A player pressed a button on its screen.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn pressed(&mut self, e: &Pressed) -> Result {
        Ok(())
    }

    /// Something next to it has changed, such as the redstone there: see
    /// [`Place::is_powered`].
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn updated(&mut self, e: &Updated) -> Result {
        Ok(())
    }

    /// A player is walking over it. Called again and again while they do, up to 20
    /// times a second.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn stepped(&mut self, e: &Stepped) -> Result {
        Ok(())
    }
}

/// What a kind of item does. All of it is optional.
#[expect(unused_variables, reason = "they are there for those who do something")]
pub trait ItemEvents {
    /// A player used it, with a right click. Tools need `usable` in their
    /// `#[item]` for this, and then do no more of what the game has them do, such
    /// as an axe that strips logs. Food is eaten instead.
    fn used(&mut self, e: &ItemUsed) -> Action {
        Action::Pass
    }

    /// A player ate it.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn eaten(&mut self, e: &Eaten) -> Result {
        Ok(())
    }

    /// A player hit a creature with it.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn hit(&mut self, e: &Hit) -> Result {
        Ok(())
    }

    /// A player is breaking a block with it.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn mined(&mut self, e: &Mined) -> Result {
        Ok(())
    }
}

/// What a kind of creature does. All of it is optional.
///
/// `self` is the very creature that it is about, with what it remembers.
#[expect(unused_variables, reason = "they are there for those who do something")]
pub trait MobEvents {
    /// A player used it, with a right click. With [`Action::Pass`], animals take
    /// what they are fed with.
    fn used(&mut self, e: &MobUsed) -> Action {
        Action::Pass
    }

    /// It was hurt, and lives.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn hurt(&mut self, e: &MobHurt) -> Result {
        Ok(())
    }

    /// It died.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn died(&mut self, e: &Died) -> Result {
        Ok(())
    }

    /// It may do something: called once a second.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn think(&mut self, e: &Think) -> Result {
        Ok(())
    }
}

/// What a screen does that belongs to no block.
#[expect(unused_variables, reason = "they are there for those who do something")]
pub trait ScreenEvents {
    /// A player pressed a button on it.
    ///
    /// # Errors
    ///
    /// Whatever could not be done.
    fn pressed(&mut self, e: &Pressed) -> Result {
        Ok(())
    }
}
