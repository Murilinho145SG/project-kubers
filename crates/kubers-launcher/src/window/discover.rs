//! Finding mods and installing them in an instance.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use eframe::egui::{
    Button, ComboBox, Context, FontId, Key, ProgressBar, ScrollArea, Sides, TextEdit, Ui, vec2,
};
use kubers_core::{Help, Site};
use kubers_look::icon::Icon;
use kubers_look::{show, style};

use super::tiles::{Tiles, card, inside};
use super::{Notice, Screen, Window, label, new, nothing, soft};
use crate::jobs::Asked;
use crate::{Answer, ByHand, Found, Job, Picture};

/// The mod and the instance that an installation is about.
type What = (PathBuf, Site, String);

pub(super) struct Page {
    /// The instance to install in; without one, the first that takes mods.
    folder: Option<PathBuf>,
    site: Site,
    text: String,
    found: Vec<Found>,
    has_more: bool,
    asked: Option<Asked<Answer<Vec<Found>>>>,
    /// The instance and site that what is shown was found for.
    is_for: Option<(PathBuf, Site)>,
    failure: Option<String>,
    installs: Vec<Install>,
    installed: HashSet<What>,
}

struct Install {
    what: What,
    name: String,
    job: Job,
    answer: Asked<Answer<Vec<ByHand>>>,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            folder: None,
            site: Site::Modrinth,
            text: String::new(),
            found: Vec::new(),
            has_more: false,
            asked: None,
            is_for: None,
            failure: None,
            installs: Vec::new(),
            installed: HashSet::new(),
        }
    }
}

impl Page {
    /// Installs in this instance from now on.
    pub(super) fn choose(&mut self, folder: &Path) {
        self.folder = Some(folder.to_owned());
    }

    /// Searches for this mod when the screen is shown.
    pub(super) fn look_for(&mut self, name: &str) {
        name.clone_into(&mut self.text);
        self.site = Site::Modrinth;
        self.is_for = None;
    }
}

impl Window {
    /// Takes in what was installed. Tells whether something still is.
    pub(super) fn collect_installs(&mut self) -> bool {
        for install in std::mem::take(&mut self.discover.installs) {
            let answer = match install.answer.take() {
                Ok(answer) => answer,
                Err(answer) => {
                    let install = Install { answer, ..install };
                    self.discover.installs.push(install);
                    continue;
                }
            };
            match answer {
                Ok(files) => {
                    let folder = install.what.0.clone();
                    self.discover.installed.insert(install.what);
                    if files.is_empty() {
                        self.news = Some((self.words.installed(&install.name), true));
                    } else {
                        self.notice = Some(Notice::ByHand { folder, files });
                    }
                }
                Err(failure) => self.fail(&failure),
            }
            self.read();
        }
        !self.discover.installs.is_empty()
    }

    pub(super) fn discover(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        ui.label(style::heading(labels.discover, 26.0));
        let instances = self.instances.clone().unwrap_or_default();
        let fitting = instances.iter().filter(|one| one.help != Help::Nothing);
        let fitting: Vec<_> = fitting.collect();
        let chosen = self.discover.folder.as_ref();
        let chosen = fitting.iter().find(|one| Some(&one.folder) == chosen);
        let Some(chosen) = chosen.or(fitting.first()) else {
            let about = labels.no_instance_about;
            nothing(ui, Icon::Discover, labels.first_instance, about);
            ui.vertical_centered(|ui| {
                let button = style::main_action(Icon::Add, labels.new_instance);
                if ui.add(button).clicked() {
                    self.screen = Screen::New(new::Page::default());
                }
            });
            return;
        };
        let mut folder = chosen.folder.clone();
        let mut searches = false;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            // The buttons beside it need the rest.
            let wide = (ui.available_width() - 370.0).clamp(140.0, 460.0);
            let field = TextEdit::singleline(&mut self.discover.text)
                .hint_text(labels.search_hint)
                .prefix(Icon::Search.image(16.0, style::SOFT))
                .margin(vec2(10.0, 7.0))
                .desired_width(wide);
            let is_left = ui.add(field).lost_focus();
            searches |= is_left && ui.input(|input| input.key_pressed(Key::Enter));
            searches |= ui
                .add(style::main_action(Icon::Search, labels.search))
                .clicked();
            for (site, name) in [
                (Site::Modrinth, "Modrinth"),
                (Site::CurseForge, "CurseForge"),
            ] {
                ui.selectable_value(&mut self.discover.site, site, name);
            }
        });
        ui.allocate_ui(vec2(ui.available_width(), 34.0), |ui| {
            ui.set_min_height(34.0);
            ui.horizontal_centered(|ui| {
                ui.label(soft(labels.install_in));
                let list = ComboBox::from_id_salt("instance").width(220.0);
                list.selected_text(&chosen.name).show_ui(ui, |ui| {
                    for one in &fitting {
                        ui.selectable_value(&mut folder, one.folder.clone(), &one.name);
                    }
                });
                ui.label(soft(format!("Minecraft {}", chosen.minecraft)));
            });
        });
        ui.add_space(6.0);

        self.discover.folder = Some(folder.clone());
        let is_for = Some((folder.clone(), self.discover.site));
        if searches || self.discover.is_for != is_for {
            self.discover.is_for = is_for;
            self.discover.found.clear();
            self.search(&folder);
        }
        self.collect_found(ui.ctx());
        self.results(ui, &folder);
    }

    /// Asks for what comes after what is shown.
    fn search(&mut self, folder: &Path) {
        let page = &mut self.discover;
        page.failure = None;
        page.has_more = false;
        let (backend, folder) = (self.backend.clone(), folder.to_owned());
        let (site, text, skip) = (page.site, page.text.trim().to_owned(), page.found.len());
        page.asked = Some(Asked::new(&self.wake, move || {
            backend.search(&folder, site, &text, skip)
        }));
    }

    fn collect_found(&mut self, ctx: &Context) {
        let page = &mut self.discover;
        let Some(asked) = page.asked.take() else {
            return;
        };
        match asked.take() {
            Ok(Ok(found)) => {
                page.has_more = !found.is_empty();
                page.found
                    .extend(found.into_iter().map(|found| readable(ctx, found)));
            }
            Ok(Err(failure)) => page.failure = Some(self.words.failure(&failure)),
            Err(asked) => page.asked = Some(asked),
        }
    }

    fn results(&mut self, ui: &mut Ui, folder: &Path) {
        let labels = self.labels;
        if let Some(failure) = &self.discover.failure {
            style::notice(style::WARNING).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(failure);
            });
        }
        let is_waiting = self.discover.asked.is_some();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let found = self.discover.found.clone();
            Tiles::new(ui, 560.0, 86.0).show(ui, found.len(), |ui, rect, at| {
                card(ui, rect, None);
                inside(ui, rect.shrink2(vec2(14.0, 12.0)), |ui| {
                    ui.push_id(&found[at].id, |ui| self.found(ui, folder, &found[at]));
                });
            });
            if is_waiting {
                ui.label(soft(labels.wait));
            } else if self.discover.has_more {
                if ui.button(labels.more).clicked() {
                    self.search(folder);
                }
            } else if self.discover.found.is_empty() && self.discover.failure.is_none() {
                let about = labels.nothing_found_about;
                nothing(ui, Icon::Search, labels.nothing_found, about);
            }
        });
    }

    fn found(&mut self, ui: &mut Ui, folder: &Path, found: &Found) {
        let labels = self.labels;
        let what: What = (folder.to_owned(), found.site, found.id.clone());
        let installing = self.discover.installs.iter();
        let installing = installing.clone().find(|install| install.what == what);
        let part = installing.map(|install| install.job.progress.part());
        let is_installed = self.discover.installed.contains(&what);
        let mut wants_it = false;
        {
            Sides::new().shrink_left().height(62.0).show(
                ui,
                |ui| {
                    let icon = found.icon.clone().map(Picture::Online);
                    self.pictures
                        .icon(ui, &self.backend, icon, &found.name, 58.0);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(label(style::heading(&found.name, 16.0)));
                        ui.add(label(soft(&found.author)));
                        ui.add(label(found.about.as_str().into()));
                    });
                },
                |ui| {
                    if let Some(part) = part {
                        ui.add(
                            ProgressBar::new(part)
                                .desired_width(110.0)
                                .fill(style::KUBERS),
                        );
                    } else if is_installed {
                        ui.label(style::heading(labels.installed, 14.0).color(style::KUBERS));
                    } else {
                        wants_it = ui
                            .add(style::main_action(Icon::Download, labels.install))
                            .clicked();
                    }
                    let page = Button::image(Icon::Page.image(17.0, style::SOFT));
                    if ui.add(page).on_hover_text(labels.page).clicked() {
                        show(&found.page);
                    }
                },
            );
        }
        if wants_it {
            let job = Job::default();
            let (backend, own, asked) = (self.backend.clone(), job.clone(), what.clone());
            let answer = Asked::new(&self.wake, move || {
                let (folder, site, id) = asked;
                backend.install(&folder, site, &id, &own)
            });
            self.discover.installs.push(Install {
                what,
                name: found.name.clone(),
                job,
                answer,
            });
        }
    }
}

/// Has a mod described in letters that the window has.
pub(super) fn readable(ctx: &Context, found: Found) -> Found {
    Found {
        name: drawable(ctx, &found.name),
        about: drawable(ctx, &found.about),
        ..found
    }
}

/// Leaves out what the letters of the window do not have, such as pictures.
fn drawable(ctx: &Context, text: &str) -> String {
    let font = FontId::default();
    let has = |letter: &char| ctx.fonts_mut(|fonts| fonts.has_glyph(&font, *letter));
    let drawable: String = text.chars().filter(has).collect();
    let drawable = drawable.trim();
    // Boxes tell a little more than nothing.
    let shown = if drawable.is_empty() { text } else { drawable };
    shown.to_owned()
}
