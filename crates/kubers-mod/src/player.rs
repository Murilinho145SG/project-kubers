//! Players, and what a mod can do for them.

use std::cmp::Ordering;
use std::hash::{Hash, Hasher};

use crate::{Effect, Item, Place, Result, host};

/// Every player in the game, in whichever world.
#[must_use]
pub fn players() -> Vec<Player> {
    host::players()
}

/// How the game tells players and creatures apart, whatever they are called.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct EntityId(pub(crate) [u8; 16]);

/// A player. May be kept for later, when they might have left the game. The same
/// one is equal to themselves even after they changed their name.
#[derive(Debug, Clone)]
pub struct Player {
    pub(crate) id: EntityId,
    name: String,
}

impl PartialEq for Player {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Player {}

impl PartialOrd for Player {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Player {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl Hash for Player {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl Player {
    pub(crate) fn new(id: EntityId, name: String) -> Self {
        Self { id, name }
    }

    /// What they are called.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Tells them something, in their chat.
    pub fn say(&self, text: &str) {
        host::say(self.id, text);
    }

    /// Shows them something for a moment, above what they hold. For what
    /// changes often, which would fill the chat.
    pub fn show(&self, text: &str) {
        host::show(self.id, text);
    }

    /// Shows them something large, in the middle of the screen, with a smaller
    /// line below that may be empty.
    pub fn title(&self, text: &str, below: &str) {
        host::title(self.id, text, below);
    }

    /// Where they stand, or `None` when they are in another world.
    #[must_use]
    pub fn place(&self) -> Option<Place> {
        host::player_place(self.id)
    }

    /// Takes them to a place in this world, from any other too.
    ///
    /// # Errors
    ///
    /// Fails when they have left, or the place is above or below the world.
    pub fn teleport(&self, place: Place) -> Result {
        host::teleport(self.id, place)
    }

    /// Whether they are sneaking.
    #[must_use]
    pub fn is_sneaking(&self) -> bool {
        host::is_sneaking(self.id)
    }

    /// Whether they are in creative mode.
    #[must_use]
    pub fn is_creative(&self) -> bool {
        host::is_creative(self.id)
    }

    /// How healthy they are, in half hearts: 20 at most, for most. 0 for those
    /// who have left.
    #[must_use]
    pub fn health(&self) -> f32 {
        host::health(self.id)
    }

    /// Heals them by so many half hearts.
    pub fn heal(&self, half_hearts: f32) {
        host::heal(self.id, half_hearts.max(0.0));
    }

    /// Hurts them by so many half hearts, less what protects them from magic.
    pub fn hurt(&self, half_hearts: f32) {
        host::hurt(self.id, half_hearts.max(0.0));
    }

    /// Gives them an effect, such as
    /// [`effects::SPEED`](crate::effects::SPEED), from level 1 on.
    ///
    /// # Errors
    ///
    /// Fails when there is no such effect, or they have left.
    pub fn effect(&self, effect: impl Into<Effect>, seconds: u32, level: u8) -> Result {
        host::effect(self.id, effect.into().id(), seconds, level)
    }

    /// Gives them experience.
    pub fn experience(&self, points: u32) {
        host::experience(self.id, points);
    }

    /// What they hold in their main hand.
    #[must_use]
    pub fn held(&self) -> Option<Item> {
        host::held(self.id)
    }

    /// Whether they have a piece of armor on.
    #[must_use]
    pub fn wears(&self, item: impl Into<Item>) -> bool {
        host::wears(self.id, &item.into())
    }

    /// Uses up the tool in their main hand a little, which breaks it in the end.
    /// Nothing comes of it for items that do not wear out, and in creative mode.
    pub fn wear_held(&self, uses: u32) {
        host::wear_held(self.id, uses);
    }

    /// Whether they hold an item in their main hand.
    #[must_use]
    pub fn holds(&self, item: impl Into<Item>) -> bool {
        self.held() == Some(item.into())
    }

    /// How many of an item they carry.
    #[must_use]
    pub fn count(&self, item: impl Into<Item>) -> u32 {
        host::count(self.id, &item.into())
    }

    /// Gives them items. What they have no room for falls to the ground.
    ///
    /// # Errors
    ///
    /// Fails when there is no such item, it is too many, or they have left.
    pub fn give(&self, item: impl Into<Item>, count: u32) -> Result {
        host::give(self.id, &item.into(), count)
    }

    /// Takes items from what they carry: all of them, or none.
    ///
    /// # Errors
    ///
    /// Fails when they do not have that many, there is no such item, or they
    /// have left.
    pub fn take(&self, item: impl Into<Item>, count: u32) -> Result {
        host::take(self.id, &item.into(), count)
    }

    /// Shows them the screen of one of the mod's blocks. The game does so by
    /// itself when they use the block and it has nothing else to do.
    ///
    /// # Errors
    ///
    /// Fails when the block has no screen, or they have left.
    pub fn open_block(&self, place: Place) -> Result {
        host::open_block(self.id, place)
    }
}
