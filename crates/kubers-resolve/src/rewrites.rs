//! Mods that change what other mods declare while the loader reads them.
//!
//! They do it in code, which cannot be told from their manifests, so the
//! ones known are listed here.

use kubers_core::{ModId, Waiver};

struct Rewrite {
    /// The mod whose code does it.
    by: &'static str,
    /// The mod whose dependencies it removes.
    of: &'static str,
    /// The dependencies removed.
    on: &'static [&'static str],
}

const REWRITES: [Rewrite; 1] = [
    // Runs Iris on Embeddium, which Iris itself refuses, asking for Sodium.
    Rewrite {
        by: "monocle",
        of: "iris",
        on: &["sodium", "embeddium"],
    },
];

/// The dependencies that no longer count with the mods present.
pub(crate) fn waivers(is_present: impl Fn(&ModId) -> bool) -> Vec<Waiver> {
    REWRITES
        .iter()
        .filter(|rewrite| is_present(&ModId::new(rewrite.by)))
        .flat_map(|rewrite| {
            rewrite.on.iter().map(|on| Waiver {
                of: ModId::new(rewrite.of),
                on: ModId::new(*on),
            })
        })
        .collect()
}
