//! Modrinth's API, version 2.

use std::collections::HashMap;

use kubers_core::{Loader, Site};
use kubers_net::{Net, sha1};
use pulldown_cmark::{Options, Parser, html};
use serde::Deserialize;
use serde_json::json;

use crate::{About, MarketError, ModFile, PAGE, Project, Target, escape, finished};

const API: &str = "https://api.modrinth.com/v2";

#[derive(Deserialize)]
struct Found {
    hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Hit {
    project_id: String,
    slug: String,
    title: String,
    author: String,
    description: String,
    icon_url: Option<String>,
    /// The loaders are among these.
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct Whole {
    id: String,
    slug: String,
    title: String,
    description: String,
    body: String,
    icon_url: Option<String>,
    downloads: u64,
    loaders: Vec<String>,
    game_versions: Vec<String>,
}

#[derive(Deserialize)]
struct Member {
    role: String,
    user: User,
}

#[derive(Deserialize)]
struct User {
    username: String,
}

#[derive(Deserialize)]
struct Owned {
    project_id: String,
}

#[derive(Deserialize)]
struct Named {
    title: String,
}

#[derive(Deserialize)]
struct Version {
    loaders: Vec<String>,
    #[serde(rename = "version_type")]
    kind: String,
    files: Vec<File>,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct File {
    url: String,
    filename: String,
    primary: bool,
    size: u64,
    hashes: Hashes,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: String,
}

#[derive(Deserialize)]
struct Dependency {
    project_id: Option<String>,
    dependency_type: String,
}

fn name(loader: Loader) -> &'static str {
    match loader {
        Loader::Fabric => "fabric",
        Loader::Forge => "forge",
        Loader::NeoForge => "neoforge",
        Loader::Quilt => "quilt",
    }
}

fn known(names: &[String]) -> Vec<Loader> {
    let all = [
        Loader::NeoForge,
        Loader::Fabric,
        Loader::Forge,
        Loader::Quilt,
    ];
    let own = all.into_iter().filter(|loader| {
        let wanted = name(*loader);
        names.iter().any(|name| name == wanted)
    });
    own.collect()
}

pub(crate) fn search(
    net: &Net,
    text: &str,
    target: &Target,
    skip: usize,
) -> Result<Vec<Project>, MarketError> {
    let loaders: Vec<String> = target
        .loaders
        .iter()
        .map(|loader| format!("categories:{}", name(*loader)))
        .collect();
    let version = format!("versions:{}", target.minecraft);
    let mut facets = json!([["project_type:mod"], [version], loaders]);
    if let (true, Some(facets)) = (text.is_empty(), facets.as_array_mut()) {
        // Those come along with the mods that need them.
        facets.push(json!(["categories!=library"]));
    }
    let facets = facets.to_string();
    // What fits the text best, or without one what most players have.
    let order = if text.is_empty() {
        "downloads"
    } else {
        "relevance"
    };
    let url = format!(
        "{API}/search?query={}&facets={}&index={order}&limit={PAGE}&offset={skip}",
        escape(text),
        escape(&facets)
    );
    let found: Found = net.json(&url, &[])?;
    let projects = found.hits.into_iter().map(|hit| Project {
        site: Site::Modrinth,
        page: page(&hit.slug),
        id: hit.project_id,
        name: hit.title,
        author: hit.author,
        about: hit.description,
        icon: hit.icon_url.filter(|url| !url.is_empty()),
        loaders: known(&hit.categories),
    });
    Ok(projects.collect())
}

pub(crate) fn about(net: &Net, id: &str) -> Result<About, MarketError> {
    let id = escape(id);
    let whole: Whole = net.json(&format!("{API}/project/{id}"), &[])?;
    let members: Vec<Member> = net.json(&format!("{API}/project/{id}/members"), &[])?;
    // An organization's mods have none that is called so.
    let owner = members.iter().find(|member| member.role == "Owner");
    let author = owner.or(members.first());
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut text = String::new();
    html::push_html(&mut text, Parser::new_ext(&whole.body, options));
    Ok(About {
        project: Project {
            site: Site::Modrinth,
            page: page(&whole.slug),
            id: whole.id,
            name: whole.title,
            author: author.map_or_default(|author| author.user.username.clone()),
            about: whole.description,
            icon: whole.icon_url.filter(|url| !url.is_empty()),
            loaders: known(&whole.loaders),
        },
        minecraft: finished(whole.game_versions),
        downloads: whole.downloads,
        text,
    })
}

/// Finds the mods that files are of.
pub(crate) fn recognize(
    net: &Net,
    files: impl Iterator<Item = Vec<u8>>,
) -> Result<Vec<String>, MarketError> {
    let sums: Vec<String> = files.map(|file| sha1(&file)).collect();
    if sums.is_empty() {
        return Ok(Vec::new());
    }
    let question = json!({ "hashes": sums, "algorithm": "sha1" });
    let url = format!("{API}/version_files");
    let known: HashMap<String, Owned> = net.ask(&url, &[], &question)?;
    Ok(known.into_values().map(|owned| owned.project_id).collect())
}

/// Finds the mod that a file is of.
pub(crate) fn identify(net: &Net, file: &[u8]) -> Result<Option<String>, MarketError> {
    let url = format!("{API}/version_file/{}?algorithm=sha1", sha1(file));
    match net.json::<Owned>(&url, &[]) {
        Ok(owned) => Ok(Some(owned.project_id)),
        Err(error) if error.is_missing() => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn page(id: &str) -> String {
    format!("https://modrinth.com/mod/{id}")
}

pub(crate) fn file(net: &Net, id: &str, target: &Target) -> Result<ModFile, MarketError> {
    let id = escape(id);
    let project: Named = net.json(&format!("{API}/project/{id}"), &[])?;
    let versions = json!([target.minecraft]).to_string();
    let url = format!(
        "{API}/project/{id}/version?game_versions={}",
        escape(&versions)
    );
    let versions: Vec<Version> = net.json(&url, &[])?;
    choose(versions, target)
        .and_then(|version| {
            let needs = version.dependencies.into_iter();
            let needs = needs.filter(|need| need.dependency_type == "required");
            let needs = needs.filter_map(|need| need.project_id).collect();
            let mut files = version.files;
            let at = files.iter().position(|file| file.primary).unwrap_or(0);
            let file = (at < files.len()).then(|| files.swap_remove(at))?;
            Some(ModFile {
                name: project.title.clone(),
                file: file.filename,
                url: Some(file.url),
                sha1: Some(file.hashes.sha1),
                size: file.size,
                page: page(&id),
                needs,
            })
        })
        .ok_or(MarketError::NoFile(project.title))
}

/// The versions come newest first. A finished one goes before a beta, and the
/// loader that is preferred before both.
fn choose(versions: Vec<Version>, target: &Target) -> Option<Version> {
    let rank = |version: &Version| {
        let is_for = |loader: &Loader| version.loaders.iter().any(|own| own == name(*loader));
        let loader = target.loaders.iter().position(is_for)?;
        Some((loader, version.kind != "release"))
    };
    let ranked = versions
        .into_iter()
        .filter_map(|version| Some((rank(&version)?, version)));
    // Of several that are as good, this takes the first.
    ranked
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, version)| version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(loader: &str, kind: &str, file: &str) -> Version {
        serde_json::from_value(json!({
            "loaders": [loader], "version_type": kind, "dependencies": [],
            "files": [{ "url": "", "filename": file, "primary": true, "size": 1,
                "hashes": { "sha1": "" } }],
        }))
        .unwrap()
    }

    #[test]
    fn the_newest_finished_file_of_the_preferred_loader_is_taken() {
        let versions = || {
            vec![
                version("neoforge", "beta", "neo-3-beta"),
                version("fabric", "release", "fab-2"),
                version("neoforge", "release", "neo-2"),
                version("neoforge", "release", "neo-1"),
                version("quilt", "release", "quilt"),
            ]
        };
        let chosen = |loaders: &[Loader]| {
            let target = Target {
                minecraft: "26.1.2".into(),
                loaders: loaders.to_vec(),
            };
            choose(versions(), &target).map(|version| version.files[0].filename.clone())
        };
        assert_eq!(
            chosen(&[Loader::NeoForge, Loader::Fabric]).unwrap(),
            "neo-2"
        );
        assert_eq!(
            chosen(&[Loader::Fabric, Loader::NeoForge]).unwrap(),
            "fab-2"
        );
        assert_eq!(chosen(&[Loader::Forge]), None);
    }
}
