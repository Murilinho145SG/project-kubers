//! `CurseForge`'s API, version 1.

use kubers_core::{Loader, Site};
use kubers_net::{Net, NetError};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{MarketError, ModFile, PAGE, Project, Target, escape};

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
    let answer: Result<Answer<T>, NetError> =
        net.json(&format!("{API}/{path}"), &[("x-api-key", key)]);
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
    let projects = found.into_iter().map(|found| Project {
        site: Site::CurseForge,
        id: found.id.to_string(),
        name: found.name,
        author: found
            .authors
            .into_iter()
            .next()
            .map_or_default(|author| author.name),
        about: found.summary,
        page: found.links.website_url,
        icon: found.logo.map(|logo| logo.thumbnail_url),
    });
    Ok(projects.collect())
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
