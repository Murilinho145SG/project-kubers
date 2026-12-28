//! The files that kubers keeps: where they go, and how they are written.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Writes a file so that nobody ever sees half of it, with the folders
/// around it. One that is right already is left alone, for another game may
/// be using it.
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|there| there == bytes) {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut unfinished = path.as_os_str().to_owned();
    unfinished.push(".new");
    fs::write(&unfinished, bytes)?;
    fs::rename(unfinished, path)
}

/// The folder where the system has programs keep their data, if it tells.
#[must_use]
pub fn data_folder() -> Option<PathBuf> {
    let in_home = |path: &str| env::home_dir().map(|home| home.join(path));
    if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        in_home("Library/Application Support")
    } else {
        let set = env::var_os("XDG_DATA_HOME").filter(|path| !path.is_empty());
        set.map(PathBuf::from).or_else(|| in_home(".local/share"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_replaced_only_when_they_differ() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("some/where.txt");
        write_whole(&file, b"one").unwrap();
        let mut permissions = fs::metadata(&file).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&file, permissions).unwrap();

        write_whole(&file, b"one").unwrap();
        assert!(fs::metadata(&file).unwrap().permissions().readonly());
        write_whole(&file, b"two").unwrap();
        assert!(!fs::metadata(&file).unwrap().permissions().readonly());
        assert_eq!(fs::read(&file).unwrap(), b"two");
        assert_eq!(fs::read_dir(folder.path().join("some")).unwrap().count(), 1);
    }
}
