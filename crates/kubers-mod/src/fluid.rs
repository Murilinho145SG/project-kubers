//! Fluids, and the tanks of blocks.

use crate::{Direction, Fluid, Place, Tank, WorldError, host};

/// How much a bucket holds, as fluids are counted.
pub const BUCKET: u32 = 1000;

/// So much of a fluid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidAmount {
    /// Which one.
    pub fluid: Fluid,
    /// How much, in thousandths of a [`BUCKET`].
    pub amount: u32,
}

/// Fluids. All amounts are in thousandths of a [`BUCKET`]. The tanks of the mod's
/// blocks come from `tanks` in `mod.toml`: players fill and empty them with buckets,
/// and the pipes of any mod with what they carry.
impl Place {
    /// What is in a tank of the block here, or `None` when it is empty or the
    /// block has no such tank.
    #[must_use]
    pub fn fluid(self, tank: &Tank) -> Option<FluidAmount> {
        host::fluid(self, tank)
    }

    /// Puts a fluid in a tank of the block here: all of it, or none. A tank holds
    /// one kind at a time. What `takes` in `mod.toml` says is for players and
    /// pipes, not for the mod.
    ///
    /// # Errors
    ///
    /// Fails when it does not fit, there is no such fluid, or the block has no
    /// such tank.
    pub fn add_fluid(self, tank: &Tank, fluid: &Fluid, amount: u32) -> Result<(), WorldError> {
        host::add_fluid(self, tank, fluid, amount)
    }

    /// Uses up a fluid in a tank of the block here: all of it, or none.
    ///
    /// # Errors
    ///
    /// Fails when there is not as much of that fluid, there is no such fluid, or
    /// the block has no such tank.
    pub fn use_fluid(self, tank: &Tank, fluid: &Fluid, amount: u32) -> Result<(), WorldError> {
        host::use_fluid(self, tank, fluid, amount)
    }

    /// Puts a fluid in whatever block is here, of any mod, the way a pipe that
    /// ends at that side of it does. Tells how much it took.
    ///
    /// # Errors
    ///
    /// Fails when there is no such fluid, or the place is out of reach.
    pub fn offer_fluid(
        self,
        side: Direction,
        fluid: &Fluid,
        amount: u32,
    ) -> Result<u32, WorldError> {
        host::offer_fluid(self, side, fluid, amount)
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
        fluid: &Fluid,
        amount: u32,
    ) -> Result<u32, WorldError> {
        host::request_fluid(self, side, fluid, amount)
    }
}
