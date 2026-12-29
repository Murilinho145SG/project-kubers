//! The world's main file, `level.dat`. The game's own server makes it, so a world
//! that only this one had open has none.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::nbt::{Compound, Tag};
use crate::store::StoreError;
use crate::whole::write_whole;

const LEVEL: &str = "level.dat";
/// Where the time is in a world without that file.
const TIME: &str = "kubers/ticks";

#[derive(Debug)]
pub(crate) struct Level {
    /// The world's.
    folder: PathBuf,
}

impl Level {
    pub(crate) fn new(folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
        }
    }

    /// Where players appear, from above.
    pub(crate) fn spawn(&self) -> Result<(i32, i32), StoreError> {
        let level = self.read()?;
        Ok(level.as_ref().and_then(spawn).unwrap_or_default())
    }

    /// How many ticks the world has gone through.
    pub(crate) fn time(&self) -> Result<u64, StoreError> {
        let level = self.read()?;
        let time = level.as_ref().and_then(|level| {
            let data = level.get("Data")?.as_compound()?;
            u64::try_from(data.get("Time")?.as_long()?).ok()
        });
        let own = fs::read_to_string(self.folder.join(TIME));
        let own = own.ok().and_then(|text| text.trim().parse().ok());
        // Whichever server had it open last. Mods count on it to go on.
        Ok(time.max(own).unwrap_or_default())
    }

    pub(crate) fn write_time(&self, time: u64) -> io::Result<()> {
        // The world's main file is for the game's own server to make.
        let level = self.read().map_err(io::Error::other)?;
        if let Some(mut level) = level {
            let data = level.get("Data").and_then(Tag::as_compound);
            if let Some(mut data) = data.cloned() {
                data.set("Time", Tag::long(time.cast_signed()));
                level.set("Data", Tag::Compound(data));
                let mut bytes = GzEncoder::new(Vec::new(), Compression::default());
                bytes.write_all(&level.write_file())?;
                return write_whole(&self.folder.join(LEVEL), &bytes.finish()?);
            }
        }
        let own = self.folder.join(TIME);
        fs::create_dir_all(own.parent().unwrap_or(&self.folder))?;
        write_whole(&own, time.to_string().as_bytes())
    }

    /// The world's main file, if there is one.
    fn read(&self) -> Result<Option<Compound>, StoreError> {
        let path = self.folder.join(LEVEL);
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
        let level = Level::new(folder.path());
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
        let file = level.read().unwrap().unwrap();
        let data = file.get("Data").and_then(Tag::as_compound).unwrap();
        assert_eq!(data.get("LevelName"), Some(&Tag::name("Ours")));
    }
}
