//! The groups that the game puts its things in, such as all logs. Players'
//! games ask for many of them, and close when one is missing.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufReader, Read};

use serde::Deserialize;
use thiserror::Error;
use zip::ZipArchive;

const FOLDER: &str = "data/minecraft/tags/";

/// The numbers of all things by registry and name. The registries are without
/// `minecraft:`, the things with it.
pub(crate) type Names = HashMap<String, HashMap<String, i32>>;

/// The numbers of what is in each group, by registry and the group's name.
#[derive(Debug, Default)]
pub(crate) struct Tags(pub(crate) BTreeMap<String, BTreeMap<String, Vec<i32>>>);

#[derive(Debug, Error)]
pub(crate) enum TagError {
    #[error(transparent)]
    Jar(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Deserialize)]
struct Tag {
    values: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Value {
    Needed(String),
    /// One that may be missing.
    Loose {
        id: String,
    },
}

/// The groups of one registry, as they are written down.
type Written = HashMap<String, Vec<String>>;

impl Tags {
    /// Reads those of the registries that have names. `files` is what the jar
    /// holds.
    pub(crate) fn read(
        jar: &mut ZipArchive<BufReader<File>>,
        files: &[String],
        names: &Names,
    ) -> Result<Self, TagError> {
        let mut written: BTreeMap<&str, Written> = BTreeMap::new();
        for file in files {
            let Some((registry, tag)) = split(file, names) else {
                continue;
            };
            let mut text = String::new();
            let mut packed = jar.by_name(file).map_err(io::Error::from)?;
            packed.read_to_string(&mut text)?;
            let tag_file: Tag = serde_json::from_str(&text)?;
            let values = tag_file.values.into_iter().map(|value| match value {
                Value::Needed(id) | Value::Loose { id } => id,
            });
            let groups = written.entry(registry).or_default();
            groups.insert(format!("minecraft:{tag}"), values.collect());
        }
        let resolved = written.iter().map(|(registry, groups)| {
            let numbers = &names[*registry];
            let tags = groups.keys().map(|tag| {
                let mut found = Vec::new();
                collect(tag, groups, numbers, &mut HashSet::new(), &mut found);
                (tag.clone(), found)
            });
            ((*registry).to_owned(), tags.collect())
        });
        Ok(Self(resolved.collect()))
    }

    /// Whether there is such a group.
    pub(crate) fn is_there(&self, registry: &str, group: &str) -> bool {
        let groups = self.0.get(registry);
        groups.is_some_and(|groups| groups.contains_key(group))
    }

    /// Whether a thing is in a group.
    pub(crate) fn has(&self, registry: &str, group: &str, number: i32) -> bool {
        let group = self.0.get(registry).and_then(|groups| groups.get(group));
        group.is_some_and(|group| group.contains(&number))
    }
}

/// The registry and the name of the tag that a file is about. Both may have
/// folders in them.
fn split<'a>(file: &'a str, names: &Names) -> Option<(&'a str, &'a str)> {
    let path = file.strip_prefix(FOLDER)?.strip_suffix(".json")?;
    path.match_indices('/')
        .map(|(at, _)| (&path[..at], &path[at + 1..]))
        .find(|(registry, _)| names.contains_key(*registry))
}

/// Adds all that is in a group, and in the groups within it.
fn collect<'a>(
    tag: &'a str,
    groups: &'a Written,
    numbers: &HashMap<String, i32>,
    seen: &mut HashSet<&'a str>,
    found: &mut Vec<i32>,
) {
    if !seen.insert(tag) {
        return;
    }
    for value in groups.get(tag).into_iter().flatten() {
        if let Some(inner) = value.strip_prefix('#') {
            collect(inner, groups, numbers, seen, found);
        } else if let Some(&number) = numbers.get(value)
            && !found.contains(&number)
        {
            found.push(number);
        }
    }
}
