//! The files in an instance's mods folder, and turning them off and on.

use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use crate::{Instance, LibraryError, failed};

/// What the kinds of mods end in.
const KINDS: [&str; 2] = [".jar", ".krs"];
/// What other launchers add to a mod's name to turn it off, too.
const OFF: &str = ".disabled";

/// A mod's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// Its name while it is on.
    pub name: String,
    /// Where it is now.
    pub path: PathBuf,
    /// Whether the game loads it.
    pub is_on: bool,
}

impl Instance {
    /// Lists the mods, by name.
    ///
    /// # Errors
    ///
    /// Fails when the folder is there but cannot be read.
    pub fn mods(&self) -> Result<Vec<ModFile>, LibraryError> {
        let folder = self.game().join("mods");
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => return Err(failed(&folder)(source)),
        };
        let names = entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
        let mut mods: Vec<ModFile> = names
            .filter_map(|file| {
                let name = file.strip_suffix(OFF).unwrap_or(&file);
                let is_mod = KINDS.iter().any(|kind| name.ends_with(kind));
                is_mod.then(|| ModFile {
                    path: folder.join(&file),
                    name: name.to_owned(),
                    is_on: name == file,
                })
            })
            .collect();
        mods.sort_by_cached_key(|each| each.name.to_lowercase());
        Ok(mods)
    }

    /// Turns a mod on or off.
    ///
    /// # Errors
    ///
    /// Fails when its file is not there or cannot be renamed.
    pub fn switch_mod(&self, name: &str, is_on: bool) -> Result<(), LibraryError> {
        let [on, off] = self.mod_paths(name)?;
        let (from, to) = if is_on { (off, on) } else { (on, off) };
        if to.exists() {
            let source = io::Error::from(io::ErrorKind::AlreadyExists);
            return Err(failed(&to)(source));
        }
        fs::rename(&from, &to).map_err(failed(&from))
    }

    /// Removes a mod, be it on or off.
    ///
    /// # Errors
    ///
    /// Fails when its file is not there or cannot be removed.
    pub fn remove_mod(&self, name: &str) -> Result<(), LibraryError> {
        let [on, off] = self.mod_paths(name)?;
        let path = if on.exists() { on } else { off };
        fs::remove_file(&path).map_err(failed(&path))
    }

    /// Where a mod is while it is on and while it is off.
    fn mod_paths(&self, name: &str) -> Result<[PathBuf; 2], LibraryError> {
        let folder = self.game().join("mods");
        let mut parts = Path::new(name).components();
        let is_plain = matches!(
            (parts.next(), parts.next()),
            (Some(Component::Normal(_)), None)
        );
        if !is_plain {
            let source = io::Error::from(io::ErrorKind::InvalidInput);
            return Err(failed(Path::new(name))(source));
        }
        Ok([folder.join(name), folder.join(format!("{name}{OFF}"))])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Library;

    #[test]
    fn mods_are_turned_off_and_on_again() {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().to_owned());
        let instance = library.create("One", "26.1.2").unwrap();
        let mods = instance.game().join("mods");
        fs::write(mods.join("b.jar"), "").unwrap();
        fs::write(mods.join("A.krs"), "").unwrap();
        fs::write(mods.join("notes.txt"), "").unwrap();
        let listed = || {
            let mods = instance.mods().unwrap().into_iter();
            mods.map(|each| (each.name, each.is_on)).collect::<Vec<_>>()
        };
        instance.switch_mod("b.jar", false).unwrap();
        assert_eq!(listed(), [("A.krs".into(), true), ("b.jar".into(), false)]);
        // Another copy of it must not be written over.
        fs::write(mods.join("b.jar"), "").unwrap();
        assert!(instance.switch_mod("b.jar", true).is_err());
        instance.remove_mod("b.jar").unwrap();
        instance.switch_mod("b.jar", true).unwrap();
        instance.remove_mod("A.krs").unwrap();
        assert_eq!(listed(), [("b.jar".into(), true)]);
        assert!(instance.remove_mod("../../kubers.json").is_err());
    }
}
