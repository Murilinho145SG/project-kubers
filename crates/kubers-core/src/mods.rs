use std::fmt;

use kubers_version::VersionRange;

use crate::{Loader, Side};

/// The identifier a mod is known by to others, such as `create`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModId(String);

impl ModId {
    /// Takes an identifier as a manifest writes it.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The identifier as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Where a mod was found.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Source {
    /// The jar in the mods folder.
    pub file: String,
    /// The way to the mod when it came inside that jar, which may take
    /// several jars, each inside the one before. Empty for the jar itself.
    pub inside: Vec<String>,
}

impl Source {
    /// Whether the mod came inside a jar rather than being the jar itself.
    #[must_use]
    pub fn is_bundled(&self) -> bool {
        !self.inside.is_empty()
    }
}

/// How a mod relates to another one it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyKind {
    /// It does not run without it.
    Required,
    /// It runs without it, but not with a version out of range.
    Optional,
    /// It does not run beside it.
    Incompatible {
        /// Why, in the author's words.
        reason: Option<String>,
    },
    /// It runs beside it, but its author advises against it.
    Discouraged,
}

/// Another mod, or part of the game, that a mod names in its manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// What it names.
    pub id: ModId,
    /// The versions concerned.
    pub range: VersionRange,
    /// How the two relate.
    pub kind: DependencyKind,
    /// The only side this holds on, or `None` for both.
    pub side: Option<Side>,
}

/// A mod, as its manifest describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mod {
    /// Its identifier.
    pub id: ModId,
    /// The name players know it by.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The loader it is read as a mod for.
    pub loader: Loader,
    /// Where it was found.
    pub source: Source,
    /// Other identifiers it answers to.
    pub provides: Vec<ModId>,
    /// What it names in its manifest.
    pub dependencies: Vec<Dependency>,
    /// The only side it runs on, or `None` for both.
    pub side: Option<Side>,
}

/// A jar whose mods are all for loaders other than the one installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForeignJar {
    /// The jar's file name.
    pub file: String,
    /// The loaders it works with.
    pub loaders: Vec<Loader>,
    /// The mods it would have brought, when their manifest could be read.
    pub ids: Vec<ModId>,
}

/// A jar that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableJar {
    /// The jar's file name.
    pub file: String,
    /// What went wrong, for those who can use it.
    pub reason: String,
}

/// Everything found in a mods folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModFolder {
    /// The mods for the loaders that load any, bundled ones included.
    pub mods: Vec<Mod>,
    /// The jars made for other loaders.
    pub foreign: Vec<ForeignJar>,
    /// The jars that could not be read.
    pub unreadable: Vec<UnreadableJar>,
    /// The jars that hold no mod at all.
    pub not_mods: Vec<String>,
}
