//! What happens anywhere in the game, for [`Registry::on`](crate::Registry::on).

use crate::event::report;
use crate::{Block, Cause, Mob, MobKind, Place, Player, Result};

/// Something that a function given to [`Registry::on`](crate::Registry::on) can
/// be about.
pub trait Event: 'static {
    /// What the game has to be told to ask about, if anything.
    #[doc(hidden)]
    const ASKS: Option<&'static str>;
}

macro_rules! watched {
    ($($(#[$about:meta])* $name:ident $(asks $asks:literal)? {
        $($(#[$field_about:meta])* $field:ident: $of:ty,)*
    })*) => {$(
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        pub struct $name {
            $($(#[$field_about])* pub $field: $of,)*
        }

        impl Event for $name {
            const ASKS: Option<&'static str> = watched!(@ $($asks)?);
        }
    )*};
    (@) => { None };
    (@ $asks:literal) => { Some($asks) };
}

macro_rules! cancelled {
    ($($name:ident)*) => {$(
        impl $name {
            /// Has it not happen.
            pub fn cancel(&mut self) {
                self.is_cancelled = true;
            }
        }
    )*};
}

watched! {
    /// A player goes about breaking a block: any, not only one of the mod's. What
    /// mods do themselves is not among it, as with all that can be cancelled.
    Breaking asks "break" {
        /// Which one.
        block: Block,
        /// Where it is.
        place: Place,
        /// Who it is.
        player: Player,
        /// Whether it is not to happen.
        is_cancelled: bool,
    }
    /// A player goes about placing a block: any, which is there for a moment
    /// already.
    Placing asks "place" {
        /// Which one.
        block: Block,
        /// Where it is.
        place: Place,
        /// Who it is.
        player: Player,
        /// Whether it is not to happen.
        is_cancelled: bool,
    }
    /// A player goes about using a block, such as a door or a chest, or something
    /// they hold on it. Comes once for each hand.
    Using asks "use" {
        /// Which one.
        block: Block,
        /// Where it is.
        place: Place,
        /// Who it is.
        player: Player,
        /// Whether it is not to happen.
        is_cancelled: bool,
    }
    /// A creature is about to come by itself. Not for those that come along with
    /// new land.
    Spawning asks "spawn" {
        /// Which kind it is.
        kind: MobKind,
        /// Where it would be.
        place: Place,
        /// Whether it is not to happen.
        is_cancelled: bool,
    }
    /// A player or any creature is about to be hurt.
    Hurt asks "hurt" {
        /// Who it is.
        whom: Being,
        /// Where they are.
        place: Place,
        /// How many half hearts it takes, before armor and the like. May be
        /// changed.
        half_hearts: f32,
        /// What does it.
        cause: Cause,
        /// Who does it, or `None` when it was nobody.
        by: Option<Being>,
    }
    /// A player is about to say something to all.
    Chat asks "chat" {
        /// What all are to read. May be changed.
        text: String,
        /// Who it is.
        player: Player,
        /// Whether nobody is to read it.
        is_cancelled: bool,
    }
    /// A player entered the world.
    Joined {
        /// Who it is.
        player: Player,
    }
    /// A player killed a creature, or another player.
    Killed {
        /// Which kind it was.
        mob: MobKind,
        /// Where it died.
        place: Place,
        /// Who killed it.
        player: Player,
    }
    /// Another second has passed. Places are in the overworld here.
    EverySecond {}
}

cancelled! { Breaking Placing Using Spawning Chat }

impl Hurt {
    /// Has nobody be hurt.
    pub fn cancel(&mut self) {
        self.half_hearts = 0.0;
    }
}

/// A player or a creature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Being {
    /// A player.
    Player(Player),
    /// A creature.
    Mob(Mob),
}

/// A player used one of the mod's commands.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Command {
    /// What they wrote after it, which may be nothing.
    pub words: String,
    /// Who it is.
    pub player: Player,
}

/// What a function may give that is told of an event: nothing, a [`Result`], or
/// for commands a text to answer with. An `Err` with a text is said in red.
pub trait Reply {
    #[doc(hidden)]
    fn reply(self, to: Option<&Player>);
}

impl Reply for () {
    fn reply(self, _: Option<&Player>) {}
}

impl Reply for Result {
    fn reply(self, to: Option<&Player>) {
        match (self, to) {
            (Err(error), Some(player)) => Err::<String, _>(error.to_string()).reply(Some(player)),
            (result, _) => report(result),
        }
    }
}

impl Reply for String {
    fn reply(self, to: Option<&Player>) {
        if let Some(player) = to {
            player.say(&self);
        }
    }
}

impl Reply for &str {
    fn reply(self, to: Option<&Player>) {
        self.to_owned().reply(to);
    }
}

impl<T: Reply> Reply for Result<T, String> {
    fn reply(self, to: Option<&Player>) {
        use crate::kit::Paint;
        match self {
            Ok(done) => done.reply(to),
            Err(why_not) => why_not.red().reply(to),
        }
    }
}

impl<T: Reply> Reply for Result<T, &str> {
    fn reply(self, to: Option<&Player>) {
        self.map_err(str::to_owned).reply(to);
    }
}
