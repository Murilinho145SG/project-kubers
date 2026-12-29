//! Reads the crash reports Minecraft writes.

use std::collections::{BTreeMap, BTreeSet};

use crate::explain::linkage;
use crate::throwable::{Throwable, indent};

/// A mod the loader reports as failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LoadingIssue {
    pub(crate) id: String,
    pub(crate) name: String,
    /// The loader's words, on one or more lines.
    pub(crate) message: String,
    /// The errors behind it, down to the first cause.
    pub(crate) errors: Vec<Throwable>,
}

/// What the game said about its crash.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CrashReport {
    pub(crate) chain: Vec<Throwable>,
    pub(crate) issues: Vec<LoadingIssue>,
    /// The entity or block being updated, such as `create:deployer`.
    pub(crate) thing: Option<String>,
    /// The mods that ran, by id, with their names.
    pub(crate) mods: BTreeMap<String, String>,
    /// The memory the game was allowed, in mebibytes.
    pub(crate) memory_limit: Option<u64>,
}

impl CrashReport {
    /// Reads a file of the `crash-reports` folder.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let text = text.replace("\r\n", "\n");
        let (error, details) = text
            .split_once("A detailed walkthrough")
            .unwrap_or((&text, ""));
        let error = error
            .split_once("\nDescription: ")
            .map_or(error, |(_, after)| after);
        // The description's own line comes first.
        let error = error.split_once('\n').map_or("", |(_, after)| after);

        let chain = Throwable::parse_chain(error);
        let mut issues = chain
            .first()
            .map_or_default(|top| listed_issues(&top.message));
        issues.extend(sectioned_issues(details));
        issues.extend(entrypoint_issues(error));
        Self {
            thing: thing(details),
            mods: listed_mods(details),
            memory_limit: value(details, "Memory: ").and_then(memory_limit),
            chain,
            issues,
        }
    }

    /// Reads the error that ended the game out of what it printed, for when
    /// it stopped before it could write a report.
    #[must_use]
    pub fn parse_output(output: &str) -> Option<Self> {
        let after_name = || {
            let start = output.rfind("Exception in thread \"")?;
            output[start..].splitn(3, '"').nth(2)
        };
        // MultiMC and the launchers grown from it catch the error themselves.
        let after_launcher = || Some(output.rsplit_once("Exception caught from launcher.")?.1);
        let error = after_launcher().or_else(after_name)?;
        let chain = Throwable::parse_chain(error);
        (!chain.is_empty()).then(|| Self {
            chain,
            issues: entrypoint_issues(error),
            ..Self::default()
        })
    }

    /// The classes worth looking for in the mods, by name with dots.
    #[must_use]
    pub fn classes(&self) -> BTreeSet<String> {
        let errors = self
            .chain
            .iter()
            .chain(self.issues.iter().flat_map(|issue| &issue.errors));
        errors
            .flat_map(|error| {
                let used = error.frames.iter().map(|frame| frame.class.clone());
                used.chain(linkage::missing_class(error))
                    .chain(linkage::built_with_another(error))
            })
            .collect()
    }
}

/// Reads the issues newer loaders list in the error's message:
///
/// ```text
/// - More Culling (moreculling) has failed to load correctly
///   java.lang.NoClassDefFoundError: some/Class
/// ```
fn listed_issues(message: &str) -> Vec<LoadingIssue> {
    let mut issues: Vec<LoadingIssue> = Vec::new();
    for line in message.lines().map(str::trim) {
        if let Some(entry) = line.strip_prefix("- ") {
            let Some((name, rest)) = entry.split_once(" (") else {
                continue;
            };
            let Some((id, message)) = rest.split_once(')') else {
                continue;
            };
            issues.push(LoadingIssue {
                id: id.to_owned(),
                name: name.to_owned(),
                message: message.trim().to_owned(),
                errors: Vec::new(),
            });
        } else if let Some(issue) = issues.last_mut().filter(|issue| issue.errors.is_empty()) {
            issue.errors.extend(Throwable::headline(line));
        }
    }
    issues
}

/// Reads the issues older loaders give a section each:
/// `-- Mod loading issue for: speedlight --`.
fn sectioned_issues(details: &str) -> Vec<LoadingIssue> {
    details
        .split("\n-- ")
        .filter_map(|section| {
            let (id, body) = section
                .strip_prefix("Mod loading issue for: ")?
                .split_once(" --")?;
            // The message goes on until the next detail.
            let message = body.split_once("Failure message: ")?.1;
            let message = message
                .split_once("\n\tMod version: ")
                .map_or(message, |(text, _)| text);
            let message: Vec<_> = message
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect();
            // kubers starts Fabric's mods beside NeoForge's, which then takes
            // it for the one that failed.
            let id = body.lines().find_map(entrypoint_owner).unwrap_or(id);
            Some(LoadingIssue {
                id: id.to_owned(),
                name: id.to_owned(),
                message: message.join("\n"),
                errors: value(body, "Exception message: ")
                    .and_then(Throwable::headline)
                    .into_iter()
                    .collect(),
            })
        })
        .collect()
}

/// Reads the mods that Fabric, or kubers in its place, could not start. The
/// others that failed too are listed along with the first:
///
/// ```text
/// Could not execute entrypoint stage 'main' due to errors, provided by 'jei' at 'some.Class'!
/// ```
fn entrypoint_issues(error: &str) -> Vec<LoadingIssue> {
    let lines: Vec<_> = error.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let (_, message) = line.split_once("Could not execute entrypoint stage ")?;
            let id = entrypoint_owner(line)?;
            let within = lines[index + 1..]
                .iter()
                .take_while(|each| each.is_empty() || indent(each) >= indent(line));
            let whole: Vec<_> = [line.trim_start().trim_start_matches("Suppressed: ")]
                .into_iter()
                .chain(within.copied())
                .collect();
            let mut errors = Throwable::parse_chain(&whole.join("\n"));
            // The first only says which mod it was.
            errors.drain(..errors.len().min(1));
            Some(LoadingIssue {
                id: id.to_owned(),
                name: id.to_owned(),
                message: message.to_owned(),
                errors,
            })
        })
        .collect()
}

/// The mod that a line says could not be started.
fn entrypoint_owner(line: &str) -> Option<&str> {
    let (_, message) = line.split_once("Could not execute entrypoint stage ")?;
    let (_, by) = message.split_once(" provided by '")?;
    Some(by.split_once('\'')?.0)
}

/// Reads the mods that NeoForge says were there, a line each:
///
/// ```text
/// jade.jar     |Jade     |jade     |1.0     |Manifest: NOSIGNATURE
/// ```
fn listed_mods(details: &str) -> BTreeMap<String, String> {
    let (_, list) = details.split_once("Mod List:").unwrap_or_default();
    let lines = list.lines().skip(1).take_while(|line| line.contains('|'));
    let mods = lines.filter_map(|line| {
        let mut parts = line.split('|').map(str::trim).skip(1);
        let (name, id) = (parts.next()?, parts.next()?);
        Some((id.to_owned(), name.to_owned()))
    });
    mods.collect()
}

/// Finds what was being updated when an entity or block broke the game.
fn thing(details: &str) -> Option<String> {
    let (_, entity) = details
        .split_once("-- Entity being ticked --")
        .or_else(|| details.split_once("-- Block entity being ticked --"))?;
    let named = value(entity, "Entity Type: ").or_else(|| value(entity, "Name: "))?;
    let name = named.split([' ', '/']).next()?;
    name.contains(':').then(|| name.to_owned())
}

fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix(key))
}

/// Reads the last figure of `… / 4362076160 bytes (4160 MiB) up to 16777216000 bytes (16000 MiB)`.
fn memory_limit(memory: &str) -> Option<u64> {
    let (_, limit) = memory.rsplit_once('(')?;
    limit.strip_suffix(" MiB)")?.trim().parse().ok()
}
