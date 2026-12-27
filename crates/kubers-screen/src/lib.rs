//! Shows kubers' own screen while the game loads, and its name in the game.
//!
//! There are two to replace. `NeoForge` opens a window before the game is there,
//! and what is on it is told by a theme, which this crate brings. Then the
//! game takes the window over and draws a screen of its own; what does that is
//! edited as it is loaded, by a Java agent in this crate's `java` folder.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use kubers_files::write_whole;

const SCREEN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/screen.jar"));
const DOOR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/door.jar"));

/// The loading screen, ready to go along with a game.
#[derive(Debug)]
pub struct Screen {
    folder: PathBuf,
}

impl Screen {
    /// Puts the screen in a folder of kubers' own, inside the one the game
    /// runs in.
    ///
    /// `folder` is where in `game` kubers keeps its files.
    ///
    /// # Errors
    ///
    /// Fails when a file cannot be written.
    pub fn prepare(game: &Path, folder: &Path) -> io::Result<Self> {
        let folder = folder.join("screen");
        write_whole(&game.join(&folder).join("screen.jar"), SCREEN)?;
        write_whole(&game.join(&folder).join("door.jar"), DOOR)?;
        Ok(Self { folder })
    }

    /// What Java is to be told to show it, when it runs in the game's folder.
    ///
    /// This has to come before what loads `NeoForge`, for the theme that Java
    /// finds first is the one that counts. It only works along with a loader
    /// of kubers', from which it has the library that edits classes.
    #[must_use]
    pub fn options(&self) -> Vec<OsString> {
        let mut agent = OsString::from("-javaagent:");
        agent.push(self.folder.join("screen.jar"));
        agent.push("=");
        agent.push(self.folder.join("door.jar"));
        vec![agent]
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Read};

    use super::*;

    fn names(jar: &[u8]) -> Vec<String> {
        let mut jar = zip::ZipArchive::new(Cursor::new(jar)).unwrap();
        (0..jar.len())
            .map(|index| jar.by_index(index).unwrap().name().unwrap().into_owned())
            .collect()
    }

    #[test]
    fn the_theme_has_all_it_names() {
        const THEME: &str = "net/neoforged/fml/earlydisplay/theme";
        let mut jar = zip::ZipArchive::new(Cursor::new(SCREEN)).unwrap();
        let mut theme = String::new();
        let mut file = jar.by_name(&format!("{THEME}/theme-default.json")).unwrap();
        file.read_to_string(&mut theme).unwrap();
        assert!(theme.contains(&format!("kubers {}", env!("CARGO_PKG_VERSION"))));

        let names = names(SCREEN);
        let images: Vec<_> = theme
            .split('"')
            .filter(|text| text.starts_with("kubers/"))
            .collect();
        assert!(images.len() > 4);
        for image in images {
            assert!(names.contains(&format!("{THEME}/{image}")), "{image}");
        }
    }

    #[test]
    fn java_finds_none_of_the_games_classes_in_the_jars() {
        for name in [names(SCREEN), names(DOOR)].concat() {
            let is_class = Path::new(&name).extension() == Some("class".as_ref());
            assert!(!is_class || name.starts_with("kubers/screen/"), "{name}");
        }
    }

    #[test]
    fn the_jars_go_along_from_the_games_folder() {
        let game = tempfile::tempdir().unwrap();
        let screen = Screen::prepare(game.path(), Path::new(".kubers")).unwrap();
        let options = screen.options();
        let option = options[0].to_str().unwrap();
        let (agent, door) = option
            .strip_prefix("-javaagent:")
            .and_then(|files| files.split_once('='))
            .unwrap();
        assert_eq!(std::fs::read(game.path().join(agent)).unwrap(), SCREEN);
        assert_eq!(std::fs::read(game.path().join(door)).unwrap(), DOOR);
    }
}
