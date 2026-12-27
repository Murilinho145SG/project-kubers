//! What blocks of the game and of any mod hold, the way that pipes and cables get
//! at it.

use crate::{Direction, Fluid, Item, Place, Result, host};

/// Whatever block is there: a chest, or a machine of another mod.
impl Place {
    /// Puts items in whatever block is here, of the game or any mod, the way a
    /// pipe that ends at that side of it does. Tells how many it took, which is
    /// 0 when it is full or takes no items.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, or the place is out of reach.
    pub fn offer_item(self, side: Direction, item: impl Into<Item>, count: u32) -> Result<u32> {
        host::offer_item(self, side, &item.into(), count)
    }

    /// Takes items from whatever block is here, of the game or any mod, the way a
    /// pipe that starts at that side of it does. Tells how many it gave.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, or the place is out of reach.
    pub fn request_item(self, side: Direction, item: impl Into<Item>, count: u32) -> Result<u32> {
        host::request_item(self, side, &item.into(), count)
    }

    /// Gives energy to whatever block is here, of any mod, the way a cable that
    /// ends at that side of it does. Tells how much it took. Blocks with `gives`
    /// in their `#[energy]` do this by themselves with what they hold.
    ///
    /// # Errors
    ///
    /// Fails when the place is out of reach.
    pub fn offer_energy(self, side: Direction, amount: u32) -> Result<u32> {
        host::offer_energy(self, side, amount)
    }

    /// Puts a fluid, in thousandths of a [`BUCKET`](crate::BUCKET), in whatever block is here, of any mod, the way a pipe that
    /// ends at that side of it does. Tells how much it took.
    ///
    /// # Errors
    ///
    /// Fails when there is no such fluid, or the place is out of reach.
    pub fn offer_fluid(self, side: Direction, fluid: impl Into<Fluid>, amount: u32) -> Result<u32> {
        host::offer_fluid(self, side, &fluid.into(), amount)
    }

    /// Takes a fluid from whatever block is here, of any mod, the way a pipe that
    /// starts at that side of it does. Tells how much it gave.
    ///
    /// # Errors
    ///
    /// Fails when there is no such fluid, or the place is out of reach.
    pub fn request_fluid(
        self,
        side: Direction,
        fluid: impl Into<Fluid>,
        amount: u32,
    ) -> Result<u32> {
        host::request_fluid(self, side, &fluid.into(), amount)
    }
}
