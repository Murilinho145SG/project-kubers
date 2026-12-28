//! Which mods of a site an instance has already, so that nobody is offered them
//! again. Their files tell, which takes a moment to find out.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kubers_core::Site;

use crate::jobs::{Asked, Wake};
use crate::{Answer, Backend};

#[derive(Default)]
pub(super) struct Installed(HashMap<(PathBuf, Site), Known>);

#[derive(Default)]
struct Known {
    /// What is known so far. It stays while it is found out again.
    ids: Option<HashSet<String>>,
    is_fresh: bool,
    asked: Option<Asked<Answer<Vec<String>>>>,
}

impl Installed {
    /// Tells whether an instance has a mod, or nothing while that is not known.
    pub(super) fn has(&self, folder: &Path, site: Site, id: &str) -> Option<bool> {
        Some(self.of(folder, site)?.contains(id))
    }

    /// All the mods that an instance has, once that is known.
    pub(super) fn of(&self, folder: &Path, site: Site) -> Option<&HashSet<String>> {
        self.0.get(&(folder.to_owned(), site))?.ids.as_ref()
    }

    /// Keeps what is known up to date, while it is on the screen.
    pub(super) fn follow(
        &mut self,
        folder: &Path,
        site: Site,
        backend: &Arc<dyn Backend>,
        wake: &Wake,
    ) {
        let known = self.0.entry((folder.to_owned(), site)).or_default();
        if !known.is_fresh {
            known.is_fresh = true;
            let (backend, folder) = (backend.clone(), folder.to_owned());
            let ask = move || backend.installed(&folder, site);
            known.asked = Some(Asked::new(wake, ask));
        }
        match known.asked.take().map(Asked::take) {
            Some(Ok(Ok(ids))) => known.ids = Some(ids.into_iter().collect()),
            // Mods can be installed all the same, and what the site has
            // against it is told where they are searched.
            Some(Ok(Err(_))) => {
                known.ids.get_or_insert_default();
            }
            Some(Err(asked)) => known.asked = Some(asked),
            None => {}
        }
    }

    /// Adds one that was just installed.
    pub(super) fn add(&mut self, folder: PathBuf, site: Site, id: String) {
        let known = self.0.entry((folder, site)).or_default();
        known.ids.get_or_insert_default().insert(id);
    }

    /// Has it found out again, for the files may have changed.
    pub(super) fn refresh(&mut self) {
        for known in self.0.values_mut() {
            known.is_fresh = false;
        }
    }
}
