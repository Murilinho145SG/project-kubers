//! Which loaders a jar is made for, and the reader for each.

use kubers_core::{Dependency, DependencyKind, Loader, ModId, Source};
use kubers_version::VersionRange;

use crate::archive::{Archive, JarError};
use crate::{Declared, fabric, neoforge};

/// Where each loader looks for a jar's manifest.
const PATHS: [(Loader, &str); 4] = [
    (Loader::Fabric, fabric::PATH),
    (Loader::Forge, neoforge::FORGE_PATH),
    (Loader::NeoForge, neoforge::PATH),
    (Loader::Quilt, "quilt.mod.json"),
];

/// What one jar says of itself, not of the ones inside it.
#[derive(Debug, Default)]
pub(crate) struct JarManifest {
    pub(crate) declared: Declared,
    pub(crate) brings_language: bool,
    /// Whether the loader takes it for something other than a mod.
    pub(crate) is_library: bool,
}

/// The loaders a jar has a manifest for.
pub(crate) fn loaders(archive: &Archive) -> Vec<Loader> {
    PATHS
        .iter()
        .filter(|(_, path)| archive.contains(path))
        .map(|(loader, _)| *loader)
        .collect()
}

/// Reads what a jar declares for a loader, which may be nothing.
pub(crate) fn read(
    archive: &mut Archive,
    source: &Source,
    loader: Loader,
) -> Result<JarManifest, JarError> {
    match loader {
        Loader::Fabric => fabric::read(archive, source),
        Loader::NeoForge => neoforge::read(archive, source, neoforge::PATH),
        Loader::Forge => neoforge::read(archive, source, neoforge::FORGE_PATH),
        // Quilt's own format is only recognized, to tell it apart.
        Loader::Quilt => Ok(JarManifest::default()),
    }
}

/// A need for any version of something, on either side.
pub(crate) fn requirement(id: &str, loader: Loader) -> Dependency {
    Dependency {
        id: ModId::new(id),
        range: VersionRange::any(loader.scheme()),
        kind: DependencyKind::Required,
        side: None,
    }
}
