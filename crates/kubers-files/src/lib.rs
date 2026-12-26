//! Writing the files that kubers keeps in the game's folder.

use std::path::Path;
use std::{fs, io};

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
