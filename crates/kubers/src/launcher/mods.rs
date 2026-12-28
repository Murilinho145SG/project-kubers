//! The mods of an instance: listing, checking and installing them.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use kubers_core::{Help, Loader, ModFolder, Problem, Side, Site};
use kubers_launcher::{Answer, ByHand, Failure, Job, ModFile, Stage, Told};
use kubers_library::Instance;
use kubers_market::Target;
use kubers_net::Download;

use super::{Desk, fail};
use crate::game::OWN_FOLDER;
use crate::setup::help;
use crate::{detect, diagnose};

/// Reads mods of either kind, whatever loader would run them.
pub(super) fn read(folder: &Path) -> Answer<ModFolder> {
    let guest = Some(Loader::Fabric);
    kubers_jars::read_folder(folder, Loader::NeoForge, guest).map_err(fail)
}

impl Desk {
    pub(super) fn list_mods(&self, folder: &Path) -> Answer<Vec<ModFile>> {
        let instance = self.library.open(folder).map_err(fail)?;
        let files = instance.mods().map_err(fail)?;
        let paths: Vec<_> = files.iter().map(|file| file.path.clone()).collect();
        let about = kubers_jars::about(&paths).into_iter();
        let told = about.map(|about| {
            about.map(|about| Told {
                name: about.name,
                version: about.version,
                author: about.author,
                text: about.text,
                loaders: about.loaders,
                minecraft: about
                    .minecraft
                    .map(|range| kubers_report::versions(&range, self.language)),
            })
        });
        let files = files.into_iter().zip(told).map(|(file, about)| ModFile {
            about,
            file: file.name,
            path: file.path,
            is_on: file.is_on,
        });
        Ok(files.collect())
    }

    /// Checks the mods as `kubers run` will.
    pub(super) fn check(&self, folder: &Path) -> Answer<Option<String>> {
        let instance = self.library.open(folder).map_err(fail)?;
        if !instance.mods().map_err(fail)?.iter().any(|each| each.is_on) {
            return Ok(None);
        }
        let mods = kubers_instance::mods_folder(folder);
        let environment = match detect(&mods, Side::Client) {
            Ok(environment) => environment,
            Err(error) => {
                let reason = format!("{error:#}");
                let report = kubers_report::render_not_loaded(&reason, self.language);
                return Ok(Some(report));
            }
        };
        let diagnosis = diagnose(&mods, &environment).map_err(fail)?;
        let report = kubers_report::render(&diagnosis, &environment, self.language);
        Ok((!diagnosis.problems.is_empty()).then_some(report))
    }

    /// The game that mods are wanted for.
    pub(super) fn target(&self, folder: &Path) -> Answer<Target> {
        let instance = self.library.open(folder).map_err(fail)?;
        let minecraft = instance.about.minecraft.clone();
        let mods = instance.game().join("mods");
        let loaders = match help(&minecraft) {
            Help::LoadsFabric => vec![Loader::Fabric],
            // The first mods decide, for only one kind can be loaded.
            Help::LoadsEither if mods.is_dir() => {
                let mut needed = kubers_jars::needed_loaders(&mods).map_err(fail)?;
                needed.truncate(1);
                if needed.is_empty() {
                    needed = vec![Loader::NeoForge, Loader::Fabric];
                }
                needed
            }
            _ => vec![Loader::NeoForge, Loader::Fabric],
        };
        Ok(Target { minecraft, loaders })
    }

    /// Opens an instance whose mods the player may change.
    pub(super) fn unlocked(&self, folder: &Path) -> Answer<Instance> {
        let instance = self.library.open(folder).map_err(fail)?;
        if instance.about.is_locked {
            return Err(Failure::Locked);
        }
        Ok(instance)
    }

    /// Installs a mod and what it needs, also what the others need beside it.
    pub(super) fn install_mod(
        &self,
        folder: &Path,
        site: Site,
        id: &str,
        job: &Job,
    ) -> Answer<Vec<ByHand>> {
        self.unlocked(folder)?;
        let mut by_hand = self.add_mod(folder, site, id, job)?;
        by_hand.extend(self.bring_port(folder, job)?);
        Ok(by_hand)
    }

    /// Gets the port of Fabric's API when that is missing: as soon as one mod
    /// is for `NeoForge`, Fabric's own does not run any more. Not even a locked
    /// instance goes without.
    pub(super) fn bring_port(&self, folder: &Path, job: &Job) -> Answer<Vec<ByHand>> {
        let mods = kubers_instance::mods_folder(folder);
        // Where nothing can load the mods, the check says so.
        let Ok(environment) = detect(&mods, Side::Client) else {
            return Ok(Vec::new());
        };
        if environment.guest.is_none() {
            return Ok(Vec::new());
        }
        let diagnosis = diagnose(&mods, &environment).map_err(fail)?;
        let is_missing = diagnosis.problems.iter().any(
            |problem| matches!(problem, Problem::Missing { id, .. } if id.as_str() == "fabric_api"),
        );
        if !is_missing {
            return Ok(Vec::new());
        }
        let (site, id) = kubers_market::fabric_api();
        self.add_mod(folder, site, id, job)
    }

    /// Adds a mod and what it needs. The mod takes the place of an older file
    /// of its own; what it needs is only added when it is not there.
    fn add_mod(&self, folder: &Path, site: Site, id: &str, job: &Job) -> Answer<Vec<ByHand>> {
        job.enter(Stage::Mods);
        let instance = self.library.open(folder).map_err(fail)?;
        let target = self.target(folder)?;
        let files = self.market.files(site, id, &target).map_err(fail)?;
        let game = instance.game();
        let mods = game.join("mods");
        fs::create_dir_all(&mods).map_err(fail)?;
        // Beside the mods first, for only the files tell which mods they are.
        let new = game.join(OWN_FOLDER);
        fs::create_dir_all(&new).map_err(fail)?;
        let new = tempfile::tempdir_in(new).map_err(fail)?;

        let mut downloads = Vec::new();
        let mut by_hand = Vec::new();
        let wanted = files.first().map(|file| file.file.clone());
        for file in files {
            match file.url {
                Some(url) => downloads.push(Download {
                    url,
                    path: new.path().join(&file.file),
                    sha1: file.sha1,
                    size: Some(file.size),
                }),
                None => by_hand.push(ByHand {
                    name: file.name,
                    page: file.page,
                    path: mods.join(&file.file),
                    sha1: file.sha1,
                    size: file.size,
                }),
            }
        }
        self.net.fetch(downloads, &job.progress).map_err(fail)?;
        if job.progress.is_cancelled() {
            return Err(Failure::Cancelled);
        }

        let there = ids(&read(&mods)?);
        let mut brought = ids(&read(new.path())?);
        for file in files_in(new.path())? {
            // Without any it is a plain library, which some mods ask for.
            let ids = brought.remove(&file).unwrap_or_default();
            let old: Vec<&String> = there
                .iter()
                .filter(|(_, old)| !old.is_disjoint(&ids))
                .map(|(file, _)| file)
                .collect();
            let is_wanted = wanted.as_ref() == Some(&file);
            if !is_wanted && !old.is_empty() {
                continue;
            }
            fs::rename(new.path().join(&file), mods.join(&file)).map_err(fail)?;
            for old in old.into_iter().filter(|old| **old != file) {
                instance.remove_mod(old).map_err(fail)?;
            }
        }
        Ok(by_hand)
    }
}

fn files_in(folder: &Path) -> Answer<Vec<String>> {
    let entries = fs::read_dir(folder).map_err(fail)?;
    let names = entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    Ok(names.collect())
}

/// The mods that each jar is, leaving out those bundled in it.
pub(super) fn ids(folder: &ModFolder) -> HashMap<String, HashSet<String>> {
    let mut ids: HashMap<String, HashSet<String>> = HashMap::new();
    for each in folder.mods.iter().filter(|each| !each.source.is_bundled()) {
        let own = ids.entry(each.source.file.clone()).or_default();
        own.insert(each.id.to_string());
    }
    ids
}
