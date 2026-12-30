//! The trees of named values that the game keeps its files in.
//!
//! Whatever the engine has no use for is kept byte for byte, so that a file
//! which is written back loses nothing.

use crate::bytes::{Malformed, Put, Take};

const END: u8 = 0;
const BYTE: u8 = 1;
const INT: u8 = 3;
const STRING: u8 = 8;
const LIST: u8 = 9;
const COMPOUND: u8 = 10;
const INTS: u8 = 11;
const LONG: u8 = 4;
const SHORT: u8 = 2;
const FLOAT: u8 = 5;
const DOUBLE: u8 = 6;
const BYTES: u8 = 7;
const LONGS: u8 = 12;
/// How deep trees may go, which is the game's own limit.
const DEEPEST: usize = 512;

/// One value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tag {
    /// A number, text or a row of numbers, by its kind and as it is written.
    Leaf(u8, Box<[u8]>),
    /// Values of one kind.
    List(u8, Vec<Tag>),
    Compound(Compound),
}

/// Values by their names, in the order of the file.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Compound(Vec<(Box<[u8]>, Tag)>);

impl Tag {
    pub(crate) fn byte(value: u8) -> Self {
        Self::Leaf(BYTE, [value].into())
    }

    pub(crate) fn int(value: i32) -> Self {
        Self::Leaf(INT, value.to_be_bytes().into())
    }

    pub(crate) fn long(value: i64) -> Self {
        Self::Leaf(LONG, value.to_be_bytes().into())
    }

    pub(crate) fn short(value: i16) -> Self {
        Self::Leaf(SHORT, value.to_be_bytes().into())
    }

    /// The number that something in the world is known by.
    pub(crate) fn uuid(uuid: u128) -> Self {
        let bytes = uuid.to_be_bytes();
        let (parts, _) = bytes.as_chunks();
        let parts: Vec<_> = parts.iter().copied().map(i32::from_be_bytes).collect();
        Self::ints(&parts)
    }

    pub(crate) fn bytes(values: &[u8]) -> Self {
        let mut bytes = Vec::with_capacity(4 + values.len());
        bytes.int(i32::try_from(values.len()).unwrap_or(i32::MAX));
        bytes.raw(values);
        Self::Leaf(BYTES, bytes.into())
    }

    pub(crate) fn ints(values: &[i32]) -> Self {
        let mut bytes = Vec::with_capacity(4 + values.len() * 4);
        bytes.int(i32::try_from(values.len()).unwrap_or(i32::MAX));
        for &value in values {
            bytes.int(value);
        }
        Self::Leaf(INTS, bytes.into())
    }

    pub(crate) fn float(value: f32) -> Self {
        Self::Leaf(FLOAT, value.to_be_bytes().into())
    }

    pub(crate) fn floats(values: &[f32]) -> Self {
        let leaf = |value: &f32| Self::Leaf(FLOAT, value.to_be_bytes().into());
        Self::List(FLOAT, values.iter().map(leaf).collect())
    }

    pub(crate) fn doubles(values: &[f64]) -> Self {
        let leaf = |value: &f64| Self::Leaf(DOUBLE, value.to_be_bytes().into());
        Self::List(DOUBLE, values.iter().map(leaf).collect())
    }

    /// Values as one list, which may only have those of one kind.
    pub(crate) fn list(values: Vec<Self>) -> Option<Self> {
        let kind = values.first().map_or(END, Self::kind);
        let is_one = values.iter().all(|value| value.kind() == kind);
        is_one.then_some(Self::List(kind, values))
    }

    /// Text without anything that Java writes in its own way, as names are.
    pub(crate) fn name(text: &str) -> Self {
        let length = u16::try_from(text.len()).unwrap_or(u16::MAX);
        let mut bytes = length.to_be_bytes().to_vec();
        bytes.extend_from_slice(&text.as_bytes()[..length.into()]);
        Self::Leaf(STRING, bytes.into())
    }

    pub(crate) fn longs(values: &[i64]) -> Self {
        let mut bytes = Vec::with_capacity(4 + values.len() * 8);
        bytes.int(i32::try_from(values.len()).unwrap_or(i32::MAX));
        for &value in values {
            bytes.long(value);
        }
        Self::Leaf(LONGS, bytes.into())
    }

    pub(crate) fn names(names: &[&str]) -> Self {
        Self::List(STRING, names.iter().map(|name| Self::name(name)).collect())
    }

    pub(crate) fn compounds(values: Vec<Compound>) -> Self {
        Self::List(COMPOUND, values.into_iter().map(Self::Compound).collect())
    }

    pub(crate) fn as_int(&self) -> Option<i32> {
        match self {
            Self::Leaf(INT, bytes) => Some(i32::from_be_bytes(bytes.as_ref().try_into().ok()?)),
            // The game writes some whole numbers as small as they fit.
            Self::Leaf(BYTE, bytes) => bytes.first().map(|&byte| byte.cast_signed().into()),
            Self::Leaf(SHORT, bytes) => Some(i16::from_be_bytes(bytes[..].try_into().ok()?).into()),
            _ => None,
        }
    }

    pub(crate) fn as_uuid(&self) -> Option<u128> {
        match self {
            Self::Leaf(INTS, bytes) => {
                let bytes = bytes.get(4..)?.try_into().ok()?;
                Some(u128::from_be_bytes(bytes))
            }
            _ => None,
        }
    }

    pub(crate) fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Leaf(BYTES, bytes) => bytes.get(4..),
            _ => None,
        }
    }

    fn as_double(&self) -> Option<f64> {
        match self {
            Self::Leaf(DOUBLE, bytes) => Some(f64::from_be_bytes(bytes[..].try_into().ok()?)),
            Self::Leaf(FLOAT, bytes) => Some(f32::from_be_bytes(bytes[..].try_into().ok()?).into()),
            _ => None,
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "it is written as short as that"
    )]
    pub(crate) fn as_float(&self) -> Option<f32> {
        self.as_double().map(|value| value as f32)
    }

    /// So many numbers with a point, each of which is one.
    pub(crate) fn as_doubles<const N: usize>(&self) -> Option<[f64; N]> {
        let values: Option<Vec<_>> = self.as_list()?.iter().map(Self::as_double).collect();
        let values: [f64; N] = values?.try_into().ok()?;
        values
            .iter()
            .all(|value| value.is_finite())
            .then_some(values)
    }

    pub(crate) fn as_long(&self) -> Option<i64> {
        match self {
            Self::Leaf(LONG, bytes) => Some(i64::from_be_bytes(bytes[..].try_into().ok()?)),
            _ => None,
        }
    }

    pub(crate) fn as_text(&self) -> Option<&str> {
        match self {
            Self::Leaf(STRING, bytes) => str::from_utf8(bytes.get(2..)?).ok(),
            _ => None,
        }
    }

    pub(crate) fn as_ints(&self) -> Option<Vec<i32>> {
        let Self::Leaf(INTS, bytes) = self else {
            return None;
        };
        let (values, _) = bytes.get(4..)?.as_chunks();
        Some(values.iter().copied().map(i32::from_be_bytes).collect())
    }

    pub(crate) fn as_longs(&self) -> Option<Vec<i64>> {
        let Self::Leaf(LONGS, bytes) = self else {
            return None;
        };
        let (values, _) = bytes.get(4..)?.as_chunks();
        Some(values.iter().copied().map(i64::from_be_bytes).collect())
    }

    pub(crate) fn as_compound(&self) -> Option<&Compound> {
        match self {
            Self::Compound(compound) => Some(compound),
            _ => None,
        }
    }

    pub(crate) fn as_list(&self) -> Option<&[Self]> {
        match self {
            Self::List(_, values) => Some(values),
            _ => None,
        }
    }

    fn kind(&self) -> u8 {
        match self {
            Self::Leaf(kind, _) => *kind,
            Self::List(..) => LIST,
            Self::Compound(_) => COMPOUND,
        }
    }

    /// Reads a value from a packet, where it says its kind and has no name.
    pub(crate) fn take(from: &mut Take<'_>) -> Result<Self, Malformed> {
        /// Files have it inside of other things, and may not go too deep then.
        const DEPTH: usize = 32;
        let kind = from.byte()?;
        Self::read(kind, from, DEPTH)
    }

    /// Writes it as [`Tag::take`] reads it.
    pub(crate) fn put(&self, to: &mut Vec<u8>) {
        to.byte(self.kind());
        self.write(to);
    }

    fn read(kind: u8, from: &mut Take<'_>, depth: usize) -> Result<Self, Malformed> {
        if depth > DEEPEST {
            return Err(Malformed);
        }
        let start = from.0;
        let mut leaf = |length: usize| Ok(Self::Leaf(kind, from.raw(length)?.into()));
        match kind {
            BYTE => leaf(1),
            SHORT => leaf(2),
            INT | FLOAT => leaf(4),
            LONG | DOUBLE => leaf(8),
            BYTES => leaf(row(start, 1)?),
            STRING => {
                let (length, _) = start.split_first_chunk().ok_or(Malformed)?;
                leaf(2 + usize::from(u16::from_be_bytes(*length)))
            }
            INTS => leaf(row(start, 4)?),
            LONGS => leaf(row(start, 8)?),
            LIST => {
                let kind = from.byte()?;
                let count = from.int()?;
                let mut values = Vec::new();
                for _ in 0..count {
                    values.push(Self::read(kind, from, depth + 1)?);
                }
                Ok(Self::List(kind, values))
            }
            COMPOUND => Compound::read(from, depth + 1).map(Self::Compound),
            _ => Err(Malformed),
        }
    }

    fn write(&self, to: &mut Vec<u8>) {
        match self {
            Self::Leaf(_, bytes) => to.raw(bytes),
            Self::List(kind, values) => {
                to.byte(*kind);
                to.int(i32::try_from(values.len()).unwrap_or(i32::MAX));
                for value in values {
                    value.write(to);
                }
            }
            Self::Compound(compound) => compound.write(to),
        }
    }
}

impl Compound {
    /// Reads a whole file.
    pub(crate) fn read_file(bytes: &[u8]) -> Result<Self, Malformed> {
        let mut from = Take(bytes);
        if from.byte()? != COMPOUND {
            return Err(Malformed);
        }
        name(&mut from)?;
        Self::read(&mut from, 0)
    }

    /// Writes a whole file.
    pub(crate) fn write_file(&self) -> Vec<u8> {
        // It has a name too, which is always empty.
        let mut bytes = vec![COMPOUND, 0, 0];
        self.write(&mut bytes);
        bytes
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Tag> {
        let mut values = self.0.iter();
        values
            .find(|(a_name, _)| a_name.as_ref() == name.as_bytes())
            .map(|(_, value)| value)
    }

    pub(crate) fn set(&mut self, name: &str, value: Tag) {
        let mut values = self.0.iter_mut();
        match values.find(|(a_name, _)| a_name.as_ref() == name.as_bytes()) {
            Some((_, old)) => *old = value,
            None => self.0.push((name.as_bytes().into(), value)),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn remove(&mut self, name: &str) {
        self.0
            .retain(|(a_name, _)| a_name.as_ref() != name.as_bytes());
    }

    /// All names that are text, with their values.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &Tag)> {
        let values = self.0.iter();
        values.filter_map(|(name, value)| Some((str::from_utf8(name).ok()?, value)))
    }

    fn read(from: &mut Take<'_>, depth: usize) -> Result<Self, Malformed> {
        let mut values = Vec::new();
        loop {
            let kind = from.byte()?;
            if kind == END {
                return Ok(Self(values));
            }
            let name = name(from)?.into();
            values.push((name, Tag::read(kind, from, depth)?));
        }
    }

    fn write(&self, to: &mut Vec<u8>) {
        for (name, value) in &self.0 {
            to.byte(value.kind());
            to.raw(&u16::try_from(name.len()).unwrap_or(u16::MAX).to_be_bytes());
            to.raw(name);
            value.write(to);
        }
        to.byte(END);
    }
}

/// The length of what begins with how many of something there are.
fn row(start: &[u8], size: usize) -> Result<usize, Malformed> {
    let count = usize::try_from(Take(start).int()?).map_err(|_| Malformed)?;
    count.checked_mul(size).ok_or(Malformed).map(|all| all + 4)
}

fn name<'a>(from: &mut Take<'a>) -> Result<&'a [u8], Malformed> {
    let [high, low] = [from.byte()?, from.byte()?];
    from.raw(u16::from_be_bytes([high, low]).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nobody_asked_about_is_written_back_as_it_was() {
        let mut file = vec![COMPOUND, 0, 0];
        // A double, a list of texts, an empty list and rows of all kinds.
        file.extend(b"\x06\0\x01d\x7f\xf8\0\0\0\0\0\x01");
        file.extend(b"\x09\0\x01l\x08\0\0\0\x02\0\x01a\0\x02\xc0\x80");
        file.extend(b"\x09\0\x01e\0\0\0\0\0");
        file.extend(b"\x07\0\x01b\0\0\0\x02\x01\x02");
        file.extend(b"\x0b\0\x01i\0\0\0\x01\xff\xff\xff\xfe");
        file.extend(b"\x0a\0\x01c\x01\0\x01x\x05\0");
        file.push(END);
        let read = Compound::read_file(&file).unwrap();
        assert_eq!(read.write_file(), file);
        assert_eq!(read.get("i").unwrap().as_ints().unwrap(), [-2]);
        let inner = read.get("c").unwrap().as_compound().unwrap();
        assert_eq!(inner.get("x").unwrap().as_int(), Some(5));
    }

    #[test]
    fn broken_files_are_refused() {
        // Lists in lists without end, and rows longer than the file.
        let mut deep = vec![COMPOUND, 0, 0, LIST, 0, 0];
        deep.extend([LIST, 0, 0, 0, 1].repeat(100_000));
        assert!(Compound::read_file(&deep).is_err());
        let long = b"\x0a\0\0\x0c\0\0\x7f\xff\xff\xff";
        assert!(Compound::read_file(long).is_err());
        let endless = b"\x0a\0\0\x09\0\0\0\x7f\xff\xff\xff";
        assert!(Compound::read_file(endless).is_err());
        assert!(Compound::read_file(&[]).is_err());
    }
}
