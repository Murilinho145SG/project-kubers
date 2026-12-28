//! Decides whether a set of mods can run together and, when it cannot,
//! boils the failures down to their root causes.
//!
//! Failures are grouped by what is at fault, not by who complains: a
//! library fifteen mods lack is one problem, and the mods that only stop
//! because those fifteen do are counted, never listed as errors.

mod fabric_api;
mod platform;
mod rewrites;
mod selection;

use std::collections::{BTreeMap, HashSet, VecDeque};

use kubers_core::{
    Demand, Dependency, DependencyKind, Diagnosis, Environment, ForeignJar, Loader, Mod, ModFolder,
    ModId, ModRef, Platform, Problem, Remedy, Waiver, Warning,
};
use kubers_version::{Placement, VersionRange};

use crate::selection::Selection;

/// A mod naming a range of versions, by its place in the selection.
struct Ask<'a> {
    by: usize,
    range: &'a VersionRange,
}

/// Chooses which of the mods found load: one of each, the newest.
#[must_use]
pub fn select(mods: Vec<Mod>, environment: &Environment) -> Vec<Mod> {
    Selection::new(mods, environment).0.into_mods()
}

/// Whether no mod asks for another version of the loader that it is made for.
#[must_use]
pub fn accept(mods: &[Mod], loader: Loader, version: &str) -> bool {
    let own = mods.iter().filter(|each| each.loader == loader);
    let mut asks = own.flat_map(|each| &each.dependencies).filter(|asked| {
        let is_needed = matches!(
            asked.kind,
            DependencyKind::Required | DependencyKind::Optional
        );
        is_needed && platform::named(&asked.id, loader) == Some(Platform::Loader(loader))
    });
    asks.all(|asked| asked.range.contains(version))
}

/// Checks the mods of a folder against each other and the game.
#[must_use]
pub fn diagnose(folder: ModFolder, environment: &Environment) -> Diagnosis {
    let ModFolder {
        mut mods,
        foreign,
        unreadable,
        not_mods,
    } = folder;
    fabric_api::ask_by_name(&mut mods, environment);
    let (selection, duplicates) = Selection::new(mods, environment);
    let mut waivers = rewrites::waivers(|id| selection.find(id).is_some());
    waivers.extend_from_slice(&environment.waivers);
    let checker = Checker {
        selection: &selection,
        environment,
        waivers,
    };

    let (mut problems, mut warnings) = checker.check_mods(foreign);
    problems.extend(unreadable.into_iter().map(Problem::Unreadable));
    problems.sort_by_key(|problem| std::cmp::Reverse(damage(problem)));
    warnings.extend(duplicates);
    warnings.extend(not_mods.into_iter().map(|file| Warning::NotAMod { file }));

    Diagnosis {
        checked: selection.mods().len(),
        problems,
        warnings,
    }
}

/// How many mods a problem takes down.
fn damage(problem: &Problem) -> usize {
    match problem {
        Problem::Missing {
            demands, blocked, ..
        }
        | Problem::WrongVersion {
            demands, blocked, ..
        }
        | Problem::WrongPlatform {
            demands, blocked, ..
        } => demands.len() + blocked,
        Problem::ForeignLoader {
            needed_by, blocked, ..
        } => needed_by.len() + blocked,
        Problem::Incompatible { .. } | Problem::Unreadable(_) => 1,
    }
}

struct Checker<'a> {
    selection: &'a Selection,
    environment: &'a Environment,
    waivers: Vec<Waiver>,
}

impl<'a> Checker<'a> {
    fn check_mods(&self, foreign: Vec<ForeignJar>) -> (Vec<Problem>, Vec<Warning>) {
        let mut missing: BTreeMap<&ModId, Vec<Ask<'a>>> = BTreeMap::new();
        let mut installed: BTreeMap<usize, Vec<Ask<'a>>> = BTreeMap::new();
        let mut on_platform: Vec<(Platform, Vec<Ask<'a>>)> = Vec::new();
        let mut problems = Vec::new();
        let mut warnings = Vec::new();

        for (by, dependency) in self.dependencies() {
            let ask = Ask {
                by,
                range: &dependency.range,
            };
            let loader = self.selection.mods()[by].loader;
            if platform::is_unchecked(&dependency.id, loader) {
                continue;
            }
            if let Some(platform) = platform::named(&dependency.id, loader) {
                let accepted = platform::accepts(platform, self.environment, &dependency.range);
                if needs(dependency) && !accepted {
                    match on_platform.iter_mut().find(|(known, _)| *known == platform) {
                        Some((_, asks)) => asks.push(ask),
                        None => on_platform.push((platform, vec![ask])),
                    }
                }
                continue;
            }
            let found = self.selection.find(&dependency.id);
            let clashes = |with: usize| {
                with != by
                    && dependency
                        .range
                        .contains(&self.selection.mods()[with].version)
            };
            match (&dependency.kind, found) {
                (DependencyKind::Required, None) => {
                    missing.entry(&dependency.id).or_default().push(ask);
                }
                (DependencyKind::Required | DependencyKind::Optional, Some(target)) => {
                    installed.entry(target).or_default().push(ask);
                }
                (DependencyKind::Incompatible { reason }, Some(with)) if clashes(with) => {
                    problems.push(Problem::Incompatible {
                        by: self.selection.reference(by),
                        with: self.selection.reference(with),
                        reason: reason.clone(),
                    });
                }
                (DependencyKind::Discouraged, Some(with)) if clashes(with) => {
                    warnings.push(Warning::Discouraged {
                        by: self.selection.reference(by),
                        with: self.selection.reference(with),
                    });
                }
                _ => {}
            }
        }

        // What a jar for another loader would have brought is not missing:
        // the jar is the cause.
        for jar in foreign {
            let asks: Vec<_> = jar
                .ids
                .iter()
                .filter_map(|id| missing.remove(id))
                .flatten()
                .collect();
            problems.push(Problem::ForeignLoader {
                jar,
                installed: self.environment.loader,
                needed_by: self.references(&asks),
                blocked: self.blocked(&asks),
            });
        }
        problems.extend(missing.into_iter().map(|(id, asks)| Problem::Missing {
            id: id.clone(),
            remedy: remedy(&asks),
            blocked: self.blocked(&asks),
            demands: self.demands(&asks),
        }));
        problems.extend(
            installed
                .into_iter()
                .filter_map(|(target, asks)| self.check_version(target, asks)),
        );
        problems.extend(
            on_platform
                .iter()
                .map(|(platform, asks)| self.wrong_platform(*platform, asks)),
        );
        (problems, warnings)
    }

    /// What every mod names that counts on the side being started.
    fn dependencies(&self) -> impl Iterator<Item = (usize, &'a Dependency)> {
        let side = self.environment.side;
        self.selection
            .mods()
            .iter()
            .enumerate()
            .flat_map(move |(by, each)| {
                each.dependencies
                    .iter()
                    .filter(move |dependency| dependency.side.is_none_or(|only| only == side))
                    .filter(move |dependency| !self.is_waived(&each.id, &dependency.id))
                    .map(move |dependency| (by, dependency))
            })
    }

    fn is_waived(&self, of: &ModId, on: &ModId) -> bool {
        self.waivers
            .iter()
            .any(|waiver| waiver.of == *of && waiver.on == *on)
    }

    fn check_version(&self, target: usize, asks: Vec<Ask<'a>>) -> Option<Problem> {
        let version = &self.selection.mods()[target].version;
        let placement = asks
            .iter()
            .map(|ask| ask.range.placement(version))
            .filter(|placement| *placement != Placement::Inside)
            .reduce(|a, b| if a == b { a } else { Placement::Elsewhere })?;

        let remedy = remedy(&asks);
        let refusing: Vec<_> = asks
            .into_iter()
            .filter(|ask| match remedy {
                Remedy::Install(_) => !ask.range.contains(version),
                Remedy::NoneFits => !ask.range.is_any(),
            })
            .collect();
        Some(Problem::WrongVersion {
            installed: self.selection.reference(target),
            placement,
            blocked: self.blocked(&refusing),
            demands: self.demands(&refusing),
            remedy,
        })
    }

    fn wrong_platform(&self, platform: Platform, asks: &[Ask<'_>]) -> Problem {
        Problem::WrongPlatform {
            platform,
            installed: platform::version(platform, self.environment).to_owned(),
            demands: self.demands(asks),
            blocked: self.blocked(asks),
        }
    }

    fn demands(&self, asks: &[Ask<'_>]) -> Vec<Demand> {
        asks.iter()
            .map(|ask| Demand {
                by: self.selection.reference(ask.by),
                range: ask.range.clone(),
            })
            .collect()
    }

    fn references(&self, asks: &[Ask<'_>]) -> Vec<ModRef> {
        asks.iter()
            .map(|ask| self.selection.reference(ask.by))
            .collect()
    }

    /// Counts the mods that need the ones asking, directly or through
    /// others, without being among them.
    fn blocked(&self, asks: &[Ask<'_>]) -> usize {
        let mut stopped: HashSet<_> = asks.iter().map(|ask| ask.by).collect();
        let direct = stopped.len();
        let mut queue: VecDeque<_> = stopped.iter().copied().collect();
        while let Some(target) = queue.pop_front() {
            for (by, dependency) in self.dependencies() {
                if dependency.kind == DependencyKind::Required
                    && self.selection.find(&dependency.id) == Some(target)
                    && stopped.insert(by)
                {
                    queue.push_back(by);
                }
            }
        }
        stopped.len() - direct
    }
}

/// Whether the mod stops when the dependency is there in a wrong version.
fn needs(dependency: &Dependency) -> bool {
    matches!(
        dependency.kind,
        DependencyKind::Required | DependencyKind::Optional
    )
}

fn remedy(asks: &[Ask<'_>]) -> Remedy {
    asks.iter()
        .map(|ask| ask.range.clone())
        .reduce(|all, range| all.intersection(&range))
        .filter(|range| !range.is_empty())
        .map_or(Remedy::NoneFits, Remedy::Install)
}

#[cfg(test)]
mod tests;
