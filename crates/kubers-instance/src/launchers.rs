//! The files each launcher describes its instances in.

use std::path::Path;

use kubers_core::Loader;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{Game, Instance, InstanceError, read_optional};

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
    fn instance(self) -> Option<Instance> {
        let Some(loader) = self.base_mod_loader else {
            return Some(Instance::Vanilla {
                minecraft: self.game_version,
            });
        };
        let name = loader.name;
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
        Some(Instance::Modded(Game {
            loader,
            loader_version: version.to_owned(),
            minecraft: self.game_version,
        }))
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
    fn instance(self) -> Option<Instance> {
        let version = |uid: &str| {
            self.components
                .iter()
                .find(|component| component.uid == uid)?
                .version
                .clone()
        };
        let minecraft = version("net.minecraft")?;
        // Anything else there may be a loader kubers does not know.
        let is_vanilla = self.components.iter().all(|component| {
            component.uid == "net.minecraft" || component.uid.starts_with("org.lwjgl")
        });
        if is_vanilla {
            return Some(Instance::Vanilla { minecraft });
        }
        let (loader, loader_version) = [
            (Loader::NeoForge, "net.neoforged"),
            (Loader::NeoForge, "net.neoforged.neoforge"),
            (Loader::Fabric, "net.fabricmc.fabric-loader"),
        ]
        .into_iter()
        .find_map(|(loader, uid)| Some((loader, version(uid)?)))?;
        Some(Instance::Modded(Game {
            minecraft,
            loader,
            loader_version,
        }))
    }
}

/// `kubers.json`, of kubers' own launcher. It never puts a loader there, for
/// kubers brings one when the game starts.
#[derive(Deserialize)]
struct Kubers {
    minecraft: String,
}

/// Reads what an instance's folder describes, or `None` when the folder is
/// not an instance.
pub(crate) fn read(folder: &Path) -> Result<Option<Instance>, InstanceError> {
    if let Some(Kubers { minecraft }) = parse(&folder.join("kubers.json"))? {
        return Ok(Some(Instance::Vanilla { minecraft }));
    }
    let instance = if let Some(file) = parse::<CurseForge>(&folder.join("minecraftinstance.json"))?
    {
        file.instance()
    } else if let Some(file) = parse::<MultiMc>(&folder.join("mmc-pack.json"))? {
        file.instance()
    } else {
        return Ok(None);
    };
    instance
        .map(Some)
        .ok_or_else(|| InstanceError::UnknownLoader(folder.to_owned()))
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
