//! Finds mods and modpacks on Modrinth and `CurseForge`, and the file of one that
//! goes with a game, along with the mods that it needs.

mod curseforge;
mod modrinth;

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use kubers_core::{Kind, Loader, Query, Site};
use kubers_net::{Net, NetError};
use thiserror::Error;

/// Fabric's API, and its port for `NeoForge`, on each site.
const FABRIC_API: [(Site, &str, &str); 2] = [
    (Site::Modrinth, "P7dR8mSH", "Aqlf1Shp"),
    (Site::CurseForge, "306612", "889079"),
];

/// How many a search gives at a time.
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
    /// A file that a modpack names was taken down.
    #[error("file {0} is not on CurseForge any more")]
    Gone(u64),
}

/// A mod or modpack as it is offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    /// Where it is offered.
    pub site: Site,
    /// What it is.
    pub kind: Kind,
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
    /// How often it was downloaded.
    pub downloads: u64,
}

/// All that a mod's page tells of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The mod.
    pub project: Project,
    /// The finished versions of Minecraft that it has files for, the newest
    /// first.
    pub minecraft: Vec<String>,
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

/// The games that a search is for.
#[derive(Debug, Clone, Copy)]
pub struct Games<'a> {
    /// The versions of Minecraft, of which one is enough. The first ones
    /// count most, for `CurseForge` takes only a few.
    pub minecraft: &'a [String],
    /// The loaders, of which one is enough.
    pub loaders: &'a [Loader],
}

/// A mod's file for a game, or a modpack.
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
    /// The page that downloads it for whoever opens it in a browser.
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

    /// Looks for mods or modpacks for any of these games.
    ///
    /// # Errors
    ///
    /// Fails when the server does.
    pub fn search(
        &self,
        site: Site,
        kind: Kind,
        query: &Query,
        games: Games<'_>,
        skip: usize,
    ) -> Result<Vec<Project>, MarketError> {
        match site {
            Site::Modrinth => modrinth::search(&self.net, kind, query, games, skip),
            Site::CurseForge => {
                curseforge::search(&self.net, self.key()?, kind, query, games, skip)
            }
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
            if !is_jar(&file.file) {
                return Err(MarketError::BadFile(file.file));
            }
            let needs = file.needs.iter();
            let needs = needs.map(|id| right_api(site, id.clone(), target));
            left.extend(needs.filter(|id| seen.insert(id.clone())));
            files.push(file);
        }
        self.find_elsewhere(files.iter_mut());
        Ok(files)
    }

    /// Finds the newest file of a modpack that is for one of these games.
    ///
    /// # Errors
    ///
    /// Fails when there is none, or the server fails.
    pub fn pack(&self, site: Site, id: &str, games: &[Target]) -> Result<ModFile, MarketError> {
        match site {
            Site::Modrinth => modrinth::pack(&self.net, id, games),
            Site::CurseForge => curseforge::pack(&self.net, self.key()?, id, games),
        }
    }

    /// Finds files of `CurseForge` by their numbers, which is how its modpacks
    /// name them.
    ///
    /// # Errors
    ///
    /// Fails when the server does, or a file is not there any more.
    pub fn listed(&self, files: &[u64]) -> Result<Vec<Listed>, MarketError> {
        let mut files = curseforge::listed(&self.net, self.key()?, files)?;
        self.find_elsewhere(files.iter_mut().map(|each| &mut each.file));
        match files.iter().find(|each| !is_plain(&each.file.file)) {
            Some(bad) => Err(MarketError::BadFile(bad.file.file.clone())),
            None => Ok(files),
        }
    }

    /// Many authors who allow downloads only on `CurseForge`'s site have the
    /// very same file on Modrinth, for everyone.
    fn find_elsewhere<'a>(&self, files: impl Iterator<Item = &'a mut ModFile>) {
        let mut files: Vec<_> = files.filter(|file| file.url.is_none()).collect();
        let sums: Vec<_> = files
            .iter()
            .filter_map(|file| file.sha1.as_deref())
            .collect();
        if sums.is_empty() {
            return;
        }
        // Without an answer the player still has the site.
        let Ok(mut urls) = modrinth::downloads(&self.net, &sums) else {
            return;
        };
        for file in &mut files {
            file.url = file.sha1.as_ref().and_then(|sum| urls.remove(sum));
        }
    }

    fn key(&self) -> Result<&str, MarketError> {
        self.key.as_deref().ok_or(MarketError::NoKey)
    }
}

/// A file that a modpack names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Its number.
    pub id: u64,
    /// The folder of the game that it goes in.
    pub folder: &'static str,
    /// The file.
    pub file: ModFile,
}

/// Whether a name is that of a jar and nothing more.
fn is_jar(name: &str) -> bool {
    let name = name.strip_suffix(".jar").unwrap_or_default();
    !name.is_empty() && is_plain(name)
}

/// Whether a name stays in the folder that it is put in.
fn is_plain(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\\', ':', '\0'])
}

/// What Fabric's API is on Modrinth. For a game that `NeoForge` runs,
/// [`Market::files`] gives its port.
#[must_use]
pub fn fabric_api() -> (Site, &'static str) {
    let [(site, id, _), _] = FABRIC_API;
    (site, id)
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
        assert!(is_jar("sodium-0.9.4+mc26.1.2.jar"));
        for name in ["../a.jar", "a\\b.jar", "C:a.jar", ".jar", "a.exe"] {
            assert!(!is_jar(name), "{name}");
        }
        assert!(is_plain("Faithful 32x.zip"));
        assert!(!is_plain("..") && !is_plain("../a.zip"));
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
        let games = Games {
            minecraft: &["26.1.2".into()],
            loaders: &[Loader::Fabric],
        };
        let market = Market::new(Net::default(), None);
        let found = market.search(Site::CurseForge, Kind::Mod, &Query::default(), games, 0);
        assert!(matches!(found, Err(MarketError::NoKey)));
    }
}
