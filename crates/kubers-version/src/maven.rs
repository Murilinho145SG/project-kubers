//! Maven's version order and range syntax, following `ComparableVersion`
//! and `VersionRange` of maven-artifact, which NeoForge uses.

use std::cmp::Ordering;

use crate::compare_digits;
use crate::range::{Bound, Interval, InvalidRange};

/// Known qualifiers in ascending order; the empty one is the release itself.
const QUALIFIERS: [&str; 7] = ["alpha", "beta", "milestone", "rc", "snapshot", "", "sp"];
const RELEASE: usize = 5;

#[derive(Debug)]
enum Item {
    Number(String),
    Text(String),
    List(Vec<Item>),
}

impl Item {
    fn number(digits: &str) -> Self {
        Self::Number(digits.trim_start_matches('0').to_owned())
    }

    fn text(text: &str, before_digit: bool) -> Self {
        let text = match text {
            "a" if before_digit => "alpha",
            "b" if before_digit => "beta",
            "m" if before_digit => "milestone",
            "ga" | "final" | "release" => "",
            "cr" => "rc",
            other => other,
        };
        Self::Text(text.to_owned())
    }

    /// Whether the item says nothing, as the last zero of `1.0`.
    fn is_null(&self) -> bool {
        match self {
            Self::Number(text) | Self::Text(text) => text.is_empty(),
            Self::List(items) => items.is_empty(),
        }
    }

    /// Orders the item against a version that ended before it.
    fn compare_to_nothing(&self) -> Ordering {
        match self {
            Self::Number(digits) if digits.is_empty() => Ordering::Equal,
            Self::Number(_) => Ordering::Greater,
            Self::Text(text) => qualifier_rank(text).cmp(&(RELEASE, "")),
            Self::List(items) => items
                .iter()
                .map(Self::compare_to_nothing)
                .find(|order| order.is_ne())
                .unwrap_or(Ordering::Equal),
        }
    }

    fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => compare_digits(a, b),
            (Self::Text(a), Self::Text(b)) => qualifier_rank(a).cmp(&qualifier_rank(b)),
            (Self::List(a), Self::List(b)) => compare_lists(a, b),
            (Self::Number(_), _) | (Self::List(_), Self::Text(_)) => Ordering::Greater,
            (Self::Text(_), _) | (Self::List(_), Self::Number(_)) => Ordering::Less,
        }
    }
}

/// Unknown qualifiers come after every known one, in alphabetical order.
fn qualifier_rank(text: &str) -> (usize, &str) {
    QUALIFIERS
        .iter()
        .position(|known| *known == text)
        .map_or((QUALIFIERS.len(), text), |rank| (rank, ""))
}

fn compare_lists(a: &[Item], b: &[Item]) -> Ordering {
    (0..a.len().max(b.len()))
        .map(|index| match (a.get(index), b.get(index)) {
            (Some(a), Some(b)) => a.compare(b),
            (Some(a), None) => a.compare_to_nothing(),
            (None, Some(b)) => b.compare_to_nothing().reverse(),
            (None, None) => Ordering::Equal,
        })
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

fn parse(version: &str) -> Vec<Item> {
    let version = version.to_lowercase();
    // Each list nests in the one before it, so they are kept side by side
    // and folded at the end.
    let mut lists = vec![Vec::new()];
    let mut token = String::new();
    let mut in_digits = false;

    for character in version.chars() {
        let is_digit = character.is_ascii_digit();
        if character == '.' || character == '-' {
            push(&mut lists, take_token(&mut token, in_digits, false));
            if character == '-' {
                lists.push(Vec::new());
            }
            continue;
        }
        if !token.is_empty() && is_digit != in_digits {
            push(&mut lists, take_token(&mut token, in_digits, is_digit));
            lists.push(Vec::new());
        }
        in_digits = is_digit;
        token.push(character);
    }
    if !token.is_empty() {
        push(&mut lists, take_token(&mut token, in_digits, false));
    }

    let mut inner: Option<Vec<Item>> = None;
    while let Some(mut list) = lists.pop() {
        if let Some(inner) = inner.take() {
            list.push(Item::List(inner));
        }
        normalize(&mut list);
        inner = Some(list);
    }
    inner.unwrap_or_default()
}

fn push(lists: &mut [Vec<Item>], item: Item) {
    if let Some(list) = lists.last_mut() {
        list.push(item);
    }
}

fn take_token(token: &mut String, in_digits: bool, before_digit: bool) -> Item {
    let token = std::mem::take(token);
    if token.is_empty() || in_digits {
        Item::number(&token)
    } else {
        Item::text(&token, before_digit)
    }
}

/// Drops the trailing items that say nothing, so `1.0-x` equals `1-x`.
fn normalize(list: &mut Vec<Item>) {
    for index in (0..list.len()).rev() {
        if list[index].is_null() {
            list.remove(index);
        } else if !matches!(list[index], Item::List(_)) {
            break;
        }
    }
}

pub(crate) fn compare(a: &str, b: &str) -> Ordering {
    compare_lists(&parse(a), &parse(b))
}

/// Reads a range such as `[1.0,2.0)`. A bare version is only a preference
/// to Maven and accepts any version.
pub(crate) fn parse_range(text: &str) -> Result<Vec<Interval>, InvalidRange> {
    let invalid = || InvalidRange(text.to_owned());
    let mut rest = text.trim();
    let mut intervals = Vec::new();

    while rest.starts_with(['[', '(']) {
        let end = rest.find([']', ')']).ok_or_else(invalid)?;
        let (open, close) = (rest.starts_with('['), rest[end..].starts_with(']'));
        let body = &rest[1..end];
        let bound = |version: &str, inclusive| {
            let version = version.trim();
            (!version.is_empty()).then(|| Bound {
                version: version.to_owned(),
                inclusive,
            })
        };
        intervals.push(match body.split_once(',') {
            Some((min, max)) => Interval {
                min: bound(min, open),
                max: bound(max, close),
            },
            None if open && close && !body.trim().is_empty() => Interval {
                min: bound(body, true),
                max: bound(body, true),
            },
            None => return Err(invalid()),
        });
        rest = rest[end + 1..].trim_start();
        rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
    }

    match (intervals.is_empty(), rest.is_empty()) {
        (false, true) => Ok(intervals),
        (false, false) => Err(invalid()),
        (true, _) => Ok(vec![Interval::ANY]),
    }
}
