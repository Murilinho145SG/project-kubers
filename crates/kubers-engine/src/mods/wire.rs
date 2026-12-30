//! How a program and whoever runs it write things down for each other. The other
//! half is `wire.rs` in `kubers-mod`, which says how.

use super::event::Being;
use crate::bytes::Place;

/// Writes one thing after another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Writer(pub(super) Vec<u8>);

impl Writer {
    pub(super) fn number(mut self, number: i32) -> Self {
        self.0.extend(number.to_le_bytes());
        self
    }

    pub(super) fn text(self, text: &str) -> Self {
        let mut this = self.number(i32::try_from(text.len()).unwrap_or(i32::MAX));
        this.0.extend(text.as_bytes());
        this
    }

    pub(super) fn place(self, place: Place) -> Self {
        self.number(place.x).number(place.y).number(place.z)
    }

    /// Someone, by what they go by and their name.
    pub(super) fn who(mut self, id: u128, name: &str) -> Self {
        self.0.extend(id.to_be_bytes());
        self.text(name)
    }

    /// A creature, which is written like someone.
    pub(super) fn mob(self, mob: &Being) -> Self {
        let (Being::Player(id, name) | Being::Mob(id, name)) = mob;
        self.who(*id, name)
    }

    /// Someone of either kind, or nobody.
    pub(super) fn being(self, being: Option<&Being>) -> Self {
        let Some(being) = being else {
            return self.number(0);
        };
        let kind = match being {
            Being::Player(..) => 1,
            Being::Mob(..) => 2,
        };
        self.number(kind).mob(being)
    }

    pub(super) fn decimal(self, number: f32) -> Self {
        self.number(number.to_bits().cast_signed())
    }
}

/// Why a program gets no answer, and is stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Wrong(pub(super) &'static str);

const MALFORMED: Wrong = Wrong("it asked for something in a way that makes no sense");

/// Reads one thing after another.
#[derive(Debug)]
pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl<'a> Reader<'a> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], Wrong> {
        let (taken, rest) = self.0.split_first_chunk().ok_or(MALFORMED)?;
        self.0 = rest;
        Ok(*taken)
    }

    pub(super) fn number(&mut self) -> Result<i32, Wrong> {
        self.array().map(i32::from_le_bytes)
    }

    pub(super) fn decimal(&mut self) -> Result<f32, Wrong> {
        let number = f32::from_bits(self.number()?.cast_unsigned());
        number.is_finite().then_some(number).ok_or(MALFORMED)
    }

    pub(super) fn text(&mut self) -> Result<&'a str, Wrong> {
        let length = usize::try_from(self.number()?).map_err(|_| MALFORMED)?;
        let (taken, rest) = self.0.split_at_checked(length).ok_or(MALFORMED)?;
        self.0 = rest;
        str::from_utf8(taken).map_err(|_| MALFORMED)
    }

    pub(super) fn place(&mut self) -> Result<Place, Wrong> {
        Ok(Place {
            x: self.number()?,
            y: self.number()?,
            z: self.number()?,
        })
    }

    pub(super) fn id(&mut self) -> Result<u128, Wrong> {
        self.array().map(u128::from_be_bytes)
    }
}
