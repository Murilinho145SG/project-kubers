//! What blocks hold, and the screens that players see.

use crate::{Bar, Direction, Item, Place, Player, Screen, Slots, Text, WorldError, host};

/// So many of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// Which one.
    pub item: Item,
    /// How many.
    pub count: u32,
}

/// What blocks hold. This is for those of the mod, with `slots`, `energy` or a
/// `screen` in `mod.toml`. The game keeps it with the world, and drops the items
/// when the block goes.
impl Place {
    /// What is in some of the slots of the block here, one after the other, with
    /// `None` for empty ones. It is nothing at all when the block has no such
    /// slots.
    #[must_use]
    pub fn contents(self, slots: &Slots) -> Vec<Option<Stack>> {
        host::contents(self, slots).unwrap_or_default()
    }

    /// How many of an item are in some of the slots of the block here.
    #[must_use]
    pub fn stored(self, slots: &Slots, item: &Item) -> u32 {
        let stacks = self.contents(slots).into_iter().flatten();
        let these = stacks.filter(|stack| stack.item == *item);
        these.map(|stack| stack.count).sum()
    }

    /// Puts items in slots of the block here: all of them, or none. What `takes`
    /// in `mod.toml` says is for players and pipes, not for the mod.
    ///
    /// # Errors
    ///
    /// Fails when they do not fit, there is no such item, or the block has no
    /// such slots.
    pub fn insert(self, slots: &Slots, item: &Item, count: u32) -> Result<(), WorldError> {
        host::insert(self, slots, item, count)
    }

    /// Takes items from slots of the block here: all of them, or none.
    ///
    /// # Errors
    ///
    /// Fails when there are not as many, there is no such item, or the block has
    /// no such slots.
    pub fn extract(self, slots: &Slots, item: &Item, count: u32) -> Result<(), WorldError> {
        host::extract(self, slots, item, count)
    }

    /// How much energy the block here holds, or `None` when it is not for that.
    #[must_use]
    pub fn energy(self) -> Option<u32> {
        host::energy(self)
    }

    /// Gives the block here energy, as much as still fits, and tells how much
    /// that was.
    ///
    /// # Errors
    ///
    /// Fails when the block holds no energy.
    pub fn add_energy(self, amount: u32) -> Result<u32, WorldError> {
        host::add_energy(self, amount)
    }

    /// Uses up energy of the block here: all of it, or none.
    ///
    /// # Errors
    ///
    /// Fails when there is not as much, or the block holds no energy.
    pub fn use_energy(self, amount: u32) -> Result<(), WorldError> {
        host::use_energy(self, amount)
    }

    /// Puts items in whatever block is here, of the game or any mod, the way a
    /// pipe that ends at that side of it does. Tells how many it took, which is
    /// 0 when it is full or takes no items.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, or the place is out of reach.
    pub fn offer_item(self, side: Direction, item: &Item, count: u32) -> Result<u32, WorldError> {
        host::offer_item(self, side, item, count)
    }

    /// Takes items from whatever block is here, of the game or any mod, the way a
    /// pipe that starts at that side of it does. Tells how many it gave.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, or the place is out of reach.
    pub fn request_item(self, side: Direction, item: &Item, count: u32) -> Result<u32, WorldError> {
        host::request_item(self, side, item, count)
    }

    /// Gives energy to whatever block is here, of any mod, the way a cable that
    /// ends at that side of it does. Tells how much it took. Blocks with `gives`
    /// in `mod.toml` do this by themselves with what they hold.
    ///
    /// # Errors
    ///
    /// Fails when the place is out of reach.
    pub fn offer_energy(self, side: Direction, amount: u32) -> Result<u32, WorldError> {
        host::offer_energy(self, side, amount)
    }

    /// Has a bar on the screen of the block here show that so much is done of
    /// all there is to do.
    ///
    /// # Errors
    ///
    /// Fails when the block has no such bar.
    pub fn set_bar(self, bar: &Bar, done: u32, of: u32) -> Result<(), WorldError> {
        let thousandths = u64::from(done) * 1000 / u64::from(of.max(1));
        host::set_bar(
            self,
            bar,
            u32::try_from(thousandths.min(1000)).unwrap_or(1000),
        )
    }

    /// Writes something on the screen of the block here.
    ///
    /// # Errors
    ///
    /// Fails when the screen has no such text.
    pub fn set_text(self, text: &Text, content: &str) -> Result<(), WorldError> {
        host::set_text(self, text, content)
    }
}

/// Screens.
impl Player {
    /// Shows them the screen of one of the mod's blocks. The game does so by
    /// itself when they use the block and [`Mod::block_used`](crate::Mod::block_used)
    /// gives `false`.
    ///
    /// # Errors
    ///
    /// Fails when the block has no screen, or they have left.
    pub fn open_block(&self, place: Place) -> Result<(), WorldError> {
        host::open_block(self.id, place)
    }

    /// Shows them one of the `[screens]` in `mod.toml`, with these texts on it.
    /// To have it say something else, open it again.
    ///
    /// # Errors
    ///
    /// Fails when there is no such screen, or they have left.
    pub fn open_screen(&self, screen: &Screen, texts: &[(&Text, &str)]) -> Result<(), WorldError> {
        host::open_screen(self.id, screen, texts)
    }
}
