//! The parts of the game mods depend on as if they were mods.

use kubers_core::{Environment, Loader, ModId, Platform};
use kubers_version::VersionRange;

/// The part of the game an identifier stands for, to a mod for `loader`.
pub(crate) fn named(id: &ModId, loader: Loader) -> Option<Platform> {
    match (id.as_str(), loader) {
        ("minecraft", _) => Some(Platform::Minecraft),
        ("neoforge", Loader::NeoForge) | ("fabricloader" | "fabric_loader", Loader::Fabric) => {
            Some(Platform::Loader(loader))
        }
        _ => None,
    }
}

/// Whether an identifier stands for something the loader brings whose
/// version cannot be known without starting the game.
pub(crate) fn is_unchecked(id: &ModId, loader: Loader) -> bool {
    loader == Loader::Fabric && matches!(id.as_str(), "java" | "mixinextras")
}

pub(crate) fn version(platform: Platform, environment: &Environment) -> &str {
    match platform {
        Platform::Minecraft => &environment.minecraft,
        Platform::Loader(loader) => environment.version_of(loader).unwrap_or_default(),
    }
}

pub(crate) fn accepts(platform: Platform, environment: &Environment, range: &VersionRange) -> bool {
    range.contains(version(platform, environment))
        || stand_in(platform, environment).is_some_and(|version| range.contains(version))
}

/// The older version the loader also passes for. Minecraft 1.21.1 only
/// fixed 1.21, so NeoForge lets mods made for either run on it (its
/// `VersionSupportMatrix`).
fn stand_in(platform: Platform, environment: &Environment) -> Option<&'static str> {
    match (environment.loader, environment.minecraft.as_str(), platform) {
        (Loader::NeoForge, "1.21.1", Platform::Minecraft) => Some("1.21"),
        (Loader::NeoForge, "1.21.1", Platform::Loader(_)) => Some("21.0.166"),
        _ => None,
    }
}
