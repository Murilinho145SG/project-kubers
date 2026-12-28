//! `CurseForge`'s API, version 1.

use kubers_core::{Loader, Site};
use kubers_net::{Net, NetError};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::{About, MarketError, ModFile, PAGE, Project, Target, escape, finished};

const API: &str = "https://api.curseforge.com/v1";
const MINECRAFT: u32 = 432;
const MODS: u32 = 6;
/// The number of checksums that are SHA-1.
const SHA1: u32 = 1;
/// The number of files that are finished.
const RELEASE: u32 = 1;
/// The number of dependencies that a mod does not run without.
const REQUIRED: u32 = 3;

#[derive(Deserialize)]
struct Answer<T> {
    data: T,
}

#[derive(Deserialize)]
struct Mod {
    id: u64,
    name: String,
    summary: String,
    links: Links,
    authors: Vec<Author>,
    logo: Option<Logo>,
    #[serde(rename = "downloadCount")]
    downloads: u64,
    #[serde(rename = "latestFilesIndexes")]
    latest: Vec<Latest>,
}

/// The newest file for a version of the game and a loader.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Latest {
    game_version: String,
    mod_loader: Option<u32>,
}

impl From<Mod> for Project {
    fn from(found: Mod) -> Self {
        let has = |loader: &Loader| {
            let mut latest = found.latest.iter();
            latest.any(|file| file.mod_loader == Some(number(*loader)))
        };
        let loaders = [
            Loader::NeoForge,
            Loader::Fabric,
            Loader::Forge,
            Loader::Quilt,
        ];
        Self {
            site: Site::CurseForge,
            id: found.id.to_string(),
            loaders: loaders.into_iter().filter(has).collect(),
            name: found.name,
            author: found
                .authors
                .into_iter()
                .next()
                .map_or_default(|author| author.name),
            about: found.summary,
            page: found.links.website_url,
            icon: found.logo.map(|logo| logo.thumbnail_url),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Matches {
    exact_matches: Vec<Match>,
}

/// A file that is known, by the mod it is of.
#[derive(Deserialize)]
struct Match {
    id: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Logo {
    thumbnail_url: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Links {
    website_url: String,
}

#[derive(Deserialize)]
struct Author {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    id: u64,
    #[serde(rename = "fileName")]
    name: String,
    #[serde(rename = "fileLength")]
    size: u64,
    release_type: u32,
    download_url: Option<String>,
    game_versions: Vec<String>,
    hashes: Vec<Hash>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Hash {
    value: String,
    algo: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Dependency {
    mod_id: u64,
    relation_type: u32,
}

fn ask<T: DeserializeOwned>(net: &Net, key: &str, path: &str) -> Result<T, MarketError> {
    data(net.json(&format!("{API}/{path}"), &[("x-api-key", key)]))
}

fn data<T>(answer: Result<Answer<T>, NetError>) -> Result<T, MarketError> {
    match answer {
        Ok(answer) => Ok(answer.data),
        Err(error) if error.is_refusal() => Err(MarketError::KeyRefused),
        Err(error) => Err(error.into()),
    }
}

/// It refuses to go further than this in what a search finds.
const LAST: usize = 10_000;

/// The number that a loader has there.
fn number(loader: Loader) -> u32 {
    match loader {
        Loader::Forge => 1,
        Loader::Fabric => 4,
        Loader::Quilt => 5,
        Loader::NeoForge => 6,
    }
}

pub(crate) fn search(
    net: &Net,
    key: &str,
    text: &str,
    target: &Target,
    skip: usize,
) -> Result<Vec<Project>, MarketError> {
    if skip + PAGE > LAST {
        return Ok(Vec::new());
    }
    let loaders: Vec<String> = target
        .loaders
        .iter()
        .map(|loader| number(*loader).to_string())
        .collect();
    let path = format!(
        "mods/search?gameId={MINECRAFT}&classId={MODS}&gameVersion={}&modLoaderTypes={}\
         &searchFilter={}&sortField=2&sortOrder=desc&pageSize={PAGE}&index={skip}",
        escape(&target.minecraft),
        escape(&format!("[{}]", loaders.join(","))),
        escape(text)
    );
    let found: Vec<Mod> = ask(net, key, &path)?;
    Ok(found.into_iter().map(Project::from).collect())
}

pub(crate) fn about(net: &Net, key: &str, id: &str) -> Result<About, MarketError> {
    let id = escape(id);
    let whole: Mod = ask(net, key, &format!("mods/{id}"))?;
    let versions = whole.latest.iter().map(|file| file.game_version.clone());
    Ok(About {
        minecraft: finished(versions),
        downloads: whole.downloads,
        text: ask(net, key, &format!("mods/{id}/description"))?,
        project: whole.into(),
    })
}

/// Finds the mod that a file is of.
pub(crate) fn identify(net: &Net, key: &str, file: &[u8]) -> Result<Option<String>, MarketError> {
    Ok(owners(net, key, &[fingerprint(file)])?.into_iter().next())
}

/// Finds the mods that files are of.
pub(crate) fn recognize(
    net: &Net,
    key: &str,
    files: impl Iterator<Item = Vec<u8>>,
) -> Result<Vec<String>, MarketError> {
    let sums: Vec<u32> = files.map(|file| fingerprint(&file)).collect();
    if sums.is_empty() {
        return Ok(Vec::new());
    }
    owners(net, key, &sums)
}

fn owners(net: &Net, key: &str, fingerprints: &[u32]) -> Result<Vec<String>, MarketError> {
    let url = format!("{API}/fingerprints/{MINECRAFT}");
    let question = json!({ "fingerprints": fingerprints });
    let found: Matches = data(net.ask(&url, &[("x-api-key", key)], &question))?;
    let ids = found.exact_matches.iter().map(|found| found.id.to_string());
    Ok(ids.collect())
}

/// The checksum that files are known by there: `MurmurHash2` of all that is
/// not white space.
fn fingerprint(file: &[u8]) -> u32 {
    const MIX: u32 = 0x5bd1_e995;
    let solid = |byte: &u8| !matches!(byte, b'\t' | b'\n' | b'\r' | b' ');
    let bytes: Vec<u8> = file.iter().copied().filter(solid).collect();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the hash is made of 32 bits"
    )]
    let mut hash = 1 ^ bytes.len() as u32;
    let (words, rest) = bytes.as_chunks::<4>();
    for word in words {
        let word = u32::from_le_bytes(*word).wrapping_mul(MIX);
        let word = (word ^ (word >> 24)).wrapping_mul(MIX);
        hash = hash.wrapping_mul(MIX) ^ word;
    }
    if !rest.is_empty() {
        let mut last = [0; 4];
        last[..rest.len()].copy_from_slice(rest);
        hash = (hash ^ u32::from_le_bytes(last)).wrapping_mul(MIX);
    }
    hash = (hash ^ (hash >> 13)).wrapping_mul(MIX);
    hash ^ (hash >> 15)
}

pub(crate) fn file(
    net: &Net,
    key: &str,
    id: &str,
    target: &Target,
) -> Result<ModFile, MarketError> {
    let id = escape(id);
    let project: Mod = ask(net, key, &format!("mods/{id}"))?;
    let path = format!(
        "mods/{id}/files?gameVersion={}&pageSize=50",
        escape(&target.minecraft)
    );
    let files = ask(net, key, &path)?;
    let Some(file) = choose(files, target) else {
        return Err(MarketError::NoFile(project.name));
    };
    let needs = file.dependencies.iter();
    let needs = needs.filter(|need| need.relation_type == REQUIRED);
    let sha1 = file.hashes.into_iter().find(|hash| hash.algo == SHA1);
    Ok(ModFile {
        name: project.name,
        file: file.name,
        // An author who forbids other programs has none here.
        url: file.download_url.filter(|url| !url.is_empty()),
        sha1: sha1.map(|hash| hash.value.to_lowercase()),
        size: file.size,
        page: format!("{}/files/{}", project.links.website_url, file.id),
        needs: needs.map(|need| need.mod_id.to_string()).collect(),
    })
}

/// Takes a finished file of the preferred loader, and the newest of those.
/// Loaders stand among the versions of the game there.
fn choose(files: Vec<File>, target: &Target) -> Option<File> {
    let rank = |file: &File| {
        let is_for = |loader: &Loader| {
            let name = loader.to_string();
            file.game_versions.contains(&name)
        };
        let loader = target.loaders.iter().position(is_for)?;
        Some((
            loader,
            file.release_type != RELEASE,
            std::cmp::Reverse(file.id),
        ))
    };
    let ranked = files
        .into_iter()
        .filter_map(|file| Some((rank(&file)?, file)));
    ranked.min_by_key(|(rank, _)| *rank).map(|(_, file)| file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_have_the_checksum_that_the_site_knows_them_by() {
        // Worked out with the reference code of MurmurHash2, seed 1.
        for (file, sum) in [("ab c\nd", 3_376_380_438), ("abcdefg", 184_182_053)] {
            assert_eq!(fingerprint(file.as_bytes()), sum, "{file}");
        }
    }

    #[test]
    fn the_newest_finished_file_of_the_preferred_loader_is_taken() {
        let file = |id: u64, kind: u32, loader: &str| -> File {
            serde_json::from_value(serde_json::json!({
                "id": id, "fileName": "", "fileLength": 1, "releaseType": kind,
                "downloadUrl": null, "gameVersions": ["Client", loader, "26.1.2"],
                "hashes": [], "dependencies": [],
            }))
            .unwrap()
        };
        let files = vec![
            file(1, 1, "NeoForge"),
            file(3, 1, "NeoForge"),
            file(4, 2, "NeoForge"),
            file(5, 1, "Fabric"),
        ];
        let target = Target {
            minecraft: "26.1.2".into(),
            loaders: vec![Loader::NeoForge, Loader::Fabric],
        };
        assert_eq!(choose(files, &target).unwrap().id, 3);
    }
}
