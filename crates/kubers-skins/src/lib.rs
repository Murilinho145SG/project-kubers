//! The skins that a player collects, which account wears which, and having
//! the game show it.
//!
//! Only the player sees it: other players' games ask Mojang, which knows
//! nothing of offline accounts.

mod dress;
mod picture;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_files::write_whole;
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use thiserror::Error;

pub use picture::SIZE;

const LIST: &str = "skins.json";

/// A skin could not be used.
#[derive(Debug, Error)]
pub enum SkinError {
    /// The picture is not one.
    #[error("a skin is a PNG picture of 64 by 64 pixels, or 64 by 32")]
    NoSkin,
    /// It is not in the collection.
    #[error("there is no such skin")]
    Gone,
    /// A file cannot be read or written.
    #[error("cannot use {}: {source}", path.display())]
    File {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

/// A skin in the collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skin {
    /// What it is known by: a checksum of the picture.
    pub id: String,
    /// The name that the player gave it.
    pub name: String,
    /// Whether its arms are three pixels wide, not four.
    pub is_slim: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Saved {
    skins: Vec<Skin>,
    /// What accounts wear, by their UUIDs.
    worn: BTreeMap<String, String>,
}

/// The player's skins, in a folder of their own.
#[derive(Debug)]
pub struct Skins {
    folder: PathBuf,
    saved: Saved,
}

impl Skins {
    /// Reads the collection, which is empty before the folder is there.
    ///
    /// # Errors
    ///
    /// Fails when it is there but cannot be read.
    pub fn open(folder: &Path) -> Result<Self, SkinError> {
        let path = folder.join(LIST);
        let saved = match fs::read(&path) {
            Ok(bytes) => {
                serde_json::from_slice(&bytes).map_err(|error| failed(&path)(error.into()))?
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Saved::default(),
            Err(error) => return Err(failed(&path)(error)),
        };
        Ok(Self {
            folder: folder.to_owned(),
            saved,
        })
    }

    /// All of them, the newest first.
    pub fn all(&self) -> impl Iterator<Item = &Skin> {
        self.saved.skins.iter().rev()
    }

    /// The colors of a skin, four bytes for each pixel, from the top left.
    ///
    /// # Errors
    ///
    /// Fails when its file cannot be read.
    pub fn pixels(&self, id: &str) -> Result<Vec<u8>, SkinError> {
        let picture = picture::read(&self.png(id)?).ok_or(SkinError::NoSkin)?;
        Ok(picture.image.into_raw())
    }

    /// Adds a picture. One that is there already keeps its name.
    ///
    /// # Errors
    ///
    /// Fails when it is no skin, or a file cannot be written.
    pub fn add(&mut self, name: &str, png: &[u8]) -> Result<Skin, SkinError> {
        let picture = picture::read(png).ok_or(SkinError::NoSkin)?;
        let id = format!("{:x}", Sha1::digest(picture.image.as_raw()));
        if let Some(known) = self.find(&id) {
            return Ok(known.clone());
        }
        let bytes = picture::write(&picture.image).map_err(|_| SkinError::NoSkin)?;
        let path = self.path(&id);
        write_whole(&path, &bytes).map_err(failed(&path))?;
        let skin = Skin {
            id,
            name: name.to_owned(),
            is_slim: picture.is_slim,
        };
        self.saved.skins.push(skin.clone());
        self.save()?;
        Ok(skin)
    }

    /// Changes the name of a skin and how wide its arms are.
    ///
    /// # Errors
    ///
    /// Fails when it is not there, or the file cannot be written.
    pub fn change(&mut self, id: &str, name: &str, is_slim: bool) -> Result<(), SkinError> {
        let mut skins = self.saved.skins.iter_mut();
        let skin = skins.find(|skin| skin.id == id).ok_or(SkinError::Gone)?;
        name.clone_into(&mut skin.name);
        skin.is_slim = is_slim;
        self.save()
    }

    /// Removes a skin. Whoever wore it goes without.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be written or removed.
    pub fn remove(&mut self, id: &str) -> Result<(), SkinError> {
        let path = self.find(id).map(|skin| self.path(&skin.id));
        let path = path.ok_or(SkinError::Gone)?;
        self.saved.skins.retain(|skin| skin.id != id);
        self.saved.worn.retain(|_, worn| worn != id);
        self.save()?;
        fs::remove_file(&path).map_err(failed(&path))
    }

    /// The skin that an account wears.
    #[must_use]
    pub fn worn(&self, account: &str) -> Option<&Skin> {
        self.find(self.saved.worn.get(account)?)
    }

    /// Has an account wear a skin, or none.
    ///
    /// # Errors
    ///
    /// Fails when it is not there, or the file cannot be written.
    pub fn wear(&mut self, account: &str, id: Option<&str>) -> Result<(), SkinError> {
        match id {
            Some(id) => {
                let id = self.find(id).ok_or(SkinError::Gone)?.id.clone();
                self.saved.worn.insert(account.to_owned(), id);
            }
            None => {
                self.saved.worn.remove(account);
            }
        }
        self.save()
    }

    /// Has the game show what an account wears, given the folder with the
    /// game's assets. Gives what Java is to be told, which is nothing for an
    /// account without a skin. Before Minecraft 1.20.2 the game does not
    /// change.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be written.
    pub fn dress(&self, account: &str, assets: &Path) -> Result<Vec<OsString>, SkinError> {
        let Some(skin) = self.worn(account) else {
            return Ok(Vec::new());
        };
        let png = self.png(&skin.id)?;
        let agent = self.folder.join("agent");
        dress::dress(&agent, assets, account, (&skin.id, &png), skin.is_slim)
    }

    fn find(&self, id: &str) -> Option<&Skin> {
        self.saved.skins.iter().find(|skin| skin.id == id)
    }

    fn png(&self, id: &str) -> Result<Vec<u8>, SkinError> {
        let path = self.path(id);
        fs::read(&path).map_err(failed(&path))
    }

    fn path(&self, id: &str) -> PathBuf {
        self.folder.join(format!("{id}.png"))
    }

    fn save(&self) -> Result<(), SkinError> {
        let path = self.folder.join(LIST);
        let bytes = serde_json::to_vec_pretty(&self.saved).map_err(io::Error::from);
        bytes
            .and_then(|bytes| write_whole(&path, &bytes))
            .map_err(failed(&path))
    }
}

fn failed(path: &Path) -> impl FnOnce(io::Error) -> SkinError {
    let path = path.to_owned();
    move |source| SkinError::File { path, source }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    fn png(red: u8) -> Vec<u8> {
        picture::write(&RgbaImage::from_pixel(64, 64, Rgba([red, 0, 0, 255]))).unwrap()
    }

    #[test]
    fn skins_are_kept_worn_and_removed() {
        let folder = tempfile::tempdir().unwrap();
        let mut skins = Skins::open(folder.path()).unwrap();
        let one = skins.add("One", &png(1)).unwrap();
        let two = skins.add("Two", &png(2)).unwrap();
        // The same picture again changes nothing.
        assert_eq!(skins.add("Again", &png(1)).unwrap(), one);
        skins.wear("me", Some(&one.id)).unwrap();
        skins.wear("you", Some(&two.id)).unwrap();
        skins.change(&two.id, "Second", true).unwrap();

        let mut skins = Skins::open(folder.path()).unwrap();
        let names: Vec<_> = skins.all().map(|skin| skin.name.as_str()).collect();
        assert_eq!(names, ["Second", "One"]);
        assert!(skins.worn("you").unwrap().is_slim);
        assert_eq!(skins.pixels(&one.id).unwrap()[..4], [1, 0, 0, 255]);

        skins.remove(&two.id).unwrap();
        assert!(skins.worn("you").is_none() && skins.worn("me").is_some());
        assert!(skins.pixels(&two.id).is_err());
        skins.wear("me", None).unwrap();
        assert!(skins.worn("me").is_none());
        assert!(matches!(skins.wear("me", Some("..")), Err(SkinError::Gone)));
        assert!(matches!(skins.add("No", b"no"), Err(SkinError::NoSkin)));
    }
}
