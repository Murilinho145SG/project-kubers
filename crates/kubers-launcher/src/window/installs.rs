//! Installing what was found: mods in an instance, and modpacks as one.

use std::path::{Path, PathBuf};

use eframe::egui::{ProgressBar, Ui};
use kubers_core::{Kind, Site};
use kubers_look::icon::Icon;
use kubers_look::style;
use kubers_look::tip::Tip;

use super::by_hand::Downloads;
use super::{Notice, Screen, Window, new};
use crate::jobs::Asked;
use crate::{Answer, ByHand, Failure, Found, Job};

/// The mod and the instance that an installation is about. Modpacks have none
/// yet.
type What = (Option<PathBuf>, Site, String);

pub(super) struct Install {
    what: What,
    name: String,
    job: Job,
    /// The instance's folder, and what is left for the player to get.
    answer: Asked<Answer<(PathBuf, Vec<ByHand>)>>,
}

/// What was installed, but for what the player may still have to get.
pub(super) struct Installed {
    /// The instance's folder.
    pub(super) folder: PathBuf,
    what: What,
    name: String,
}

impl Window {
    /// Tells that all of it is there.
    pub(super) fn tell_installed(&mut self, done: Installed) {
        let (instance, site, id) = done.what;
        let news = if instance.is_some() {
            self.installed.add(done.folder, site, id);
            self.words.installed(&done.name)
        } else {
            self.words.pack_is_ready(&done.name)
        };
        self.news.good(news);
    }

    /// Takes in what was installed. Tells whether something still is.
    pub(super) fn collect_installs(&mut self) -> bool {
        for install in std::mem::take(&mut self.installs) {
            let answer = match install.answer.take() {
                Ok(answer) => answer,
                Err(answer) => {
                    self.installs.push(Install { answer, ..install });
                    continue;
                }
            };
            match answer {
                Ok((folder, files)) => {
                    let done = Installed {
                        folder,
                        what: install.what,
                        name: install.name,
                    };
                    if files.is_empty() {
                        self.tell_installed(done);
                    } else {
                        self.notice = Some(Notice::ByHand(Downloads::new(done, files)));
                    }
                }
                Err(Failure::Cancelled) => {}
                Err(failure) => self.fail(&failure),
            }
            self.read();
        }
        !self.installs.is_empty()
    }

    /// The button that installs a mod or modpack, or how far that is. A mod
    /// without an instance to install it in leads to making one.
    pub(super) fn install_button(&mut self, ui: &mut Ui, folder: Option<&Path>, found: &Found) {
        let labels = self.labels;
        let is_pack = found.kind == Kind::Pack;
        let folder = folder.filter(|_| !is_pack);
        let button = style::main_action(Icon::Download, labels.install);
        if folder.is_none() && !is_pack {
            if ui.add(button).clicked() {
                self.go(Screen::New(new::Page::default()));
            }
            return;
        }
        let what: What = (folder.map(Path::to_owned), found.site, found.id.clone());
        let mut installs = self.installs.iter();
        if let Some(install) = installs.find(|install| install.what == what) {
            let progress = &install.job.progress;
            let stop = style::action(Icon::Close, "");
            let can_stop = !progress.is_cancelled();
            let stop = ui.add_enabled(can_stop, stop);
            if stop.tip(labels.cancel).clicked() {
                progress.cancel();
            }
            let id = ui.scope_id().with("part");
            let part = ui.ctx().animate_value_with_time(id, progress.part(), 0.3);
            let bar = ProgressBar::new(part).show_percentage();
            ui.add(bar.desired_width(96.0).fill(style::DEEP));
            return;
        }
        let has = folder.map_or(Some(false), |folder| {
            self.installed.has(folder, found.site, &found.id)
        });
        if has == Some(true) {
            ui.label(style::heading(labels.installed, 14.0).color(style::KUBERS));
            return;
        }
        // Until it is known, a click might install it twice.
        let is_locked = folder.is_some_and(|folder| self.is_locked(folder));
        let button = ui.add_enabled(has.is_some() && !is_locked, button);
        if is_locked {
            button.tip(labels.locked_hint);
        }
        if button.clicked() {
            self.install(what, found);
        }
    }

    fn install(&mut self, what: What, found: &Found) {
        let job = Job::default();
        let (backend, own, found) = (self.backend.clone(), job.clone(), found.clone());
        let name = found.name.clone();
        let folder = what.0.clone();
        let version = self.discover.filters.version.clone();
        let answer = Asked::new(&self.wake, move || match folder {
            Some(folder) => {
                let files = backend.install(&folder, found.site, &found.id, &own)?;
                Ok((folder, files))
            }
            None => backend.install_pack(&found, version.as_deref(), &own),
        });
        self.installs.push(Install {
            what,
            name,
            job,
            answer,
        });
    }
}
