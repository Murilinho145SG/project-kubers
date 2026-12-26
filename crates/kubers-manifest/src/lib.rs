//! What a Fabric mod says of itself, understood the way Fabric Loader does,
//! for all the crates that read it.

use kubers_core::{DependencyKind, Mod};
use kubers_version::{Scheme, VersionRange};
use serde::de::DeserializeOwned;

/// Where a Fabric mod's manifest is in its jar.
pub const PATH: &str = "fabric.mod.json";

/// Mixin has changed its ways over time, and goes on with the old ones for
/// mods made back then. How old a mod is shows in the Fabric Loader it asks
/// for: each of these brought the ways of a version of Mixin.
const MIXIN_SINCE: [(&str, &str); 8] = [
    ("0-", "0.9.2"),
    ("0.12.0-", "0.10.0"),
    ("0.16.0", "0.14.0"),
    ("0.17.3", "0.16.5"),
    ("0.18.4", "0.17.0"),
    ("0.19.0", "0.17.1"),
    ("0.19.4", "0.17.4"),
    ("0.20.0", "0.17.5"),
];

/// Reads a manifest.
///
/// # Errors
///
/// Fails when it is not JSON, even by Fabric's standards, or not of the type
/// asked for.
pub fn parse<T: DeserializeOwned>(text: &str) -> serde_json::Result<T> {
    serde_json::from_str(&escape_controls(text))
}

/// The version of Mixin whose ways a mod was made for.
#[must_use]
pub fn mixin_version(each: &Mod) -> &'static str {
    let loaders = each
        .dependencies
        .iter()
        .filter(|dependency| {
            dependency.kind == DependencyKind::Required
                && matches!(
                    dependency.id.as_str(),
                    "fabricloader" | "fabric-loader" | "fabric_loader"
                )
        })
        .map(|dependency| dependency.range.clone())
        .reduce(|all, range| all.intersection(&range));
    let Some(loaders) = loaders else {
        return MIXIN_SINCE[0].1;
    };
    let accepts_older_than = |loader: &str| {
        VersionRange::parse(Scheme::Fabric, &format!("<{loader}"))
            .is_ok_and(|older| !loaders.intersection(&older).is_empty())
    };
    MIXIN_SINCE
        .iter()
        .rev()
        .find(|(loader, _)| !accepts_older_than(loader))
        .unwrap_or(&MIXIN_SINCE[0])
        .1
}

/// Escapes line breaks and tabs inside strings: JSON forbids them, but
/// Fabric's parser lets them through and mods in the wild rely on it.
fn escape_controls(json: &str) -> String {
    let mut escaped = String::with_capacity(json.len());
    let (mut in_string, mut after_backslash) = (false, false);
    for character in json.chars() {
        match character {
            '\n' if in_string => escaped.push_str("\\n"),
            '\r' if in_string => escaped.push_str("\\r"),
            '\t' if in_string => escaped.push_str("\\t"),
            _ => escaped.push(character),
        }
        if character == '"' && !after_backslash {
            in_string = !in_string;
        }
        after_backslash = character == '\\' && !after_backslash;
    }
    escaped
}

#[cfg(test)]
mod tests {
    use kubers_core::{Dependency, Loader, ModId, Source};

    use super::*;

    fn asking_for(loader: Option<&str>) -> Mod {
        Mod {
            id: ModId::new("a"),
            name: "A".into(),
            version: "1".into(),
            loader: Loader::Fabric,
            source: Source {
                file: "a.jar".into(),
                inside: Vec::new(),
            },
            provides: Vec::new(),
            dependencies: loader
                .map(|range| Dependency {
                    id: ModId::new("fabricloader"),
                    range: VersionRange::parse(Scheme::Fabric, range).unwrap(),
                    kind: DependencyKind::Required,
                    side: None,
                })
                .into_iter()
                .collect(),
            side: None,
        }
    }

    #[test]
    fn the_loader_a_mod_asks_for_tells_its_mixin() {
        for (loader, mixin) in [
            (None, "0.9.2"),
            (Some("*"), "0.9.2"),
            (Some(">=0.11.3"), "0.9.2"),
            (Some(">=0.12.0"), "0.10.0"),
            (Some(">0.18.0"), "0.16.5"),
            (Some(">=0.18.4"), "0.17.0"),
            (Some(">=0.19.5"), "0.17.4"),
            (Some(">=0.21"), "0.17.5"),
        ] {
            assert_eq!(mixin_version(&asking_for(loader)), mixin, "{loader:?}");
        }
    }

    #[test]
    fn line_breaks_in_texts_are_let_through() {
        let read: String = parse("\"a\nb\"").unwrap();
        assert_eq!(read, "a\nb");
    }
}
