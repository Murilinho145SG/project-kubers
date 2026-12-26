//! Ranges as unions of intervals, whatever syntax they were written in.

use std::cmp::Ordering;

use thiserror::Error;

use crate::{Scheme, fabric, maven};

/// A range no loader could make sense of.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid version range `{0}`")]
pub struct InvalidRange(pub String);

/// One end of an [`Interval`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    /// The version at this end.
    pub version: String,
    /// Whether that version itself is accepted.
    pub inclusive: bool,
}

/// The versions between two bounds; a missing bound leaves that end open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interval {
    /// The oldest version accepted.
    pub min: Option<Bound>,
    /// The newest version accepted.
    pub max: Option<Bound>,
}

impl Interval {
    pub(crate) const ANY: Self = Self {
        min: None,
        max: None,
    };
}

/// Where a version sits relative to a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// The range accepts it.
    Inside,
    /// It is older than everything the range accepts.
    TooOld,
    /// It is newer than everything the range accepts.
    TooNew,
    /// It falls in a gap, or cannot be ordered against the range.
    Elsewhere,
}

/// The versions a mod accepts of something it depends on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRange {
    scheme: Scheme,
    intervals: Vec<Interval>,
}

impl VersionRange {
    /// The range accepting every version.
    #[must_use]
    pub fn any(scheme: Scheme) -> Self {
        Self {
            scheme,
            intervals: vec![Interval::ANY],
        }
    }

    /// Reads a range written in the scheme's syntax.
    ///
    /// # Errors
    ///
    /// Fails when the text does not follow the syntax.
    pub fn parse(scheme: Scheme, text: &str) -> Result<Self, InvalidRange> {
        match scheme {
            Scheme::Maven => Ok(Self {
                scheme,
                intervals: maven::parse_range(text)?,
            }),
            Scheme::Fabric => Ok(fabric::parse_terms(text)?
                .into_iter()
                .map(|interval| Self {
                    scheme,
                    intervals: vec![interval],
                })
                .fold(Self::any(scheme), |range, term| range.intersection(&term))),
        }
    }

    /// Accepts what either range does. Both must share a scheme.
    #[must_use]
    pub fn union(mut self, other: Self) -> Self {
        self.intervals.extend(other.intervals);
        self
    }

    /// Accepts only what both ranges do. Both must share a scheme.
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self {
        let intervals = self
            .intervals
            .iter()
            .flat_map(|a| other.intervals.iter().filter_map(|b| self.overlap(a, b)))
            .collect();
        Self {
            scheme: self.scheme,
            intervals,
        }
    }

    /// Whether no version can satisfy the range.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    /// Whether the range accepts every version.
    #[must_use]
    pub fn is_any(&self) -> bool {
        self.intervals.contains(&Interval::ANY)
    }

    /// The intervals the range accepts.
    #[must_use]
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    /// Whether the range accepts a version.
    #[must_use]
    pub fn contains(&self, version: &str) -> bool {
        self.placement(version) == Placement::Inside
    }

    /// Tells where a version sits relative to the range.
    #[must_use]
    pub fn placement(&self, version: &str) -> Placement {
        let mut placements = self
            .intervals
            .iter()
            .map(|interval| self.place(version, interval));
        let Some(first) = placements.next() else {
            return Placement::Elsewhere;
        };
        placements.fold(first, |so_far, next| match (so_far, next) {
            (Placement::Inside, _) | (_, Placement::Inside) => Placement::Inside,
            (a, b) if a == b => a,
            _ => Placement::Elsewhere,
        })
    }

    fn place(&self, version: &str, interval: &Interval) -> Placement {
        let against = |bound: &Option<Bound>, outside: Ordering| {
            let Some(bound) = bound else {
                return Some(true);
            };
            let order = self.scheme.compare(version, &bound.version)?;
            Some(order != outside && (bound.inclusive || order.is_ne()))
        };
        match (
            against(&interval.min, Ordering::Less),
            against(&interval.max, Ordering::Greater),
        ) {
            (Some(true), Some(true)) => Placement::Inside,
            (Some(false), Some(_)) => Placement::TooOld,
            (Some(true), Some(false)) => Placement::TooNew,
            _ => Placement::Elsewhere,
        }
    }

    fn overlap(&self, a: &Interval, b: &Interval) -> Option<Interval> {
        let min = self.tighter(a.min.as_ref(), b.min.as_ref(), Ordering::Greater);
        let max = self.tighter(a.max.as_ref(), b.max.as_ref(), Ordering::Less);
        if let (Some(min), Some(max)) = (min, max) {
            match self.scheme.compare(&min.version, &max.version)? {
                Ordering::Less => {}
                Ordering::Equal if min.inclusive && max.inclusive => {}
                _ => return None,
            }
        }
        Some(Interval {
            min: min.cloned(),
            max: max.cloned(),
        })
    }

    fn tighter<'a>(
        &self,
        a: Option<&'a Bound>,
        b: Option<&'a Bound>,
        winner: Ordering,
    ) -> Option<&'a Bound> {
        let (Some(first), Some(second)) = (a, b) else {
            return a.or(b);
        };
        match self.scheme.compare(&first.version, &second.version) {
            Some(Ordering::Equal) if first.inclusive => Some(second),
            Some(order) if order != winner && order.is_ne() => Some(second),
            _ => Some(first),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn maven(text: &str) -> VersionRange {
        VersionRange::parse(Scheme::Maven, text).unwrap()
    }

    fn fabric(text: &str) -> VersionRange {
        VersionRange::parse(Scheme::Fabric, text).unwrap()
    }

    #[test]
    fn maven_orders_versions_as_maven_artifact_does() {
        let ascending = [
            "1.0-alpha1",
            "1.0-beta",
            "1.0-rc1",
            "1.0-SNAPSHOT",
            "1.0",
            "1.0-sp",
            "1.0-xyz",
            "1.0-1",
            "1.0.1",
            "1.9",
            "1.10",
            "21.0.0-beta",
            "21.0.1",
        ];
        for pair in ascending.windows(2) {
            assert_eq!(
                Scheme::Maven.compare(pair[0], pair[1]),
                Some(Ordering::Less),
                "{pair:?}"
            );
        }
        for (a, b) in [
            ("1", "1.0.0"),
            ("1.0-ga", "1"),
            ("1.0a1", "1.0-alpha-1"),
            ("1.01", "1.1"),
        ] {
            assert_eq!(
                Scheme::Maven.compare(a, b),
                Some(Ordering::Equal),
                "{a} {b}"
            );
        }
    }

    #[test]
    fn maven_ranges_follow_their_brackets() {
        assert!(maven("[1.21,1.22)").contains("1.21.1"));
        assert_eq!(maven("[6.0,)").placement("5.1"), Placement::TooOld);
        assert_eq!(
            maven("[1.21,1.21.1)").placement("1.21.1"),
            Placement::TooNew
        );
        assert!(maven("[1.21.1,]").contains("1.30"));
        assert!(maven("[1.21],[1.21.1]").contains("1.21.1"));
        assert_eq!(maven("[1,2),[3,4)").placement("2.5"), Placement::Elsewhere);
    }

    #[test]
    fn a_bare_maven_version_is_only_a_preference() {
        assert!(maven("1.21.1").contains("26.1"));
        assert!(maven("*").contains("0.1"));
    }

    #[test]
    fn broken_ranges_are_refused() {
        for text in ["[1.0", "(1.0)", "[1.0]x"] {
            assert!(VersionRange::parse(Scheme::Maven, text).is_err(), "{text}");
        }
        assert!(VersionRange::parse(Scheme::Fabric, ">=").is_err());
    }

    #[test]
    fn fabric_predicates_follow_their_operators() {
        for (range, inside, outside) in [
            (">=1.21.1 <1.21.2", "1.21.1", "1.21.2"),
            ("~1.20", "1.20.6", "1.21"),
            ("^1.2", "1.9", "2.0"),
            ("1.21.x", "1.21.4", "1.22"),
            ("1.21", "1.21.0", "1.21.1"),
            ("^1.0.0-beta.4", "1.0.0-beta.10", "1.0.0-beta.3"),
            ("~1.21", "1.21.1+build.5", "1.22-alpha"),
        ] {
            assert!(fabric(range).contains(inside), "{range} {inside}");
            assert!(!fabric(range).contains(outside), "{range} {outside}");
        }
        assert!(fabric("*").contains("not a version"));
        assert_eq!(
            fabric(">=1").placement("not a version"),
            Placement::Elsewhere
        );
    }

    #[test]
    fn intersections_keep_what_both_accept() {
        let both = maven("[1,5)").intersection(&maven("[3,)"));
        assert_eq!(both, maven("[3,5)"));
        assert!(maven("[1,2)").intersection(&maven("[2,)")).is_empty());
        assert!(!maven("[1,2]").intersection(&maven("[2,)")).is_empty());
    }
}
