//! Numbers, words and places the way that Minecraft writes them.

use thiserror::Error;

use crate::chunk::{BOTTOM, HEIGHT};
use crate::phrase::Phrase;
use crate::show::Style;

/// What a player's game sent makes no sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("a malformed packet")]
pub(crate) struct Malformed;

/// Where a block is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Place {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) z: i32,
}

impl Place {
    /// The six places right beside it.
    pub(crate) fn beside(self) -> [Self; 6] {
        let Self { x, y, z } = self;
        // At the end of all numbers there is no world any more.
        let at = |by: [i32; 3]| Self {
            x: x.wrapping_add(by[0]),
            y: y.wrapping_add(by[1]),
            z: z.wrapping_add(by[2]),
        };
        // In the order in which the game numbers the sides of a block.
        [
            at([0, -1, 0]),
            at([0, 1, 0]),
            at([0, 0, -1]),
            at([0, 0, 1]),
            at([-1, 0, 0]),
            at([1, 0, 0]),
        ]
    }

    pub(crate) fn is_in_height(self) -> bool {
        usize::try_from(self.y.saturating_sub(BOTTOM)).is_ok_and(|above| above < HEIGHT)
    }
}

/// The kind of text, in the form of the game's files.
const STRING: u8 = 8;
const COMPOUND: u8 = 10;

/// Adds to the end of a packet.
pub(crate) trait Put {
    fn raw(&mut self, bytes: &[u8]);

    fn byte(&mut self, value: u8) {
        self.raw(&[value]);
    }

    fn flag(&mut self, value: bool) {
        self.byte(value.into());
    }

    fn short(&mut self, value: i16) {
        self.raw(&value.to_be_bytes());
    }

    fn int(&mut self, value: i32) {
        self.raw(&value.to_be_bytes());
    }

    fn long(&mut self, value: i64) {
        self.raw(&value.to_be_bytes());
    }

    fn float(&mut self, value: f32) {
        self.raw(&value.to_be_bytes());
    }

    fn double(&mut self, value: f64) {
        self.raw(&value.to_be_bytes());
    }

    /// A number that takes fewer bytes the smaller it is.
    fn var(&mut self, value: i32) {
        let mut rest = value.cast_unsigned();
        while rest > 0x7f {
            self.byte(rest.to_le_bytes()[0] | 0x80);
            rest >>= 7;
        }
        self.byte(rest.to_le_bytes()[0]);
    }

    /// How many of something follow.
    fn count(&mut self, count: usize) {
        // Nothing that is sent has two billion of anything.
        self.var(i32::try_from(count).unwrap_or(i32::MAX));
    }

    fn string(&mut self, text: &str) {
        self.count(text.len());
        self.raw(text.as_bytes());
    }

    fn place(&mut self, place: Place) {
        let [x, y, z] = [place.x, place.y, place.z].map(i64::from);
        self.long((x & 0x3ff_ffff) << 38 | (z & 0x3ff_ffff) << 12 | (y & 0xfff));
    }

    /// Words to be shown, as one plain piece.
    fn words(&mut self, text: &str) {
        self.byte(STRING);
        put_java(self, text);
    }

    /// Words that each game may have in its player's language.
    fn phrase(&mut self, phrase: &Phrase, style: Option<Style>) {
        self.byte(COMPOUND);
        put_phrase(self, phrase, style);
    }
}

fn put_phrase(bytes: &mut (impl Put + ?Sized), phrase: &Phrase, style: Option<Style>) {
    const LIST: u8 = 9;
    const FLAG: u8 = 1;
    const END: u8 = 0;
    let (key, value, with) = match phrase {
        Phrase::Plain(text) => ("text", text, &[][..]),
        Phrase::Own(name, with) => ("translate", name, &with[..]),
    };
    put_named(bytes, STRING, key);
    put_java(bytes, value);
    if let Some(style) = style {
        put_named(bytes, STRING, "color");
        put_java(bytes, style.color);
        if style.is_italic {
            put_named(bytes, FLAG, "italic");
            bytes.byte(1);
        }
    }
    if !with.is_empty() {
        put_named(bytes, LIST, "with");
        bytes.byte(COMPOUND);
        bytes.int(i32::try_from(with.len()).unwrap_or(i32::MAX));
        for part in with {
            put_phrase(bytes, part, None);
        }
    }
    bytes.byte(END);
}

/// What is written down in the form of the game's files: text by its name.
fn put_named(bytes: &mut (impl Put + ?Sized), kind: u8, name: &str) {
    bytes.byte(kind);
    put_java(bytes, name);
}

fn put_java(bytes: &mut (impl Put + ?Sized), text: &str) {
    let text = java_text(text);
    bytes.raw(&u16::try_from(text.len()).unwrap_or(u16::MAX).to_be_bytes());
    bytes.raw(&text);
}

impl Put for Vec<u8> {
    fn raw(&mut self, bytes: &[u8]) {
        self.extend_from_slice(bytes);
    }
}

/// Java writes what is beyond two bytes as two halves of three bytes each, and
/// never a zero.
fn java_text(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut last = 0;
    for unit in text.encode_utf16() {
        last = bytes.len();
        let [high, low] = unit.to_be_bytes();
        match unit {
            1..=0x7f => bytes.push(low),
            0 | 0x80..=0x7ff => bytes.extend([0xc0 | high << 2 | low >> 6, 0x80 | low & 0x3f]),
            _ => bytes.extend([
                0xe0 | high >> 4,
                0x80 | (high & 0xf) << 2 | low >> 6,
                0x80 | low & 0x3f,
            ]),
        }
    }
    if bytes.len() > usize::from(u16::MAX) {
        bytes.truncate(last.min(usize::from(u16::MAX) - 2));
    }
    bytes
}

/// Reads a packet from its beginning on.
#[derive(Debug)]
pub(crate) struct Take<'a>(pub(crate) &'a [u8]);

impl<'a> Take<'a> {
    pub(crate) fn raw(&mut self, count: usize) -> Result<&'a [u8], Malformed> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(Malformed)?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Malformed> {
        self.raw(N)?.try_into().map_err(|_| Malformed)
    }

    pub(crate) fn byte(&mut self) -> Result<u8, Malformed> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn flag(&mut self) -> Result<bool, Malformed> {
        Ok(self.byte()? != 0)
    }

    pub(crate) fn short(&mut self) -> Result<i16, Malformed> {
        self.array().map(i16::from_be_bytes)
    }

    pub(crate) fn int(&mut self) -> Result<i32, Malformed> {
        self.array().map(i32::from_be_bytes)
    }

    pub(crate) fn long(&mut self) -> Result<i64, Malformed> {
        self.array().map(i64::from_be_bytes)
    }

    /// A number that others may be told, so not one that is none.
    pub(crate) fn float(&mut self) -> Result<f32, Malformed> {
        let value = self.array().map(f32::from_be_bytes)?;
        value.is_finite().then_some(value).ok_or(Malformed)
    }

    pub(crate) fn double(&mut self) -> Result<f64, Malformed> {
        let value = self.array().map(f64::from_be_bytes)?;
        value.is_finite().then_some(value).ok_or(Malformed)
    }

    pub(crate) fn var(&mut self) -> Result<i32, Malformed> {
        let mut value = 0_u32;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            value |= u32::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value.cast_signed());
            }
        }
        Err(Malformed)
    }

    /// Text of at most so many letters, by Java's count.
    pub(crate) fn string(&mut self, most: usize) -> Result<&'a str, Malformed> {
        let length = usize::try_from(self.var()?).map_err(|_| Malformed)?;
        if length > most * 3 {
            return Err(Malformed);
        }
        let text = str::from_utf8(self.raw(length)?).map_err(|_| Malformed)?;
        (text.encode_utf16().count() <= most)
            .then_some(text)
            .ok_or(Malformed)
    }

    pub(crate) fn place(&mut self) -> Result<Place, Malformed> {
        let packed = self.long()?;
        // Moved up first, so that the sign comes down with it.
        let part = |up: u32, down: u32| i32::try_from(packed << up >> down).map_err(|_| Malformed);
        Ok(Place {
            x: part(0, 38)?,
            y: part(52, 52)?,
            z: part(26, 38)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_places_come_back_as_they_were() {
        for value in [0, 1, 127, 128, 300, i32::MAX, -1, i32::MIN] {
            let mut bytes = Vec::new();
            bytes.var(value);
            assert_eq!(Take(&bytes).var(), Ok(value));
        }
        for (x, y, z) in [(0, 0, 0), (-1, -64, -1), (29_999_999, 319, -30_000_000)] {
            let place = Place { x, y, z };
            let mut bytes = Vec::new();
            bytes.place(place);
            assert_eq!(Take(&bytes).place(), Ok(place));
        }
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        assert_eq!(Take(&[0xff; 9]).var(), Err(Malformed));
        assert_eq!(Take(&[5, b'a']).string(16), Err(Malformed));
        assert_eq!(Take(&[3, b'a', b'b', b'c']).string(2), Err(Malformed));
        assert_eq!(Take(&f64::NAN.to_be_bytes()).double(), Err(Malformed));
        assert_eq!(Take(&[0; 3]).float(), Err(Malformed));
    }

    #[test]
    fn words_are_written_as_java_reads_them() {
        let mut bytes = Vec::new();
        bytes.words("é\0😀");
        let expected = [
            8, 0, 10, 0xc3, 0xa9, 0xc0, 0x80, 0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x80,
        ];
        assert_eq!(bytes, expected);
    }
}
