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

/// The folder where browsers put what the player downloads, if there is one.
#[must_use]
pub fn downloads_folder() -> Option<PathBuf> {
    let home = env::home_dir()?;
    let set = env::var_os("XDG_CONFIG_HOME").filter(|path| !path.is_empty());
    let settings = set.map_or_else(|| home.join(".config"), PathBuf::from);
    // Linux has it in the player's language. Elsewhere there is no such file.
    let named = fs::read_to_string(settings.join("user-dirs.dirs"));
    let named = named.ok().and_then(|text| named_downloads(&text, &home));
    let folder = named.unwrap_or_else(|| home.join("Downloads"));
    folder.is_dir().then_some(folder)
}

fn named_downloads(settings: &str, home: &Path) -> Option<PathBuf> {
    let mut lines = settings.lines();
    let path = lines.find_map(|line| line.trim().strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let path = path.trim_matches('"');
    Some(match path.strip_prefix("$HOME/") {
        Some(inside) => home.join(inside),
        None => path.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_for_downloads_is_the_one_that_the_system_names() {
        let named = |settings| named_downloads(settings, Path::new("/home/ana"));
        assert_eq!(
            named(
                "# x\nXDG_DESKTOP_DIR=\"$HOME/Mesa\"\nXDG_DOWNLOAD_DIR=\"$HOME/Transferências\"\n"
            ),
            Some("/home/ana/Transferências".into())
        );
        assert_eq!(
            named("XDG_DOWNLOAD_DIR=\"/data/new\""),
            Some("/data/new".into())
        );
        assert_eq!(named(""), None);
    }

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
