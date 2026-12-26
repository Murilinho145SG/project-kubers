//! Reading blame out of a stack trace.

use std::collections::BTreeSet;

use kubers_core::{Culprit, DependencyKind, Finding};

use super::Evidence;
use crate::frame::Frame;
use crate::libraries;

/// With this many mods relying on it, a mod is taken for a library.
const DEPENDENTS_OF_A_LIBRARY: usize = 3;

/// How far from the error the game's code still has to do with it.
const NEARBY_FRAMES: usize = 5;

impl Evidence<'_> {
    /// The mods whose code was running, the one that broke first.
    pub(super) fn running(&self, frames: &[Frame]) -> Vec<Culprit> {
        let mut running: Vec<Culprit> = Vec::new();
        for each in frames.iter().filter_map(|frame| self.owner(frame)) {
            if !running.contains(&each) {
                running.push(each);
            }
        }
        running
    }

    fn owner(&self, frame: &Frame) -> Option<Culprit> {
        if let Some(by) = frame.added_by() {
            return self.culprit(by);
        }
        if libraries::platform(&frame.class).is_some() {
            return None;
        }
        let holder = self
            .holders
            .get(&frame.class)
            .filter(|found| found.has_class);
        holder
            .map(|found| Culprit::from(&found.holder))
            .or_else(|| self.culprit(frame.module.as_deref()?))
    }

    /// Blames the mod the error surfaced in, unless it is a library: those
    /// break when used wrongly, so the blame goes to the mod using it.
    pub(super) fn suspect(&self, frames: &[Frame]) -> Option<Finding> {
        let mut running = self.running(frames).into_iter();
        let surfaced = running.next()?;
        if self.is_library(&surfaced)
            && let Some(user) = running.find(|each| !self.is_library(each))
        {
            return Some(Finding::Suspect {
                main: user,
                surfaced_in: Some(surfaced),
            });
        }
        Some(Finding::Suspect {
            main: surfaced,
            surfaced_in: None,
        })
    }

    fn is_library(&self, culprit: &Culprit) -> bool {
        let dependents: BTreeSet<_> = self
            .mods
            .iter()
            .filter(|each| {
                each.dependencies.iter().any(|dependency| {
                    dependency.id == culprit.id && dependency.kind == DependencyKind::Required
                })
            })
            .map(|each| &each.id)
            .collect();
        dependents.len() >= DEPENDENTS_OF_A_LIBRARY
    }

    /// Names the mods that changed the game's code the error happened in.
    pub(super) fn changed_game_code(&self, frames: &[Frame]) -> Option<Finding> {
        let mut by: Vec<Culprit> = Vec::new();
        let ids = frames
            .iter()
            .take(NEARBY_FRAMES)
            .flat_map(|frame| &frame.changed_by);
        for each in ids.filter_map(|id| self.culprit(id)) {
            if !by.contains(&each) {
                by.push(each);
            }
        }
        (!by.is_empty()).then_some(Finding::ChangedGameCode { by })
    }
}
