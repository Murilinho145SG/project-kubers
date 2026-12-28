//! The releases of NeoForge that kubers uses.
//!
//! They are fixed here, with their checksums, instead of looked up: the
//! player gets what kubers was tried with, and nothing else can slip in.
//!
//! A game has several where a later one took something away that mods in use
//! were built with. The oldest comes first.

#[derive(Debug)]
pub(crate) struct Release {
    pub(crate) minecraft: &'static str,
    pub(crate) version: &'static str,
    /// The installer's checksum. It holds those of all the other files.
    pub(crate) sha256: &'static str,
}

pub(crate) const RELEASES: [Release; 5] = [
    Release {
        minecraft: "26.1.2",
        version: "26.1.2.130",
        sha256: "69f726f2cb88755cb2a3d1dfb1cd36639594e511af00e5e242ed79122a29723f",
    },
    Release {
        minecraft: "26.2",
        version: "26.2.0.95",
        sha256: "2805c5c90a31223815979aa9feaaf7fb3a1859d5c09cdd8d6c8a14442ab6f2a8",
    },
    Release {
        minecraft: "26.3",
        version: "26.3.0.119",
        sha256: "59c2e0cc29382afba2935f8314e42d5f4ce8b22b361a7ed27a15cedcd21a7309",
    },
    // The last one before its permissions changed, which Xaero's Minimap uses.
    Release {
        minecraft: "26.4.1",
        version: "26.4.1.3-beta",
        sha256: "cde49dded59b0f2171ab636d43683f862991487a36c917c94c1c3c43b16f46f2",
    },
    Release {
        minecraft: "26.4.1",
        version: "26.4.1.7-beta",
        sha256: "48b18a9dc94dc87e201bd9b8f3db4207efe09640c05c321e8ce7d0b87014c2df",
    },
];

pub(crate) fn find(version: &str) -> Option<&'static Release> {
    RELEASES.iter().find(|release| release.version == version)
}

impl Release {
    pub(crate) fn installer(&self) -> String {
        let version = self.version;
        format!(
            "https://maven.neoforged.net/releases/net/neoforged/neoforge/{version}/\
             neoforge-{version}-installer.jar"
        )
    }
}
