//! Files that only the player may download: putting them where they belong.

use std::fs;
use std::path::{Path, PathBuf};

use kubers_files::downloads_folder;
use kubers_launcher::{Answer, ByHand};
use kubers_net::sha1;

use super::mods::{ids, read};
use super::{Desk, fail};

impl Desk {
    /// Looks for the files among what the player has downloaded. They are
    /// copied, for that folder is the player's own.
    pub(super) fn take_downloads(&self, folder: &Path, files: &[ByHand]) -> Answer<Vec<bool>> {
        let downloads = downloads_folder();
        let mut there = Vec::new();
        for file in files {
            let was_there = file.path.is_file();
            there.push(was_there || put(file, downloads.as_deref()).map_err(fail)?);
            if !was_there && file.path.is_file() {
                self.replace_old(folder, &file.path)?;
            }
        }
        Ok(there)
    }

    /// Removes other files of the mod that a new one is of.
    fn replace_old(&self, folder: &Path, new: &Path) -> Answer<()> {
        let instance = self.library.open(folder).map_err(fail)?;
        let mods = instance.game().join("mods");
        if new.parent() != Some(&mods) {
            return Ok(());
        }
        let ids = ids(&read(&mods)?);
        let name = new.file_name().and_then(|name| name.to_str());
        let Some((name, own)) = name.and_then(|name| ids.get_key_value(name)) else {
            return Ok(());
        };
        for (old, other) in &ids {
            if old != name && !own.is_disjoint(other) {
                instance.remove_mod(old).map_err(fail)?;
            }
        }
        Ok(())
    }
}

/// Copies a file to its place if it was downloaded. Tells whether it was.
fn put(file: &ByHand, downloads: Option<&Path>) -> std::io::Result<bool> {
    let Some(folder) = file.path.parent() else {
        return Ok(false);
    };
    fs::create_dir_all(folder)?;
    // Some put it in its folder themselves, under the name it came with.
    if find(file, folder).is_some() {
        return Ok(true);
    }
    let Some(found) = downloads.and_then(|downloads| find(file, downloads)) else {
        return Ok(false);
    };
    // Nobody may see half of it.
    let new = tempfile::NamedTempFile::new_in(folder)?;
    fs::copy(found, new.path())?;
    new.persist(&file.path)?;
    Ok(true)
}

/// Finds a file by what is in it, for browsers change the names of those that
/// they download twice.
fn find(file: &ByHand, folder: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(folder).ok()?;
    let mut paths = entries.filter_map(|entry| Some(entry.ok()?.path()));
    paths.find(|path| {
        let is_as_big = fs::metadata(path).is_ok_and(|about| about.len() == file.size);
        is_as_big
            && match &file.sha1 {
                Some(sum) => fs::read(path).is_ok_and(|bytes| sha1(&bytes) == *sum),
                None => path.file_name() == file.path.file_name(),
            }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_is_known_by_what_is_in_it() {
        let root = tempfile::tempdir().unwrap();
        let downloads = root.path().join("downloads");
        fs::create_dir(&downloads).unwrap();
        let file = ByHand {
            name: "Mod".into(),
            page: String::new(),
            path: root.path().join("game/mods/mod.jar"),
            sha1: Some(sha1(b"right")),
            size: 5,
        };
        // Another one by its name, and one that is not all there yet.
        fs::write(downloads.join("mod.jar"), "wrong").unwrap();
        fs::write(downloads.join("mod.jar.part"), "rig").unwrap();
        assert!(!put(&file, Some(&downloads)).unwrap());
        assert!(!file.path.exists());

        fs::write(downloads.join("mod(1).jar"), "right").unwrap();
        assert!(put(&file, Some(&downloads)).unwrap());
        assert_eq!(fs::read(&file.path).unwrap(), b"right");
        assert!(downloads.join("mod(1).jar").exists());
        assert_eq!(
            fs::read_dir(root.path().join("game/mods")).unwrap().count(),
            1
        );
    }

    #[test]
    fn what_the_player_put_in_its_folder_is_left_there() {
        let mods = tempfile::tempdir().unwrap();
        let file = ByHand {
            name: "Mod".into(),
            page: String::new(),
            path: mods.path().join("mod.jar"),
            sha1: Some(sha1(b"right")),
            size: 5,
        };
        fs::write(mods.path().join("other name.jar"), "right").unwrap();
        assert!(put(&file, None).unwrap());
        assert!(!file.path.exists());
    }
}
