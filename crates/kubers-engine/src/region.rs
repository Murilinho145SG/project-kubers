//! The files that the game keeps columns in, 32 by 32 to a file.
//!
//! A file begins with where in it each column is. A column that changed goes
//! where nothing is, and only once it is safely there does the beginning point
//! to it. So a computer that goes off at any moment leaves the old or the new.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use flate2::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::ZlibEncoder;

use crate::whole::write_whole;
use crate::world::ColumnAt;

/// Files are made of pieces this long.
const PIECE: usize = 4096;
/// Where each column is, and then when each was written.
const HEAD: usize = 2 * PIECE;
/// How many pieces a column may take. A longer one has a file of its own.
const MOST: usize = 255;
/// What the kind has in it when a column has a file of its own.
const ELSEWHERE: u8 = 0x80;
/// No column is anywhere near as long.
const LONGEST: u64 = 1 << 28;
const GZIP: u8 = 1;
const ZLIB: u8 = 2;
const PLAIN: u8 = 3;
const LOCKS: usize = 16;

/// Which file, in steps of 32 columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RegionAt {
    x: i32,
    z: i32,
}

impl RegionAt {
    pub(crate) fn of(column: ColumnAt) -> Self {
        Self {
            x: column.x >> 5,
            z: column.z >> 5,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Regions {
    folder: PathBuf,
    /// Nobody reads a file while it is being written. Several files share one.
    locks: [RwLock<()>; LOCKS],
}

/// A column's place in the list at the beginning of its file.
fn slot(at: ColumnAt) -> usize {
    usize::try_from((at.z & 31) << 5 | at.x & 31).unwrap_or_default()
}

/// The first piece of a column, and how many it has. None is there if it has
/// none.
fn pieces(head: &[u8], slot: usize) -> (usize, usize) {
    let entry = &head[slot * 4..slot * 4 + 4];
    let first = u32::from_be_bytes([0, entry[0], entry[1], entry[2]]);
    (first as usize, entry[3].into())
}

fn broken(what: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, what)
}

impl Regions {
    pub(crate) fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            locks: Default::default(),
        }
    }

    fn lock(&self, at: RegionAt) -> &RwLock<()> {
        let number = (at.x & 3) << 2 | at.z & 3;
        &self.locks[usize::try_from(number).unwrap_or_default()]
    }

    fn path(&self, at: RegionAt) -> PathBuf {
        self.folder.join(format!("r.{}.{}.mca", at.x, at.z))
    }

    /// Where a column goes that is too long for the file of its region.
    fn own_path(&self, at: ColumnAt) -> PathBuf {
        self.folder.join(format!("c.{}.{}.mcc", at.x, at.z))
    }

    /// What is kept of a column, if anything.
    pub(crate) fn read(&self, at: ColumnAt) -> io::Result<Option<Vec<u8>>> {
        let region = RegionAt::of(at);
        let _guard = self
            .lock(region)
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let mut file = match File::open(self.path(region)) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        read_column(&mut file, slot(at), &self.own_path(at))
    }

    /// Writes columns of one file, all of them or none.
    pub(crate) fn write(&self, at: RegionAt, columns: &[(ColumnAt, Vec<u8>)]) -> io::Result<()> {
        let _guard = self
            .lock(at)
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        fs::create_dir_all(&self.folder)?;
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        let mut file = options.open(self.path(at))?;
        let mut head = Vec::new();
        (&mut file).take(HEAD as u64).read_to_end(&mut head)?;
        head.resize(HEAD, 0);

        let mut is_used = vec![true; HEAD / PIECE];
        for slot in 0..PIECE / 4 {
            let (first, count) = pieces(&head, slot);
            if is_used.len() < first + count {
                is_used.resize(first + count, false);
            }
            is_used[first..first + count].fill(true);
        }
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| u32::try_from(now.as_secs()).unwrap_or(u32::MAX));
        // All of them first, so that one that cannot be written leaves all alone.
        let packed = columns.iter().map(|(at, bytes)| Ok((at, pack(bytes)?)));
        let packed: Vec<_> = packed.collect::<io::Result<_>>()?;
        let mut old = Vec::new();
        for (column, mut bytes) in packed {
            if bytes.len() > MOST * PIECE {
                write_whole(&self.own_path(*column), &bytes[5..])?;
                bytes = vec![0; PIECE];
                bytes[..5].copy_from_slice(&[0, 0, 0, 1, ELSEWHERE | ZLIB]);
            } else {
                bytes.resize(bytes.len().next_multiple_of(PIECE), 0);
                old.push(self.own_path(*column));
            }
            let count = bytes.len() / PIECE;
            let size = u8::try_from(count).map_err(|_| broken("a column is too large"))?;
            let first = find_free(&mut is_used, count);
            file.seek(SeekFrom::Start((first * PIECE) as u64))?;
            file.write_all(&bytes)?;
            let first = u32::try_from(first).ok().filter(|first| *first < 1 << 24);
            let first = first.ok_or_else(|| broken("the file is full"))?;
            let slot = slot(*column) * 4;
            head[slot..slot + 4].copy_from_slice(&(first << 8 | u32::from(size)).to_be_bytes());
            head[PIECE + slot..PIECE + slot + 4].copy_from_slice(&now.to_be_bytes());
        }
        file.sync_data()?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&head)?;
        file.sync_data()?;
        for path in old {
            // Hardly any column has one, and one that stays is passed over.
            drop(fs::remove_file(path));
        }
        Ok(())
    }
}

fn read_column(file: &mut File, slot: usize, own: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut head = Vec::new();
    file.take(PIECE as u64).read_to_end(&mut head)?;
    // The game makes files before it has anything to put in them.
    head.resize(PIECE, 0);
    let (first, count) = pieces(&head, slot);
    if count == 0 {
        return Ok(None);
    }
    file.seek(SeekFrom::Start((first * PIECE) as u64))?;
    let mut start = [0; 5];
    file.read_exact(&mut start)?;
    let [a, b, c, d, kind] = start;
    // The kind counts too.
    let length = u32::from_be_bytes([a, b, c, d]) as usize;
    if length == 0 || length + 4 > count * PIECE {
        return Err(broken("a column is longer than its place"));
    }
    let mut packed = vec![0; length - 1];
    file.read_exact(&mut packed)?;
    if kind & ELSEWHERE != 0 {
        packed = fs::read(own)?;
    }
    let mut bytes = Vec::new();
    match kind & !ELSEWHERE {
        GZIP => GzDecoder::new(&*packed)
            .take(LONGEST)
            .read_to_end(&mut bytes)?,
        ZLIB => ZlibDecoder::new(&*packed)
            .take(LONGEST)
            .read_to_end(&mut bytes)?,
        PLAIN => return Ok(Some(packed)),
        _ => return Err(broken("a column is packed in a way that is not known here")),
    };
    Ok(Some(bytes))
}

/// Packs a column the way it is in the file.
fn pack(bytes: &[u8]) -> io::Result<Vec<u8>> {
    if bytes.len() as u64 >= LONGEST {
        return Err(broken("a column is too large"));
    }
    let mut packer = ZlibEncoder::new(vec![0, 0, 0, 0, ZLIB], Compression::default());
    packer.write_all(bytes)?;
    let mut column = packer.finish()?;
    let length = u32::try_from(column.len() - 4).map_err(|_| broken("a column is too large"))?;
    column[..4].copy_from_slice(&length.to_be_bytes());
    Ok(column)
}

/// Finds so many pieces next to each other that nothing is in, and takes them.
fn find_free(is_used: &mut Vec<bool>, count: usize) -> usize {
    let mut first = 0;
    for (at, is_used) in is_used.iter().enumerate() {
        if *is_used {
            first = at + 1;
        } else if at + 1 - first == count {
            break;
        }
    }
    let end = first + count;
    if is_used.len() < end {
        is_used.resize(end, false);
    }
    is_used[first..end].fill(true);
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: ColumnAt = ColumnAt { x: -1, z: 33 };
    const THERE: ColumnAt = ColumnAt { x: -32, z: 63 };

    /// Bytes that do not get shorter by packing.
    fn noise(length: usize, seed: u32) -> Vec<u8> {
        let mut state = seed;
        let next = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state.to_be_bytes()[0]
        };
        std::iter::repeat_with(next).take(length).collect()
    }

    #[test]
    fn columns_come_back_however_often_they_are_written() {
        let folder = tempfile::tempdir().unwrap();
        let regions = Regions::new(folder.path().join("region"));
        assert_eq!(regions.read(HERE).unwrap(), None);
        let region = RegionAt::of(HERE);
        assert!(region == RegionAt::of(THERE) && regions.path(region).ends_with("r.-1.1.mca"));
        let other = noise(9000, 7);
        regions.write(region, &[(THERE, other.clone())]).unwrap();
        for length in [100, 20_000, 5000, 60_000, 1] {
            let bytes = noise(length, 1);
            regions.write(region, &[(HERE, bytes.clone())]).unwrap();
            assert_eq!(regions.read(HERE).unwrap(), Some(bytes));
            assert_eq!(regions.read(THERE).unwrap(), Some(other.clone()));
        }
        // What was given up is used again.
        let before = fs::metadata(regions.path(region)).unwrap().len();
        for _ in 0..20 {
            regions.write(region, &[(HERE, noise(5000, 2))]).unwrap();
        }
        assert_eq!(fs::metadata(regions.path(region)).unwrap().len(), before);
    }

    #[test]
    fn what_was_there_is_not_touched_before_the_new_is_safe() {
        let folder = tempfile::tempdir().unwrap();
        let regions = Regions::new(folder.path().to_owned());
        let region = RegionAt::of(HERE);
        regions.write(region, &[(HERE, noise(5000, 1))]).unwrap();
        let path = regions.path(region);
        let old_head = fs::read(&path).unwrap()[..HEAD].to_vec();
        regions.write(region, &[(HERE, noise(5000, 2))]).unwrap();
        // As if the computer had gone off before the last step.
        let mut file = fs::read(&path).unwrap();
        file[..HEAD].copy_from_slice(&old_head);
        fs::write(&path, file).unwrap();
        assert_eq!(regions.read(HERE).unwrap(), Some(noise(5000, 1)));
    }

    #[test]
    fn a_column_that_is_too_large_has_a_file_of_its_own() {
        let folder = tempfile::tempdir().unwrap();
        let regions = Regions::new(folder.path().to_owned());
        let region = RegionAt::of(HERE);
        let own = folder.path().join("c.-1.33.mcc");
        for (length, is_alone) in [(10, false), (2 << 20, true), (3 << 20, true), (10, false)] {
            let both = [(HERE, noise(length, 2)), (THERE, noise(20, 1))];
            regions.write(region, &both).unwrap();
            assert_eq!(regions.read(HERE).unwrap(), Some(noise(length, 2)));
            assert_eq!(regions.read(THERE).unwrap(), Some(noise(20, 1)));
            assert_eq!(own.exists(), is_alone);
        }
    }
}
