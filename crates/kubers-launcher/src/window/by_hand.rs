//! Files that only a browser may download: opening their pages, and waiting
//! for each to arrive.

use std::time::{Duration, Instant};

use eframe::egui::{ScrollArea, Sides, Ui};
use kubers_look::icon::Icon;
use kubers_look::{show, style};

use super::discover::drawable;
use super::installs::Installed;
use super::notice::title;
use super::{Notice, Window, label, soft};
use crate::jobs::{Asked, Wake};
use crate::words::Labels;
use crate::{Answer, Backend, ByHand};

/// How often to look for new files.
const PAUSE: Duration = Duration::from_secs(1);
/// How many pages to have open at once, for a modpack may have dozens.
const AT_ONCE: usize = 3;

struct Wanted {
    file: ByHand,
    is_there: bool,
    /// Whether its page was opened.
    is_open: bool,
}

pub(super) struct Downloads {
    done: Installed,
    files: Vec<Wanted>,
    /// Whether to open one page after the other.
    all: bool,
    looking: Option<Asked<Answer<Vec<bool>>>>,
    looked: Option<Instant>,
}

impl Downloads {
    pub(super) fn new(done: Installed, files: Vec<ByHand>) -> Self {
        let files = files.into_iter().map(|file| Wanted {
            file,
            is_there: false,
            is_open: false,
        });
        Self {
            done,
            files: files.collect(),
            all: false,
            looking: None,
            looked: None,
        }
    }

    /// Takes in what has arrived, and looks again after a while. Tells whether
    /// all of it is there.
    fn look(&mut self, wake: &Wake, backend: &std::sync::Arc<dyn Backend>) -> Answer<bool> {
        if let Some(looking) = self.looking.take() {
            match looking.take() {
                Ok(there) => {
                    self.looked = Some(Instant::now());
                    for (wanted, is_there) in self.files.iter_mut().zip(there?) {
                        wanted.is_there = is_there;
                    }
                }
                Err(looking) => self.looking = Some(looking),
            }
        } else if self.looked.is_none_or(|last| last.elapsed() > PAUSE) {
            let files: Vec<_> = self.files.iter().map(|each| each.file.clone()).collect();
            let (backend, folder) = (backend.clone(), self.done.folder.clone());
            let ask = move || backend.take_in(&folder, &files);
            self.looking = Some(Asked::new(wake, ask));
        }
        if self.all {
            let is_waiting = |each: &&mut Wanted| each.is_open && !each.is_there;
            let waiting = self.files.iter_mut().filter(is_waiting).count();
            let next = self.files.iter_mut();
            let next = next.filter(|each| !each.is_open && !each.is_there);
            next.take(AT_ONCE.saturating_sub(waiting))
                .for_each(Wanted::open);
        }
        Ok(self.files.iter().all(|each| each.is_there))
    }

    /// Shows them. Tells whether the player has had enough of it.
    pub(super) fn show(&mut self, ui: &mut Ui, labels: &Labels) -> bool {
        title(ui, Icon::Download, labels.by_hand);
        ui.label(soft(labels.by_hand_about));
        ui.add_space(6.0);
        let area = ScrollArea::vertical().max_height(330.0);
        area.show(ui, |ui| {
            for wanted in &mut self.files {
                wanted.show(ui, labels);
            }
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let all = style::main_action(Icon::Page, labels.download_all);
            if ui.add_enabled(!self.all, all).clicked() {
                self.all = true;
            }
            ui.button(labels.close).clicked()
        })
        .inner
    }
}

impl Wanted {
    fn open(&mut self) {
        self.is_open = true;
        show(&self.file.page);
    }

    fn show(&mut self, ui: &mut Ui, labels: &Labels) {
        let name = drawable(ui.ctx(), &self.file.name);
        Sides::new().shrink_left().height(38.0).show(
            ui,
            |ui| ui.add(label(name.into())),
            |ui| {
                if self.is_there {
                    ui.add(Icon::Good.image(18.0, style::KUBERS));
                    ui.label(style::heading(labels.there, 14.0).color(style::KUBERS));
                    return;
                }
                // Always there, in case the page was closed too early.
                if ui.add(style::action(Icon::Page, labels.page)).clicked() {
                    self.open();
                }
                if self.is_open {
                    ui.label(soft(labels.downloading));
                }
            },
        );
    }
}

impl Window {
    /// Takes in what the player has downloaded. Tells whether there is more to
    /// wait for.
    pub(super) fn collect_by_hand(&mut self) -> bool {
        let Some(Notice::ByHand(downloads)) = &mut self.notice else {
            return false;
        };
        match downloads.look(&self.wake, &self.backend) {
            Ok(false) => return true,
            Ok(true) => {
                if let Some(Notice::ByHand(downloads)) = self.notice.take() {
                    self.tell_installed(downloads.done);
                }
            }
            Err(failure) => {
                self.notice = None;
                self.fail(&failure);
            }
        }
        self.read();
        false
    }
}
