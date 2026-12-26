//! The files each launcher describes its instances in.

use std::path::Path;

use kubers_core::Loader;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{Game, InstanceError, read_optional};

/// `CurseForge`'s `minecraftinstance.json`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForge {
    game_version: String,
    base_mod_loader: Option<CurseForgeLoader>,
}

#[derive(Deserialize)]
struct CurseForgeLoader {
    name: String,
}

impl CurseForge {
    fn game(self) -> Option<Game> {
        let name = self.base_mod_loader?.name;
        let (loader, version) = name.split_once('-')?;
        let (loader, version) = match loader {
            "neoforge" => (Loader::NeoForge, version),
            // Fabric's carries the Minecraft version at the end.
            "fabric" => (
                Loader::Fabric,
                version
                    .strip_suffix(&format!("-{}", self.game_version))
                    .unwrap_or(version),
            ),
            _ => return None,
        };
        Some(Game {
            loader,
            loader_version: version.to_owned(),
            minecraft: self.game_version,
        })
    }
}

/// `mmc-pack.json`, shared by the launchers grown from `MultiMC`.
#[derive(Deserialize)]
struct MultiMc {
    components: Vec<Component>,
}

#[derive(Deserialize)]
struct Component {
    uid: String,
    version: Option<String>,
}

impl MultiMc {
    fn game(self) -> Option<Game> {
        let version = |uid: &str| {
            self.components
                .iter()
                .find(|component| component.uid == uid)?
                .version
                .clone()
        };
        let (loader, loader_version) = [
            (Loader::NeoForge, "net.neoforged"),
            (Loader::NeoForge, "net.neoforged.neoforge"),
            (Loader::Fabric, "net.fabricmc.fabric-loader"),
        ]
        .into_iter()
        .find_map(|(loader, uid)| Some((loader, version(uid)?)))?;
        Some(Game {
            minecraft: version("net.minecraft")?,
            loader,
            loader_version,
        })
    }
}

/// Reads the game an instance's folder describes, or `None` when the folder
/// is not an instance.
pub(crate) fn read(folder: &Path) -> Result<Option<Game>, InstanceError> {
    let game = if let Some(file) = parse::<CurseForge>(&folder.join("minecraftinstance.json"))? {
        file.game()
    } else if let Some(file) = parse::<MultiMc>(&folder.join("mmc-pack.json"))? {
        file.game()
    } else {
        return Ok(None);
    };
    game.map(Some)
        .ok_or_else(|| InstanceError::NoLoader(folder.to_owned()))
}

fn parse<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, InstanceError> {
    let Some(text) = read_optional(path)? else {
        return Ok(None);
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| InstanceError::Malformed {
            path: path.to_owned(),
            reason: error.to_string(),
        })
}
