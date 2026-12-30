//! The world's main file, `level.dat`. The game's own server makes it, so a world
//! that only this one had open has none.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::clock::Clock;
use crate::nbt::{Compound, Tag};
use crate::store::StoreError;
use crate::whole::write_whole;

const LEVEL: &str = "level.dat";
/// Where the sun and the moon are, and in it the one of the only dimension there is.
const CLOCKS: &str = "data/minecraft/world_clocks.dat";
const SKY: &str = "minecraft:overworld";
const TICKS: &str = "total_ticks";
/// Where the time is in a world without that file.
const TIME: &str = "kubers/ticks";

#[derive(Debug)]
pub(crate) struct Level {
    /// The world's.
    folder: PathBuf,
    /// The version of the game's files.
    version: i32,
}

impl Level {
    pub(crate) fn new(folder: &Path, version: i32) -> Self {
        Self {
            folder: folder.to_owned(),
            version,
        }
    }

    /// Where players appear, from above.
    pub(crate) fn spawn(&self) -> Result<(i32, i32), StoreError> {
        let level = self.read(LEVEL)?;
        Ok(level.as_ref().and_then(spawn).unwrap_or_default())
    }

    /// How many ticks the world has gone through, and those since the first morning
    /// by its sun.
    pub(crate) fn times(&self) -> Result<[u64; 2], StoreError> {
        /// When a new world begins.
        const NOON: u64 = 6000;
        let now = self.time()?;
        let clocks = self.read(CLOCKS)?;
        let sky = clocks.as_ref().and_then(|clocks| {
            let clock = clocks.get("data")?.as_compound()?.get(SKY)?;
            u64::try_from(clock.as_compound()?.get(TICKS)?.as_long()?).ok()
        });
        Ok([now, sky.unwrap_or(now + NOON)])
    }

    fn time(&self) -> Result<u64, StoreError> {
        let level = self.read(LEVEL)?;
        let time = level.as_ref().and_then(|level| {
            let data = level.get("Data")?.as_compound()?;
            u64::try_from(data.get("Time")?.as_long()?).ok()
        });
        let own = fs::read_to_string(self.folder.join(TIME));
        let own = own.ok().and_then(|text| text.trim().parse().ok());
        // Whichever server had it open last. Mods count on it to go on.
        Ok(time.max(own).unwrap_or_default())
    }

    pub(crate) fn write_times(&self, clock: &Clock) -> io::Result<()> {
        self.write_time(clock.now())?;
        let clocks = self.read(CLOCKS).map_err(io::Error::other)?;
        let mut clocks = clocks.unwrap_or_default();
        // What else is there, such as the clock of the End, stays.
        let part = |of: &Compound, name| of.get(name).and_then(Tag::as_compound).cloned();
        let mut data = part(&clocks, "data").unwrap_or_default();
        let mut sky = part(&data, SKY).unwrap_or_default();
        sky.set(TICKS, Tag::long(clock.sky().cast_signed()));
        data.set(SKY, Tag::Compound(sky));
        clocks.set("data", Tag::Compound(data));
        clocks.set("DataVersion", Tag::int(self.version));
        self.write(CLOCKS, &clocks)
    }

    fn write_time(&self, time: u64) -> io::Result<()> {
        // The world's main file is for the game's own server to make.
        let level = self.read(LEVEL).map_err(io::Error::other)?;
        if let Some(mut level) = level {
            let data = level.get("Data").and_then(Tag::as_compound);
            if let Some(mut data) = data.cloned() {
                data.set("Time", Tag::long(time.cast_signed()));
                level.set("Data", Tag::Compound(data));
                return self.write(LEVEL, &level);
            }
        }
        let own = self.folder.join(TIME);
        fs::create_dir_all(own.parent().unwrap_or(&self.folder))?;
        write_whole(&own, time.to_string().as_bytes())
    }

    fn write(&self, name: &str, file: &Compound) -> io::Result<()> {
        let path = self.folder.join(name);
        fs::create_dir_all(path.parent().unwrap_or(&self.folder))?;
        let mut bytes = GzEncoder::new(Vec::new(), Compression::default());
        bytes.write_all(&file.write_file())?;
        write_whole(&path, &bytes.finish()?)
    }

    /// One of the world's files, if there is one of that name.
    fn read(&self, name: &str) -> Result<Option<Compound>, StoreError> {
        let path = self.folder.join(name);
        let failed = |source| StoreError::File {
            path: path.clone(),
            source,
        };
        let file = match File::open(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            file => file.map_err(failed)?,
        };
        let mut bytes = Vec::new();
        GzDecoder::new(file)
            .read_to_end(&mut bytes)
            .map_err(failed)?;
        let level = Compound::read_file(&bytes);
        level.map(Some).map_err(|_| StoreError::Malformed(path))
    }
}

fn spawn(level: &Compound) -> Option<(i32, i32)> {
    let data = level.get("Data")?.as_compound()?;
    let spawn = data.get("spawn")?.as_compound()?;
    match spawn.get("pos")?.as_ints()?[..] {
        [x, _, z] => Some((x, z)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_goes_on_whichever_server_had_the_world() {
        let folder = tempfile::tempdir().unwrap();
        let level = Level::new(folder.path(), 9);
        assert_eq!(level.time().unwrap(), 0);
        level.write_time(70).unwrap();
        assert_eq!(level.time().unwrap(), 70);

        // The game's own server has made its file since, and gone further.
        let mut data = Compound::default();
        data.set("Time", Tag::long(100));
        data.set("LevelName", Tag::name("Ours"));
        let mut file = Compound::default();
        file.set("Data", Tag::Compound(data));
        let mut bytes = GzEncoder::new(Vec::new(), Compression::default());
        bytes.write_all(&file.write_file()).unwrap();
        fs::write(folder.path().join(LEVEL), bytes.finish().unwrap()).unwrap();
        assert_eq!(level.time().unwrap(), 100);
        level.write_time(130).unwrap();
        assert_eq!(level.time().unwrap(), 130);
        let file = level.read(LEVEL).unwrap().unwrap();
        let data = file.get("Data").and_then(Tag::as_compound).unwrap();
        assert_eq!(data.get("LevelName"), Some(&Tag::name("Ours")));
    }

    #[test]
    fn the_time_of_day_goes_on_too_and_other_clocks_stay() {
        let folder = tempfile::tempdir().unwrap();
        let level = Level::new(folder.path(), 9);
        assert_eq!(level.times().unwrap(), [0, 6000]);
        let mut clocks = Compound::default();
        let mut data = Compound::default();
        data.set("minecraft:the_end", Tag::long(3));
        clocks.set("data", Tag::Compound(data));
        level.write(CLOCKS, &clocks).unwrap();
        level.write_times(&Clock::new([70, 18_000])).unwrap();
        assert_eq!(level.times().unwrap(), [70, 18_000]);
        let clocks = level.read(CLOCKS).unwrap().unwrap();
        let data = clocks.get("data").and_then(Tag::as_compound).unwrap();
        assert_eq!(data.get("minecraft:the_end"), Some(&Tag::long(3)));
    }
}
