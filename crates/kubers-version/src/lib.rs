//! Versions and version ranges as each mod loader understands them.
//!
//! NeoForge follows Maven's rules and Fabric its own take on semantic
//! versioning. Both kinds of range come down to a union of intervals, so
//! everything above this crate handles one [`VersionRange`].

mod fabric;
mod maven;
mod range;

use std::cmp::Ordering;

pub use range::{Bound, Interval, InvalidRange, Placement, VersionRange};

/// The rules by which versions are ordered and ranges are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    /// Maven's, used by NeoForge: `[1.2,2.0)`.
    Maven,
    /// Fabric's extended semantic versioning: `>=1.2 <2`.
    Fabric,
}

impl Scheme {
    /// Orders two versions, or `None` when the scheme gives them no order:
    /// Fabric lets a version be any text, which then only equals itself.
    #[must_use]
    pub fn compare(self, a: &str, b: &str) -> Option<Ordering> {
        match self {
            Self::Maven => Some(maven::compare(a, b)),
            Self::Fabric => fabric::compare(a, b),
        }
    }
}

/// Orders two runs of decimal digits by value, however long they are.
fn compare_digits(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
    a.len().cmp(&b.len()).then_with(|| a.cmp(b))
}
