//! Fabric's API, which mods depend on in more than one way.

use std::collections::HashSet;

use kubers_core::{Dependency, DependencyKind, Environment, Loader, Mod, ModId};
use kubers_version::VersionRange;

/// Has the mods that cannot run without Fabric's API ask for it by its name.
///
/// It comes as one download made of some forty mods, and a mod may ask for
/// just the one it uses. That one cannot be downloaded, and without the API
/// every single one of them would look like a cause of its own.
///
/// Beside `NeoForge`'s mods, Fabric's all need the port of the API, whether
/// they say so or not: it has what every mod counts on.
pub(crate) fn ask_by_name(mods: &mut [Mod], environment: &Environment) {
    let is_guest = environment
        .guest
        .as_ref()
        .is_some_and(|guest| guest.loader == Loader::Fabric);
    let api = ModId::new(if is_guest { "fabric_api" } else { "fabric-api" });
    let present: HashSet<ModId> = mods
        .iter()
        .flat_map(|each| [&each.id].into_iter().chain(&each.provides))
        .cloned()
        .collect();

    for each in mods {
        if each.loader != Loader::Fabric {
            continue;
        }
        let mut asked = is_guest.then_some(None);
        each.dependencies.retain(|dependency| {
            let is_missing_part = dependency.kind == DependencyKind::Required
                && is_part(&dependency.id)
                && !present.contains(&dependency.id);
            if is_missing_part {
                asked.get_or_insert(dependency.side);
            }
            !is_missing_part
        });
        let asks_already = each
            .dependencies
            .iter()
            .any(|dependency| dependency.id == api && dependency.kind == DependencyKind::Required);
        if let Some(side) = asked.filter(|_| !asks_already) {
            each.dependencies.push(Dependency {
                id: api.clone(),
                range: VersionRange::any(each.loader.scheme()),
                kind: DependencyKind::Required,
                side,
            });
        }
    }
}

/// Whether a mod is one of those the API is made of, which are called like
/// `fabric-networking-api-v1`, or `fabric_networking_api_v1` to `NeoForge`.
fn is_part(id: &ModId) -> bool {
    let id = id.as_str().replace('_', "-");
    let is_versioned = id.rsplit_once("-v").is_some_and(|(_, version)| {
        !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
    });
    id == "fabric-api-base"
        // Named like one, but someone else's.
        || id.starts_with("fabric-") && is_versioned && id != "fabric-permissions-api-v0"
}
