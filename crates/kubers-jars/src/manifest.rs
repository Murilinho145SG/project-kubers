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
        Loader::NeoForge | Loader::Forge => neoforge::read(archive, source, loader),
        // Quilt's own format is only recognized, to tell it apart.
        Loader::Quilt => Ok(JarManifest::default()),
    }
}

/// The loader to read a jar for, out of the ones whose mods load: the first
/// it is made for.
pub(crate) fn choose(archive: &Archive, among: &[Loader]) -> Loader {
    let made_for = loaders(archive);
    let fitting = among.iter().find(|loader| made_for.contains(loader));
    // Jars with no manifest at all can still be libraries of the installed
    // loader, or bring some.
    *fitting.unwrap_or(&among[0])
}

/// The loaders to read the jars inside of one for. The installed loader
/// takes care of its own mods, and does not know the guest's.
pub(crate) fn inside(around: Loader, among: &[Loader]) -> &[Loader] {
    if around == among[0] {
        &among[..1]
    } else {
        among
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
