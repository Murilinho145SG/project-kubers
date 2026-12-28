//! kubers' own new versions, for the launcher to install.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use kubers_launcher::{Answer, Failure, Job, Newer, Way};
use kubers_update::{DOWNLOADS, Next, Release, Updates};

use super::fail;
use crate::game::mention;

/// How far a new version has come.
pub(super) struct Update {
    updates: Updates,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    found: Option<Release>,
    file: Option<PathBuf>,
    next: Option<Next>,
}

impl Update {
    pub(super) fn new(updates: Updates) -> Self {
        Self {
            updates,
            state: Mutex::default(),
        }
    }

    pub(super) fn newer(&self) -> Answer<Option<Newer>> {
        let newer = self.updates.newer().map_err(fail)?;
        let told = newer.as_ref().map(|release| Newer {
            version: release.version.to_string(),
            page: DOWNLOADS.to_owned(),
            way: if !self.updates.can_install(release) {
                Way::ByHand
            } else if self.updates.was_tried(release) {
                Way::Asked
            } else {
                Way::Alone
            },
        });
        self.with(|state| state.found = newer);
        Ok(told)
    }

    pub(super) fn fetch(&self, job: &Job) -> Answer<()> {
        let release = self.with(|state| state.found.clone());
        let release = release.ok_or(Failure::NotUpdated)?;
        let file = self.updates.fetch(&release, &job.progress);
        let file = mention(file.map_err(Into::into)).ok_or(Failure::NotUpdated)?;
        self.with(|state| state.file = Some(file));
        Ok(())
    }

    pub(super) fn install(&self) -> Answer<()> {
        let (release, file) = self.with(|state| (state.found.clone(), state.file.clone()));
        let (release, file) = release.zip(file).ok_or(Failure::NotUpdated)?;
        let next = self.updates.install_file(&release, &file);
        let next = mention(next.map_err(Into::into)).ok_or(Failure::NotUpdated)?;
        self.with(|state| state.next = Some(next));
        Ok(())
    }

    /// What takes over once the launcher has ended, if anything does.
    pub(super) fn next(&self) -> Option<Next> {
        self.with(|state| state.next.take())
    }

    fn with<T>(&self, act: impl FnOnce(&mut State) -> T) -> T {
        act(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
