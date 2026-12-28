//! Installing what was found: mods in an instance, and modpacks as one.

use std::path::{Path, PathBuf};

use eframe::egui::{ProgressBar, Ui};
use kubers_core::{Kind, Site};
use kubers_look::icon::Icon;
use kubers_look::style;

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

impl Window {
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
                Ok((_, files)) if !files.is_empty() => {
                    self.notice = Some(Notice::ByHand(files));
                }
                Ok((folder, _)) => {
                    let (instance, site, id) = install.what;
                    let news = if instance.is_some() {
                        self.installed.add(folder, site, id);
                        self.words.installed(&install.name)
                    } else {
                        self.words.pack_is_ready(&install.name)
                    };
                    self.news = Some((news, true));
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
                self.screen = Screen::New(new::Page::default());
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
            if stop.on_hover_text(labels.cancel).clicked() {
                progress.cancel();
            }
            let bar = ProgressBar::new(progress.part()).show_percentage();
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
        if ui.add_enabled(has.is_some(), button).clicked() {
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
