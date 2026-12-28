//! Finds out which game a folder of mods belongs to, from the files the
//! launcher that made it keeps beside it.

mod launchers;
mod overrides;

use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_core::{Loader, Waiver};
use thiserror::Error;

/// Where launchers put the mods, relative to an instance's folder.
const MODS_FOLDERS: [&str; 4] = ["mods", "game/mods", "minecraft/mods", ".minecraft/mods"];

/// The game a launcher set up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    /// The Minecraft version.
    pub minecraft: String,
    /// The mod loader.
    pub loader: Loader,
    /// The mod loader's version.
    pub loader_version: String,
}

/// An instance, by whether the launcher put a mod loader in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instance {
    /// It has a loader.
    Modded(Game),
    /// It is Minecraft and nothing else.
    Vanilla {
        /// The Minecraft version.
        minecraft: String,
    },
}

/// Why the game could not be found out.
#[derive(Debug, Error)]
pub enum InstanceError {
    /// No launcher's file is around.
    #[error("no CurseForge, Prism Launcher or PolyMC instance found at {}", .0.display())]
    NotAnInstance(PathBuf),
    /// One of the instance's files cannot be read.
    #[error("cannot read {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
    /// One of the instance's files is not what it should be.
    #[error("{} is malformed: {reason}", path.display())]
    Malformed {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        reason: String,
    },
    /// The instance has a mod loader kubers does not know.
    #[error("{} has a mod loader other than Fabric and NeoForge", .0.display())]
    UnknownLoader(PathBuf),
}

/// Finds the mods folder of an instance, which may be the path itself.
#[must_use]
pub fn mods_folder(path: &Path) -> PathBuf {
    MODS_FOLDERS
        .iter()
        .map(|folder| path.join(folder))
        .find(|folder| folder.is_dir())
        .unwrap_or_else(|| path.to_owned())
}

/// Finds the folder the game runs in, where it keeps its settings, logs and
/// crash reports: the one around the mods.
#[must_use]
pub fn game_folder(path: &Path) -> PathBuf {
    let mods = mods_folder(path);
    mods.parent()
        .filter(|_| mods.ends_with("mods"))
        .unwrap_or(path)
        .to_owned()
}

/// Finds out about the instance a path is, or is inside of.
///
/// # Errors
///
/// Fails when no launcher's file is there, or the loader it
/// names is not known.
pub fn detect(path: &Path) -> Result<Instance, InstanceError> {
    // The mods sit at most two folders deep: `<instance>/minecraft/mods`.
    for folder in path.ancestors().take(3) {
        if let Some(instance) = launchers::read(folder)? {
            return Ok(instance);
        }
    }
    Err(InstanceError::NotAnInstance(path.to_owned()))
}

/// Reads which dependencies the player told the loader to disregard.
///
/// # Errors
///
/// Fails when the loader's settings are there but cannot be read.
pub fn waivers(mods_folder: &Path, loader: Loader) -> Result<Vec<Waiver>, InstanceError> {
    match loader {
        Loader::NeoForge => overrides::read(mods_folder),
        _ => Ok(Vec::new()),
    }
}

/// Reads a file that may well not be there.
fn read_optional(path: &Path) -> Result<Option<String>, InstanceError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(InstanceError::Read {
            path: path.to_owned(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use kubers_core::ModId;
    use tempfile::TempDir;

    use super::*;

    fn instance(file: &str, contents: &str) -> TempDir {
        let folder = TempDir::new().unwrap();
        fs::create_dir_all(folder.path().join("minecraft/mods")).unwrap();
        fs::write(folder.path().join(file), contents).unwrap();
        folder
    }

    #[test]
    fn prism_instances_are_found_from_their_mods_folder() {
        let folder = instance(
            "mmc-pack.json",
            r#"{"components":[
                {"uid":"org.lwjgl3","version":"3.3.3"},
                {"uid":"net.minecraft","version":"1.21.1"},
                {"uid":"net.neoforged","version":"21.1.224"}]}"#,
        );
        let mods = mods_folder(folder.path());
        assert!(mods.ends_with("minecraft/mods"));
        let game = Game {
            minecraft: "1.21.1".into(),
            loader: Loader::NeoForge,
            loader_version: "21.1.224".into(),
        };
        let instance = Instance::Modded(game);
        assert_eq!(detect(&mods).unwrap(), instance);
        assert_eq!(detect(folder.path()).unwrap(), instance);
    }

    #[test]
    fn curseforge_names_the_loader_with_its_version() {
        for (name, loader, version) in [
            ("neoforge-21.1.224", Loader::NeoForge, "21.1.224"),
            ("fabric-0.16.10-1.21.1", Loader::Fabric, "0.16.10"),
            ("neoforge-26.3.0.7-beta", Loader::NeoForge, "26.3.0.7-beta"),
        ] {
            let folder = instance(
                "minecraftinstance.json",
                &format!(r#"{{"gameVersion":"1.21.1","baseModLoader":{{"name":"{name}"}}}}"#),
            );
            let Instance::Modded(game) = detect(folder.path()).unwrap() else {
                panic!("{name} is a loader");
            };
            assert_eq!(
                (game.loader, game.loader_version.as_str()),
                (loader, version)
            );
        }
    }

    #[test]
    fn a_game_without_a_loader_is_told_from_one_with_a_strange_one() {
        let pack = |more: &str| {
            let text = format!(
                r#"{{"components":[{{"uid":"org.lwjgl3"}},{{"uid":"net.minecraft","version":"26.3"}}{more}]}}"#
            );
            detect(instance("mmc-pack.json", &text).path())
        };
        let vanilla = Instance::Vanilla {
            minecraft: "26.3".into(),
        };
        assert_eq!(pack("").unwrap(), vanilla);
        assert!(matches!(
            pack(r#",{"uid":"org.quiltmc.quilt-loader","version":"0.30"}"#),
            Err(InstanceError::UnknownLoader(_))
        ));
        let bare = instance("minecraftinstance.json", r#"{"gameVersion":"26.3"}"#);
        assert_eq!(detect(bare.path()).unwrap(), vanilla);
    }

    #[test]
    fn instances_without_a_known_loader_are_refused() {
        let folder = instance(
            "minecraftinstance.json",
            r#"{"gameVersion":"26.2","baseModLoader":{"name":"forge-65.0.1"}}"#,
        );
        assert!(matches!(
            detect(folder.path()),
            Err(InstanceError::UnknownLoader(_))
        ));
        let empty = TempDir::new().unwrap();
        assert!(matches!(
            detect(empty.path()),
            Err(InstanceError::NotAnInstance(_))
        ));
    }

    #[test]
    fn only_removals_are_waivers() {
        let folder = instance("mmc-pack.json", "{}");
        let mods = mods_folder(folder.path());
        assert_eq!(waivers(&mods, Loader::NeoForge).unwrap(), []);

        let config = folder.path().join("minecraft/config");
        fs::create_dir(&config).unwrap();
        let settings = "[dependencyOverrides]\niris = ['-sodium', '+embeddium']";
        fs::write(config.join("fml.toml"), settings).unwrap();
        let waiver = Waiver {
            of: ModId::new("iris"),
            on: ModId::new("sodium"),
        };
        assert_eq!(waivers(&mods, Loader::NeoForge).unwrap(), [waiver]);
    }
}
