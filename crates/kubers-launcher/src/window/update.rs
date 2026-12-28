//! Bringing kubers itself up to date. While it opens, a new version is
//! installed at once. Later on it is only made ready, and the player decides
//! when to restart.

use std::time::Duration;

use eframe::egui::{Rect, Sense, Ui, vec2};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{show, style};

use super::splash::Opening;
use super::tiles::{card, inside};
use super::{Window, label, soft};
use crate::jobs::Asked;
use crate::{Answer, Failure, Job, Newer, Way};

/// How long until it looks again.
const LOOK_AGAIN: Duration = Duration::from_hours(6);
const LINE: f32 = 58.0;

#[derive(Default)]
pub(super) struct Update {
    /// Whether kubers is open, and no longer opening.
    is_open: bool,
    stage: Stage,
}

#[derive(Default)]
enum Stage {
    /// There is nothing new.
    #[default]
    Nothing,
    Looking(Asked<Answer<Option<Newer>>>),
    Fetching {
        newer: Newer,
        job: Job,
        answer: Asked<Answer<()>>,
    },
    /// It waits for kubers to be started again.
    Ready(Newer),
    Installing {
        newer: Newer,
        answer: Asked<Answer<()>>,
    },
    /// It takes over once kubers ends.
    Done,
    /// The player can get it from its page.
    Offered(Newer),
}

impl Window {
    pub(super) fn look_for_update(&mut self) {
        self.look_after(Duration::ZERO);
    }

    fn look_after(&mut self, wait: Duration) {
        let backend = self.backend.clone();
        self.update.stage = Stage::Looking(Asked::new(&self.wake, move || {
            std::thread::sleep(wait);
            backend.newer()
        }));
    }

    /// Has the player go on, whatever becomes of a new version.
    pub(crate) fn open_now(&mut self) {
        self.update.is_open = true;
    }

    /// Whether the launcher has to end for the new version to take over.
    pub(crate) fn is_updated(&self) -> bool {
        matches!(self.update.stage, Stage::Done)
    }

    /// Whether games have to stay closed, for kubers is being replaced.
    pub(super) fn is_updating(&self) -> bool {
        matches!(self.update.stage, Stage::Installing { .. } | Stage::Done)
    }

    /// What to tell of it while kubers opens.
    pub(crate) fn opening_news(&self) -> Option<Opening<'_>> {
        let (text, part, can_skip) = match &self.update.stage {
            Stage::Looking(_) => return Some(Opening::Looking),
            Stage::Fetching { newer, job, .. } if newer.way == Way::Alone => {
                (self.labels.fetching_update, job.progress.part(), true)
            }
            Stage::Installing { .. } | Stage::Done => (self.labels.installing_update, 1.0, false),
            _ => return None,
        };
        Some(Opening::Updating {
            text,
            part,
            can_skip,
        })
    }

    /// Goes on with it. Tells whether something is under way that shows how
    /// far it is.
    pub(super) fn collect_update(&mut self) -> bool {
        match std::mem::take(&mut self.update.stage) {
            Stage::Looking(asked) => match asked.take() {
                Ok(Ok(Some(newer))) => self.fetch(newer),
                // Without internet, there is nothing to say about it.
                Ok(Ok(None) | Err(_)) => self.look_after(LOOK_AGAIN),
                Err(asked) => self.update.stage = Stage::Looking(asked),
            },
            Stage::Fetching { newer, job, answer } => match answer.take() {
                Ok(Ok(())) if !self.update.is_open && newer.way == Way::Alone => {
                    self.install_update(newer);
                }
                Ok(Ok(())) => {
                    self.news.good(self.words.update_is_ready(&newer.version));
                    self.update.stage = Stage::Ready(newer);
                }
                // Its page would have the same file, which may not be genuine.
                Ok(Err(_)) => self.look_after(LOOK_AGAIN),
                Err(answer) => self.update.stage = Stage::Fetching { newer, job, answer },
            },
            Stage::Installing { newer, answer } => match answer.take() {
                Ok(Ok(())) => self.update.stage = Stage::Done,
                Ok(Err(_)) => {
                    self.fail(&Failure::NotUpdated);
                    self.update.stage = Stage::Offered(newer);
                }
                Err(answer) => self.update.stage = Stage::Installing { newer, answer },
            },
            stage => self.update.stage = stage,
        }
        matches!(
            self.update.stage,
            Stage::Fetching { .. } | Stage::Installing { .. }
        )
    }

    fn fetch(&mut self, newer: Newer) {
        if newer.way == Way::ByHand {
            self.offer(newer);
            return;
        }
        let job = Job::default();
        let (backend, own) = (self.backend.clone(), job.clone());
        let answer = Asked::new(&self.wake, move || backend.fetch_newer(&own));
        self.update.stage = Stage::Fetching { newer, job, answer };
    }

    fn offer(&mut self, newer: Newer) {
        self.news.good(self.words.update_is_out(&newer.version));
        self.update.stage = Stage::Offered(newer);
    }

    fn install_update(&mut self, newer: Newer) {
        let answer = self.start(|backend| backend.install_newer());
        self.update.stage = Stage::Installing { newer, answer };
    }

    pub(super) fn update_height(&self) -> f32 {
        match self.update.stage {
            Stage::Nothing | Stage::Looking(_) | Stage::Done => 0.0,
            _ => LINE + 5.0,
        }
    }

    /// The new version, above the account in the menu.
    pub(super) fn update_line(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let (newer, title, icon) = match &self.update.stage {
            Stage::Nothing | Stage::Looking(_) | Stage::Done => return,
            Stage::Fetching { newer, .. } => (newer, labels.fetching_update, Icon::Download),
            Stage::Installing { newer, .. } => (newer, labels.installing_update, Icon::Download),
            Stage::Ready(newer) => (newer, labels.update, Icon::Again),
            Stage::Offered(newer) => (newer, labels.get_update, Icon::Download),
        };
        let newer = newer.clone();
        let is_ready = matches!(self.update.stage, Stage::Ready(_));
        // Games and downloads belong to the kubers that is about to end.
        let is_busy = !(self.running.is_empty() && self.installs.is_empty());
        let can_click = (is_ready && !is_busy) || matches!(self.update.stage, Stage::Offered(_));
        let size = vec2(ui.available_width(), LINE);
        let sense = if can_click {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        card(ui, rect, can_click.then_some(&response));
        if let Stage::Fetching { job, .. } = &self.update.stage {
            let id = ui.scope_id().with("update part");
            let part = ui
                .ctx()
                .animate_value_with_time(id, job.progress.part(), 0.3);
            let line = Rect::from_min_max(rect.left_bottom() - vec2(0.0, 3.0), rect.right_bottom());
            let line = line.shrink2(vec2(12.0, 0.0));
            let (done, _) = line.split_left_right_at_fraction(part.clamp(0.0, 1.0));
            ui.painter().rect_filled(done, 1.5, style::KUBERS);
        }
        inside(ui, rect.shrink2(vec2(14.0, 8.0)), |ui| {
            ui.add(icon.image(18.0, style::KUBERS));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(label(style::heading(title, 13.0)));
                ui.add(label(soft(format!("kubers {}", newer.version))));
            });
        });
        if is_ready && is_busy {
            response.tip(labels.update_later);
        } else {
            response.tip(title);
        }
        if can_click && response.clicked() {
            if is_ready {
                self.install_update(newer);
            } else {
                show(&newer.page);
            }
        }
    }
}
