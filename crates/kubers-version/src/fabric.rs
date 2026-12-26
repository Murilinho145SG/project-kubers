//! Fabric's version order and predicates, following Fabric Loader's
//! `SemanticVersionImpl` and `VersionPredicateParser`.

use std::cmp::Ordering;

use crate::compare_digits;
use crate::range::{Bound, Interval, InvalidRange};

/// A semantic version with any number of components.
struct Semantic<'a> {
    components: Vec<&'a str>,
    prerelease: Option<&'a str>,
}

impl<'a> Semantic<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        let text = text
            .split_once('+')
            .map_or(text, |(version, _build)| version);
        let (numbers, prerelease) = match text.split_once('-') {
            Some((numbers, prerelease)) => (numbers, Some(prerelease)),
            None => (text, None),
        };
        let components: Vec<_> = numbers.split('.').collect();
        components
            .iter()
            .all(|component| is_number(component))
            .then_some(Self {
                components,
                prerelease,
            })
    }

    fn component(&self, index: usize) -> &str {
        self.components.get(index).copied().unwrap_or("0")
    }
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

pub(crate) fn compare(a: &str, b: &str) -> Option<Ordering> {
    let (Some(left), Some(right)) = (Semantic::parse(a), Semantic::parse(b)) else {
        return (a == b).then_some(Ordering::Equal);
    };
    // Missing components count as zero: 1.2 is 1.2.0.
    let numbers = (0..left.components.len().max(right.components.len()))
        .map(|index| compare_digits(left.component(index), right.component(index)))
        .find(|order| order.is_ne());
    Some(numbers.unwrap_or_else(|| compare_prereleases(left.prerelease, right.prerelease)))
}

fn compare_prereleases(a: Option<&str>, b: Option<&str>) -> Ordering {
    let (a, b) = match (a, b) {
        (Some(a), Some(b)) => (a, b),
        // A version with a prerelease comes before the release.
        (a, b) => return a.is_none().cmp(&b.is_none()),
    };
    let mut left = a.split('.').filter(|part| !part.is_empty());
    let mut right = b.split('.').filter(|part| !part.is_empty());
    loop {
        let order = match (left.next(), right.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => Ordering::Less,
            (Some(_), None) => Ordering::Greater,
            (Some(a), Some(b)) => match (is_number(a), is_number(b)) {
                (true, true) => compare_digits(a, b),
                (true, false) => Ordering::Less,
                (false, true) => Ordering::Greater,
                (false, false) => a.cmp(b),
            },
        };
        if order.is_ne() {
            return order;
        }
    }
}

/// Reads one predicate, whose space-separated terms must all hold, as the
/// interval each term stands for.
pub(crate) fn parse_terms(text: &str) -> Result<Vec<Interval>, InvalidRange> {
    text.split_whitespace()
        .map(|term| parse_term(term).ok_or_else(|| InvalidRange(text.to_owned())))
        .collect()
}

fn parse_term(term: &str) -> Option<Interval> {
    if term == "*" {
        return Some(Interval::ANY);
    }
    let (operator, version) = [">=", "<=", ">", "<", "=", "~", "^"]
        .into_iter()
        .find_map(|operator| Some((operator, term.strip_prefix(operator)?)))
        .unwrap_or(("=", term));
    if version.is_empty() {
        return None;
    }
    let at = |inclusive| {
        Some(Bound {
            version: version.to_owned(),
            inclusive,
        })
    };
    Some(match operator {
        ">=" => Interval {
            min: at(true),
            max: None,
        },
        "<=" => Interval {
            min: None,
            max: at(true),
        },
        ">" => Interval {
            min: at(false),
            max: None,
        },
        "<" => Interval {
            min: None,
            max: at(false),
        },
        "~" => Interval {
            min: at(true),
            max: Some(next_after(version, 2)?),
        },
        "^" => Interval {
            min: at(true),
            max: Some(next_after(version, 1)?),
        },
        _ => match wildcard_prefix(version) {
            Some("") => Interval::ANY,
            Some(prefix) => Interval {
                min: Some(Bound {
                    version: format!("{prefix}-"),
                    inclusive: true,
                }),
                max: Some(next_after(prefix, prefix.split('.').count())?),
            },
            None => Interval {
                min: at(true),
                max: at(true),
            },
        },
    })
}

/// What comes before the wildcard in `1.2.x`: `1.2`.
fn wildcard_prefix(version: &str) -> Option<&str> {
    let is_wildcard = |part: &str| matches!(part, "x" | "X" | "*");
    let mut length = 0;
    for part in version.split('.') {
        if is_wildcard(part) {
            return Some(version[..length].trim_end_matches('.'));
        }
        length += part.len() + 1;
    }
    None
}

/// The first version whose leading `kept` components differ: for `1.2.3`
/// and two components, `1.3-`, which comes before every 1.3 prerelease.
fn next_after(version: &str, kept: usize) -> Option<Bound> {
    let mut components = Semantic::parse(version)?.components;
    components.resize(kept, "0");
    let last = components
        .pop()?
        .parse::<u64>()
        .ok()?
        .checked_add(1)?
        .to_string();
    components.push(&last);
    Some(Bound {
        version: format!("{}-", components.join(".")),
        inclusive: false,
    })
}
