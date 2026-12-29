//! From what a crash report says to who is behind it.

pub(crate) mod linkage;
mod suspects;

use std::collections::BTreeMap;

use kubers_core::{ClassHolders, Crash, Culprit, Finding, Mod, ModId, Side, Source};

use crate::libraries;
use crate::report::{CrashReport, LoadingIssue};
use crate::throwable::Throwable;

/// Works out what a crash report means, given the mods in the folder, who
/// holds the classes the report names (its [`CrashReport::classes`]) and what
/// crashed: a player's game or a server.
#[must_use]
pub fn explain(report: &CrashReport, mods: &[Mod], holders: &ClassHolders, side: Side) -> Crash {
    let evidence = Evidence {
        mods,
        holders,
        ran: &report.mods,
        side,
    };
    let mut findings = Vec::new();
    for issue in &report.issues {
        merge(&mut findings, evidence.loading_issue(issue, report));
    }
    if findings.is_empty()
        && let Some(finding) = evidence.runtime_error(report)
    {
        findings.push(finding);
    }
    // The first cause says the most.
    let technical = report.chain.last().map(|error| {
        let message = error.message.lines().next().unwrap_or_default();
        format!("{}: {message}", error.kind)
            .trim_end_matches([':', ' '])
            .to_owned()
    });
    Crash {
        technical: technical.filter(|_| report.issues.is_empty()),
        findings,
    }
}

/// Adds a finding, joining it to one with the same cause.
fn merge(findings: &mut Vec<Finding>, new: Finding) {
    for known in findings.iter_mut() {
        let (into, from) = match (known, &new) {
            (
                Finding::MissingLibrary {
                    library: a,
                    used_by: into,
                    ..
                },
                Finding::MissingLibrary {
                    library: b,
                    used_by: from,
                    ..
                },
            ) if a == b => (into, from),
            (
                Finding::OtherPlatformVersion {
                    platform: a,
                    mods: into,
                },
                Finding::OtherPlatformVersion {
                    platform: b,
                    mods: from,
                },
            ) if a == b => (into, from),
            (
                Finding::OtherModVersion {
                    with: a,
                    mods: into,
                },
                Finding::OtherModVersion {
                    with: b,
                    mods: from,
                },
            ) if a == b => (into, from),
            (Finding::ClientOnly { mods: into }, Finding::ClientOnly { mods: from }) => {
                (into, from)
            }
            // Once a mod failed, its later errors only follow from that.
            (Finding::FailedToLoad { by: a, .. }, Finding::FailedToLoad { by: b, .. })
                if a == b =>
            {
                return;
            }
            _ => continue,
        };
        for each in from {
            if !into.contains(each) {
                into.push(each.clone());
            }
        }
        return;
    }
    findings.push(new);
}

/// What is known besides the report itself.
struct Evidence<'a> {
    mods: &'a [Mod],
    holders: &'a ClassHolders,
    /// The mods that ran, which may be gone by now.
    ran: &'a BTreeMap<String, String>,
    side: Side,
}

impl Evidence<'_> {
    fn culprit(&self, id: &str) -> Option<Culprit> {
        self.mods
            .iter()
            .find(|each| each.id.as_str() == id)
            .map(|each| Culprit {
                id: each.id.clone(),
                name: each.name.clone(),
                source: Some(Source::clone(&each.source)),
            })
            .or_else(|| {
                Some(Culprit {
                    id: ModId::new(id),
                    name: self.ran.get(id)?.clone(),
                    source: None,
                })
            })
    }

    fn loading_issue(&self, issue: &LoadingIssue, report: &CrashReport) -> Finding {
        let by = self.culprit(&issue.id).unwrap_or_else(|| Culprit {
            id: ModId::new(&issue.id),
            name: issue.name.clone(),
            source: None,
        });
        // A mod may only be the first to run into what is not its doing.
        let causes = || issue.errors.iter().rev();
        if let Some(finding) = causes()
            .find_map(|error| environment_error(error, report))
            .or_else(|| causes().find_map(|error| self.failed_mixin(error)))
            .or_else(|| causes().find_map(|error| self.mismatch(error, &by)))
        {
            return finding;
        }
        if let Some(finding) = unmet(&issue.message, &by) {
            return finding;
        }
        let message = match issue.errors.last() {
            Some(error) => format!("{}: {}", error.short_kind(), error.message),
            None => issue.message.clone(),
        };
        Finding::FailedToLoad { by, message }
    }

    /// Explains code asking for something that is not there.
    fn mismatch(&self, error: &Throwable, by: &Culprit) -> Option<Finding> {
        let class = linkage::missing_class(error)?;
        let mods = vec![by.clone()];
        if self.side == Side::Server && libraries::is_client_only(&class) {
            return Some(Finding::ClientOnly { mods });
        }
        if let Some(platform) = libraries::platform(&class) {
            return Some(Finding::OtherPlatformVersion { platform, mods });
        }
        match self.holders.get(&class) {
            Some(found) if found.holder.id == by.id => None,
            Some(found) => Some(Finding::OtherModVersion {
                with: (&found.holder).into(),
                mods,
            }),
            None => {
                let known = libraries::known(&class);
                let package = class
                    .rsplit_once('.')
                    .map_or(class.as_str(), |(package, _)| package);
                Some(Finding::MissingLibrary {
                    library: known.unwrap_or(package).to_owned(),
                    is_known: known.is_some(),
                    used_by: mods,
                })
            }
        }
    }

    fn runtime_error(&self, report: &CrashReport) -> Option<Finding> {
        // From the first cause outwards, since it is what set off the rest.
        let causes = || report.chain.iter().rev();
        causes()
            .find_map(|error| environment_error(error, report))
            .or_else(|| causes().find_map(|error| self.failed_mixin(error)))
            .or_else(|| {
                let named = causes().find_map(|error| self.built_with_another(error));
                let by = named.or_else(|| {
                    causes().find_map(|error| self.running(&error.frames).into_iter().next())
                });
                by.and_then(|by| causes().find_map(|error| self.mismatch(error, &by)))
            })
            .or_else(|| self.broken_thing(report.thing.as_deref()?))
            .or_else(|| causes().find_map(|error| self.suspect(&error.frames)))
            .or_else(|| causes().find_map(|error| self.changed_game_code(&error.frames)))
    }

    /// The mod that an error itself says does not fit.
    fn built_with_another(&self, error: &Throwable) -> Option<Culprit> {
        let class = linkage::built_with_another(error)?;
        let holder = self.holders.get(&class).filter(|found| found.has_class);
        holder.map(|found| (&found.holder).into()).or_else(|| {
            // Only the stack trace tells whose class it is when the mod is gone.
            let mut frames = error.frames.iter();
            let own = frames.find(|frame| frame.class == class)?;
            self.culprit(own.module.as_deref()?)
        })
    }

    fn failed_mixin(&self, error: &Throwable) -> Option<Finding> {
        if !error.kind.starts_with("org.spongepowered.asm.mixin") {
            return None;
        }
        let (_, after) = error.message.split_once(" from mod ")?;
        let id = after.split([' ', ']', ',', '-', ':', '\n']).next()?;
        Some(Finding::FailedMixin {
            by: self.culprit(id)?,
        })
    }

    fn broken_thing(&self, thing: &str) -> Option<Finding> {
        let by = self.culprit(thing.split_once(':')?.0)?;
        Some(Finding::BrokenThing {
            thing: thing.to_owned(),
            by,
        })
    }
}

/// Reads the loader's words for a dependency that is not met:
///
/// ```text
/// Mod waystones requires balm 21.0.39 or above
/// Currently, balm is not installed
/// ```
fn unmet(message: &str, by: &Culprit) -> Option<Finding> {
    let (need, now) = message.split_once('\n')?;
    let (_, need) = need.split_once(" requires ")?;
    let (id, version) = need.split_once(' ')?;
    let now = now
        .strip_prefix("Currently, ")?
        .strip_prefix(id)?
        .strip_prefix(" is ")?;
    Some(Finding::TooOldOrMissing {
        id: ModId::new(id),
        at_least: version.strip_suffix(" or above")?.to_owned(),
        installed: (now != "not installed").then(|| now.to_owned()),
        needed_by: by.clone(),
    })
}

/// Explains errors that are about the player's setup, not about any mod.
fn environment_error(error: &Throwable, report: &CrashReport) -> Option<Finding> {
    match error.short_kind() {
        "OutOfMemoryError" => ["Java heap space", "GC overhead limit exceeded"]
            .iter()
            .any(|kind| error.message.starts_with(kind))
            .then_some(Finding::OutOfMemory {
                limit: report.memory_limit,
            }),
        // … (class file version 69.0), this version … recognizes … up to 65.0
        "UnsupportedClassVersionError" => {
            let (_, after) = error.message.split_once("class file version ")?;
            let version: u32 = after.split(['.', ')']).next()?.parse().ok()?;
            // Class files have been numbered 44 ahead of Java since Java 1.
            Some(Finding::OldJava {
                needed: version.checked_sub(44)?,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
