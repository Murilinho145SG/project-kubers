//! The mods that a server tells players of.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::PathBuf;

use kubers_protocol::{About, FileName, Files, ModFile, Origin};
use sha1::{Digest, Sha1};

use crate::{Server, ServerError};

/// The mods as they were when the server opened, which are the ones that the
/// game has loaded.
#[derive(Debug)]
pub(crate) struct Offer {
    about: About,
    /// The files that the server hands out itself, by their checksum.
    own: HashMap<String, PathBuf>,
}

impl Offer {
    pub(crate) fn of(server: &Server) -> Result<Self, ServerError> {
        let folder = server.mods();
        let failed = || ServerError::file(&folder);
        let mut mods = Vec::new();
        let mut own = HashMap::new();
        for entry in fs::read_dir(&folder).map_err(failed())? {
            let path = entry.map_err(failed())?.path();
            let kind = path.extension().and_then(|kind| kind.to_str());
            let origin = match kind {
                Some("jar") => Origin::Site,
                Some("krs") => Origin::Server,
                _ => continue,
            };
            let name = path.file_name().and_then(|name| name.to_str());
            let Some(name) = name.and_then(FileName::new).filter(|_| path.is_file()) else {
                continue;
            };
            let (sha1, size) = weigh(&path).map_err(ServerError::file(&path))?;
            if origin == Origin::Server {
                own.insert(sha1.clone(), path);
            }
            mods.push(ModFile {
                name,
                sha1,
                size,
                origin,
            });
        }
        mods.sort_by(|one, other| one.name.as_str().cmp(other.name.as_str()));
        let about = About {
            name: server.settings.name.clone(),
            minecraft: server.settings.minecraft.clone(),
            mods,
        };
        Ok(Self { about, own })
    }
}

fn weigh(path: &PathBuf) -> io::Result<(String, u64)> {
    let mut sum = Sha1::new();
    let size = io::copy(&mut File::open(path)?, &mut sum)?;
    Ok((format!("{:x}", sum.finalize()), size))
}

impl Files for Offer {
    fn about(&self) -> About {
        self.about.clone()
    }

    fn open(&self, sha1: &str) -> io::Result<Option<(u64, Box<dyn Read + '_>)>> {
        let Some(path) = self.own.get(sha1) else {
            return Ok(None);
        };
        let file = File::open(path)?;
        Ok(Some((file.metadata()?.len(), Box::new(file))))
    }
}
