//! Finds mods on Modrinth and `CurseForge`, and the file of one that goes with
//! a game, along with the mods that it needs.

mod curseforge;
mod modrinth;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use kubers_core::{Loader, Site};
use kubers_net::{Net, NetError};
use thiserror::Error;

/// Fabric's API, and its port for `NeoForge`, on each site.
const FABRIC_API: [(Site, &str, &str); 2] = [
    (Site::Modrinth, "P7dR8mSH", "Aqlf1Shp"),
    (Site::CurseForge, "306612", "889079"),
];

/// How many mods a search gives at a time.
pub const PAGE: usize = 20;

/// A mod could not be found or got.
#[derive(Debug, Error)]
pub enum MarketError {
    /// The server could not be reached or refused.
    #[error(transparent)]
    Net(#[from] NetError),
    /// `CurseForge` only answers programs that it gave a key.
    #[error("CurseForge needs a key")]
    NoKey,
    /// The key is not good for what was asked. `CurseForge` allows searching
    /// apart from the rest.
    #[error("CurseForge does not accept this key for that")]
    KeyRefused,
    /// The site names a file in a way that could lead out of the mods folder.
    #[error("{0} is no name for a mod's file")]
    BadFile(String),
    /// There is no file of the mod for the game.
    #[error("{0} has no version for this game")]
    NoFile(String),
}

/// A mod as it is offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Where it is offered.
    pub site: Site,
    /// What it is known by there.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Who made it.
    pub author: String,
    /// What it does, in a sentence of its author's.
    pub about: String,
    /// Its page.
    pub page: String,
    /// Where its picture is.
    pub icon: Option<String>,
    /// The loaders that it has files for.
    pub loaders: Vec<Loader>,
}

/// All that a mod's page tells of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The mod.
    pub project: Project,
    /// The finished versions of Minecraft that it has files for, the newest
    /// first.
    pub minecraft: Vec<String>,
    /// How often it was downloaded.
    pub downloads: u64,
    /// What its author writes about it, in HTML. It may hold anything.
    pub text: String,
}

/// The game that mods are wanted for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// The version of Minecraft.
    pub minecraft: String,
    /// The loaders whose mods it takes, the one to prefer first.
    pub loaders: Vec<Loader>,
}

/// A mod's file for a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// The mod's name, or the file's where that is all there is.
    pub name: String,
    /// The file's name.
    pub file: String,
    /// Where to download it. Some authors on `CurseForge` allow that only on
    /// the site.
    pub url: Option<String>,
    /// Its checksum.
    pub sha1: Option<String>,
    /// Its size.
    pub size: u64,
    /// The page to get it from by hand.
    pub page: String,
    needs: Vec<String>,
}

/// Both places to get mods from.
#[derive(Debug, Clone)]
pub struct Market {
    net: Net,
    key: Option<String>,
}

impl Market {
    /// `key` is the one that `CurseForge` gave.
    #[must_use]
    pub fn new(net: Net, key: Option<String>) -> Self {
        Self { net, key }
    }

    /// Looks for mods for a game, the best known first. An empty text finds
    /// all of them.
    ///
    /// # Errors
    ///
    /// Fails when the server does.
    pub fn search(
        &self,
        site: Site,
        text: &str,
        target: &Target,
        skip: usize,
    ) -> Result<Vec<Project>, MarketError> {
        match site {
            Site::Modrinth => modrinth::search(&self.net, text, target, skip),
            Site::CurseForge => curseforge::search(&self.net, self.key()?, text, target, skip),
        }
    }

    /// Reads a mod's page.
    ///
    /// # Errors
    ///
    /// Fails when the server does.
    pub fn about(&self, site: Site, id: &str) -> Result<About, MarketError> {
        match site {
            Site::Modrinth => modrinth::about(&self.net, id),
            Site::CurseForge => curseforge::about(&self.net, self.key()?, id),
        }
    }

    /// Finds out which mod a file is, going by all that is in it. Files that
    /// are on neither site are nobody's.
    ///
    /// # Errors
    ///
    /// Fails when a server does.
    pub fn identify(&self, file: &[u8]) -> Result<Option<(Site, String)>, MarketError> {
        if let Some(id) = modrinth::identify(&self.net, file)? {
            return Ok(Some((Site::Modrinth, id)));
        }
        let Some(key) = &self.key else {
            return Ok(None);
        };
        let id = match curseforge::identify(&self.net, key, file) {
            Err(MarketError::KeyRefused) => None,
            id => id?,
        };
        Ok(id.map(|id| (Site::CurseForge, id)))
    }

    /// Finds out which of a site's mods these files are, whatever version each
    /// is. Files that the site does not know are left out.
    ///
    /// # Errors
    ///
    /// Fails when the server does.
    pub fn recognize(&self, site: Site, files: &[PathBuf]) -> Result<Vec<String>, MarketError> {
        // One that cannot be read is as good as unknown.
        let files = files.iter().filter_map(|file| fs::read(file).ok());
        let mut ids = match site {
            Site::Modrinth => modrinth::recognize(&self.net, files)?,
            Site::CurseForge => curseforge::recognize(&self.net, self.key()?, files)?,
        };
        // Who has the port of Fabric's API needs no other.
        let mut apis = FABRIC_API.iter().filter(|(on, _, _)| *on == site);
        if let Some((_, own, _)) = apis.find(|(_, _, port)| ids.iter().any(|id| id == port)) {
            ids.push((*own).to_owned());
        }
        Ok(ids)
    }

    /// Finds the newest file of a mod for a game, and those of all the mods
    /// it needs. Where `NeoForge` runs the game, Fabric's API is its port.
    ///
    /// # Errors
    ///
    /// Fails when one of them has none, or the server fails.
    pub fn files(
        &self,
        site: Site,
        id: &str,
        target: &Target,
    ) -> Result<Vec<ModFile>, MarketError> {
        let first = right_api(site, id.to_owned(), target);
        let mut seen = HashSet::from([first.clone()]);
        let mut left = vec![first];
        let mut files = Vec::new();
        while let Some(id) = left.pop() {
            let file = match site {
                Site::Modrinth => modrinth::file(&self.net, &id, target)?,
                Site::CurseForge => curseforge::file(&self.net, self.key()?, &id, target)?,
            };
            if !is_plain(&file.file) {
                return Err(MarketError::BadFile(file.file));
            }
            let needs = file.needs.iter();
            let needs = needs.map(|id| right_api(site, id.clone(), target));
            left.extend(needs.filter(|id| seen.insert(id.clone())));
            files.push(file);
        }
        Ok(files)
    }

    fn key(&self) -> Result<&str, MarketError> {
        self.key.as_deref().ok_or(MarketError::NoKey)
    }
}

/// Whether a name is that of a jar and nothing more.
fn is_plain(name: &str) -> bool {
    let name = name.strip_suffix(".jar").unwrap_or_default();
    !name.is_empty() && !name.contains(['/', '\\', ':', '\0'])
}

/// `NeoForge` cannot run Fabric's own API, which most of its mods ask for.
fn right_api(site: Site, id: String, target: &Target) -> String {
    let has_neoforge = target.loaders.contains(&Loader::NeoForge);
    let api = |(on, own, _): &&(Site, &str, &str)| *on == site && *own == id;
    match FABRIC_API.iter().find(api) {
        Some((_, _, port)) if has_neoforge => (*port).to_owned(),
        _ => id,
    }
}

/// Leaves only finished versions of the game, the newest first.
fn finished(versions: impl IntoIterator<Item = String>) -> Vec<String> {
    let numbers = |version: &String| {
        let parts = version.split('.').map(str::parse);
        parts.collect::<Result<Vec<u32>, _>>().ok()
    };
    let mut versions: Vec<_> = versions
        .into_iter()
        .filter_map(|version| Some((numbers(&version)?, version)))
        .collect();
    versions.sort_unstable_by(|a, b| b.cmp(a));
    versions.dedup();
    versions.into_iter().map(|(_, version)| version).collect()
}

/// Writes a text so that it can stand in an address.
fn escape(text: &str) -> String {
    use std::fmt::Write;
    let mut escaped = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            escaped.push(char::from(byte));
        } else {
            // Writing to a string cannot fail.
            let _ = write!(escaped, "%{byte:02X}");
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_players_type_cannot_change_the_address() {
        assert_eq!(escape("a b&c=ã"), "a%20b%26c%3D%C3%A3");
    }

    #[test]
    fn versions_of_the_game_go_from_the_newest_down() {
        let versions = ["1.9", "26.4-rc-2", "1.21.1", "26.4", "24w10a", "26.4"];
        let finished = finished(versions.map(str::to_owned));
        assert_eq!(finished, ["26.4", "1.21.1", "1.9"]);
    }

    #[test]
    fn files_stay_in_the_mods_folder() {
        assert!(is_plain("sodium-0.9.4+mc26.1.2.jar"));
        for name in ["../a.jar", "a\\b.jar", "C:a.jar", ".jar", "a.exe"] {
            assert!(!is_plain(name), "{name}");
        }
    }

    #[test]
    fn neoforge_gets_the_port_of_fabrics_api() {
        let api = |loaders: &[Loader]| {
            let target = Target {
                minecraft: "26.1.2".into(),
                loaders: loaders.to_vec(),
            };
            right_api(Site::Modrinth, "P7dR8mSH".into(), &target)
        };
        assert_eq!(api(&[Loader::NeoForge, Loader::Fabric]), "Aqlf1Shp");
        assert_eq!(api(&[Loader::Fabric]), "P7dR8mSH");
    }

    #[test]
    fn curseforge_is_not_asked_without_a_key() {
        let target = Target {
            minecraft: "26.1.2".into(),
            loaders: vec![Loader::Fabric],
        };
        let market = Market::new(Net::default(), None);
        let found = market.search(Site::CurseForge, "", &target, 0);
        assert!(matches!(found, Err(MarketError::NoKey)));
    }
}
