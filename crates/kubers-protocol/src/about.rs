use std::fmt;

use serde::{Deserialize, Serialize};

/// What a player needs to know of a server to join it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// What the server is called.
    pub name: String,
    /// Its version of Minecraft, such as `26.1.2`.
    pub minecraft: String,
    /// The mods that players need too.
    pub mods: Vec<ModFile>,
}

/// The file of a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModFile {
    /// What it is called in the mods folder.
    pub name: FileName,
    /// Its SHA-1, in small letters.
    pub sha1: String,
    /// Its size in bytes.
    pub size: u64,
    /// Where players get it.
    pub origin: Origin,
}

/// Where players get a mod.
///
/// Mods in Java can do anything to a player's computer, so a server never
/// hands them out itself. Those of kubers run shut in, and may come from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// A site that knows the file by its checksum.
    Site,
    /// The server.
    Server,
}

/// The name of a file, which cannot lead out of its folder on any system.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FileName(String);

impl FileName {
    /// Takes a name, unless it is more than that.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        let is_odd = |letter: char| letter.is_control() || r#"/\:*?"<>|"#.contains(letter);
        let is_fine = !name.is_empty()
            && name.len() <= 255
            && !name.starts_with('.')
            // Windows drops these, and would find another file.
            && !name.ends_with(['.', ' '])
            && !name.contains(is_odd);
        is_fine.then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for FileName {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        Self::new(&name).ok_or_else(|| format!("{name:?} is not the name of a file"))
    }
}

impl From<FileName> for String {
    fn from(name: FileName) -> Self {
        name.0
    }
}

impl fmt::Display for FileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_cannot_name_files_outside_of_the_mods_folder() {
        for name in ["sodium-0.8.jar", "Meu Mod [26.1].krs", "a..b.jar"] {
            let read: FileName = serde_json::from_value(name.into()).unwrap();
            assert_eq!(read.as_str(), name);
        }
        let bad = [
            "",
            ".",
            "..",
            "../x.jar",
            "/etc/x",
            r"..\x.jar",
            "C:x.jar",
            ".hidden",
            "x.jar.",
            "x\n.jar",
        ];
        for name in bad {
            let read: Result<FileName, _> = serde_json::from_value(name.into());
            assert!(read.is_err(), "{name:?}");
        }
    }
}
