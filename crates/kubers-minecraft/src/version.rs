//! What Mojang writes about a version of the game.

use std::collections::HashMap;
use std::env::consts::{ARCH, OS};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct Manifest {
    pub(crate) versions: Vec<Listed>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Listed {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) kind: String,
    pub(crate) url: String,
    pub(crate) sha1: String,
    pub(crate) release_time: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Version {
    pub(crate) id: String,
    #[serde(rename = "type")]
    pub(crate) kind: String,
    pub(crate) release_time: String,
    pub(crate) main_class: String,
    pub(crate) libraries: Vec<Library>,
    pub(crate) downloads: Downloads,
    pub(crate) asset_index: File,
    #[serde(rename = "javaVersion")]
    pub(crate) java: Option<JavaVersion>,
    pub(crate) arguments: Option<Arguments>,
    /// How versions before 1.13 have them.
    pub(crate) minecraft_arguments: Option<String>,
    pub(crate) logging: Option<Logging>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Downloads {
    pub(crate) client: File,
    pub(crate) server: Option<File>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct File {
    pub(crate) id: Option<String>,
    pub(crate) path: Option<String>,
    pub(crate) sha1: String,
    pub(crate) size: u64,
    pub(crate) url: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct JavaVersion {
    pub(crate) component: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Logging {
    pub(crate) client: Option<ClientLogging>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ClientLogging {
    pub(crate) argument: String,
    pub(crate) file: File,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Library {
    pub(crate) downloads: LibraryDownloads,
    #[serde(default)]
    pub(crate) rules: Vec<Rule>,
    /// Which of the classifiers has the code for each system, before 1.19.
    #[serde(default)]
    pub(crate) natives: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct LibraryDownloads {
    pub(crate) artifact: Option<File>,
    #[serde(default)]
    pub(crate) classifiers: HashMap<String, File>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Arguments {
    pub(crate) game: Vec<Argument>,
    pub(crate) jvm: Vec<Argument>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Argument {
    Always(String),
    Sometimes { rules: Vec<Rule>, value: Values },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Values {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Deserialize)]
pub(crate) struct Rule {
    action: Action,
    os: Option<System>,
    /// Things such as a demo, none of which kubers has.
    features: Option<HashMap<String, bool>>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Allow,
    Disallow,
}

#[derive(Debug, Deserialize)]
struct System {
    name: Option<String>,
    arch: Option<String>,
}

/// Mojang's name for this system.
pub(crate) fn system() -> &'static str {
    match OS {
        "macos" => "osx",
        other => other,
    }
}

/// The last rule that fits decides; without rules everything is allowed.
pub(crate) fn allows(rules: &[Rule]) -> bool {
    let fits = |rule: &&Rule| {
        let is_here = rule.os.as_ref().is_none_or(|os| {
            os.name.as_ref().is_none_or(|name| name == system())
                && os.arch.as_ref().is_none_or(|wanted| wanted == ARCH)
        });
        is_here && rule.features.is_none()
    };
    let last = rules.iter().rfind(fits);
    last.map_or(rules.is_empty(), |rule| rule.action == Action::Allow)
}

impl Argument {
    pub(crate) fn values(&self) -> &[String] {
        match self {
            Self::Sometimes { rules, .. } if !allows(rules) => &[],
            Self::Always(value)
            | Self::Sometimes {
                value: Values::One(value),
                ..
            } => std::slice::from_ref(value),
            Self::Sometimes {
                value: Values::Many(values),
                ..
            } => values,
        }
    }
}

impl Library {
    /// The library itself, and the code for this system that has to be
    /// unpacked.
    pub(crate) fn files(&self) -> (Option<&File>, Option<&File>) {
        if !allows(&self.rules) {
            return (None, None);
        }
        let native = self.natives.get(system()).and_then(|name| {
            self.downloads
                .classifiers
                .get(&name.replace("${arch}", "64"))
        });
        (self.downloads.artifact.as_ref(), native)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(text: &str) -> Vec<Rule> {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn rules_tell_what_belongs_to_this_system() {
        let here = system();
        assert!(allows(&[]));
        let only = format!(r#"[{{"action":"allow","os":{{"name":"{here}"}}}}]"#);
        assert!(allows(&rules(&only)));
        let but =
            format!(r#"[{{"action":"allow"}},{{"action":"disallow","os":{{"name":"{here}"}}}}]"#);
        assert!(!allows(&rules(&but)));
        assert!(!allows(&rules(
            r#"[{"action":"allow","os":{"name":"amiga"}}]"#
        )));
        let demo = r#"[{"action":"allow","features":{"is_demo_user":true}}]"#;
        assert!(!allows(&rules(demo)));
    }
}
