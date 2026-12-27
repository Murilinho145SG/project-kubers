//! How the mod and the game write things down for each other. The other half is
//! `Wire.java` in `kubers-krs`.
//!
//! Numbers have four bytes, the lowest first, and texts their length before
//! them. What is added later comes at the end, where older mods do not look.

use crate::player::EntityId;
use crate::{Mob, Place, Player};

/// Reads what the game wrote. Gives nothing where there is no more.
pub(crate) struct Reader<'a>(pub(crate) &'a [u8]);

impl Reader<'_> {
    pub(crate) fn number(&mut self) -> Option<i32> {
        let (number, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(i32::from_le_bytes(*number))
    }

    pub(crate) fn long(&mut self) -> Option<u64> {
        let (number, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(u64::from_le_bytes(*number))
    }

    pub(crate) fn text(&mut self) -> Option<String> {
        let length = usize::try_from(self.number()?).ok()?;
        let (text, rest) = self.0.split_at_checked(length)?;
        self.0 = rest;
        String::from_utf8(text.to_vec()).ok()
    }

    pub(crate) fn place(&mut self) -> Option<Place> {
        Some(Place {
            x: self.number()?,
            y: self.number()?,
            z: self.number()?,
        })
    }

    pub(crate) fn decimal(&mut self) -> Option<f32> {
        Some(f32::from_bits(self.number()?.cast_unsigned()))
    }

    pub(crate) fn player(&mut self) -> Option<Player> {
        Some(Player::new(self.id()?, self.text()?))
    }

    pub(crate) fn mob(&mut self) -> Option<Mob> {
        Some(Mob::new(self.id()?, self.text()?.into()))
    }

    fn id(&mut self) -> Option<EntityId> {
        let (id, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(EntityId(*id))
    }
}

/// Writes what the game is to read.
#[derive(Default)]
pub(crate) struct Writer(pub(crate) Vec<u8>);

impl Writer {
    pub(crate) fn number(mut self, number: i32) -> Self {
        self.0.extend(number.to_le_bytes());
        self
    }

    pub(crate) fn long(mut self, number: u64) -> Self {
        self.0.extend(number.to_le_bytes());
        self
    }

    pub(crate) fn text(mut self, text: &str) -> Self {
        // No text is longer: a program has less memory.
        self = self.number(i32::try_from(text.len()).unwrap_or(i32::MAX));
        self.0.extend(text.as_bytes());
        self
    }

    pub(crate) fn place(self, place: Place) -> Self {
        self.number(place.x).number(place.y).number(place.z)
    }

    /// By its bits, which the game takes for the same number.
    pub(crate) fn decimal(self, number: f32) -> Self {
        self.number(number.to_bits().cast_signed())
    }

    /// A player or a creature.
    pub(crate) fn id(mut self, id: EntityId) -> Self {
        self.0.extend(id.0);
        self
    }
}
