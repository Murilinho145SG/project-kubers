//! One mod: what it is, what its author writes about it, and having it or not.

use std::path::{Path, PathBuf};

use eframe::egui::{Align, Layout, ScrollArea, Ui, UiBuilder, vec2};
use kubers_core::{Kind, Loader};
use kubers_look::icon::Icon;
use kubers_look::{show, style};

use super::discover::drawable;
use super::{Screen, Window, label, soft};
use crate::jobs::Asked;
use crate::prose::{self, Block, Piece};
use crate::{About, Answer, Found, ModFile, Picture};

/// How wide lines are at most, for the eye to find the next one.
const TEXT: f32 = 860.0;
/// How wide the facts are when they stand beside the text.
const FACTS: f32 = 270.0;
const GAP: f32 = 22.0;
const HEAD: f32 = 96.0;
/// How many versions of the game are named.
const VERSIONS: usize = 6;

pub(super) struct Page {
    /// The screen that the player came from, and goes back to.
    from: Box<Screen>,
    /// The instance to install it in.
    folder: Option<PathBuf>,
    /// Its file there, for one that is installed.
    file: Option<ModFile>,
    /// What is known of it from a site.
    found: Option<Found>,
    about: Option<Answer<Option<About>>>,
    text: Vec<Block>,
    asked: Option<Asked<Answer<Option<About>>>>,
    /// Turning it on or off, or removing it. Gives what its file is then.
    change: Option<Asked<Answer<Option<ModFile>>>>,
}

impl Page {
    /// The page of a mod that was found on a site.
    pub(super) fn of_found(from: Screen, folder: Option<PathBuf>, found: Found) -> Self {
        Self {
            found: Some(found),
            ..Self::new(from, folder)
        }
    }

    /// The page of a mod that an instance has.
    pub(super) fn of_file(from: Screen, folder: PathBuf, file: ModFile) -> Self {
        Self {
            file: Some(file),
            ..Self::new(from, Some(folder))
        }
    }

    fn new(from: Screen, folder: Option<PathBuf>) -> Self {
        Self {
            from: Box::new(from),
            folder,
            file: None,
            found: None,
            about: None,
            text: Vec::new(),
            asked: None,
            change: None,
        }
    }

    pub(super) fn from(&self) -> &Screen {
        &self.from
    }

    /// Its name, and who made it.
    fn title(&self) -> (&str, &str) {
        let told = self.file.as_ref().and_then(|file| file.about.as_ref());
        match (&self.found, told, &self.file) {
            (Some(found), told, _) => {
                let told = told.map_or("", |told| &told.author);
                let author = Some(found.author.as_str()).filter(|author| !author.is_empty());
                (&found.name, author.unwrap_or(told))
            }
            (None, Some(told), _) => (&told.name, &told.author),
            (None, None, Some(file)) => (&file.file, ""),
            (None, None, None) => ("", ""),
        }
    }

    fn picture(&self) -> Option<Picture> {
        let online = self.found.as_ref().and_then(|found| found.icon.clone());
        let own = self.file.as_ref();
        // The one that the list showed is there already.
        let own = own.map(|file| Picture::Mod(file.path.clone()));
        own.or(online.map(Picture::Online))
    }
}

impl Window {
    pub(super) fn mod_page(&mut self, ui: &mut Ui, mut page: Page) {
        self.collect_mod(ui, &mut page);
        let is_gone = page.file.is_none() && page.found.is_none();
        let back = style::action(Icon::Back, self.labels.back);
        if ui.add(back).clicked() || is_gone {
            self.screen = *page.from;
            return;
        }
        ui.add_space(6.0);
        self.mod_head(ui, &mut page);
        ui.add_space(12.0);
        let name = page.title().0.to_owned();
        let area = ScrollArea::vertical().id_salt(("mod", name));
        area.auto_shrink(false).show(ui, |ui| {
            // Keeps clear of the bar to scroll with.
            let room = ui.available_width() - 14.0;
            if room < FACTS * 2.0 + GAP + 100.0 {
                self.facts(ui, &page, room);
                ui.add_space(GAP);
                self.description(ui, &page, room);
                return;
            }
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                let wide = (room - FACTS - GAP).min(TEXT);
                let layout = Layout::top_down(Align::Min);
                ui.allocate_ui_with_layout(vec2(wide, 0.0), layout, |ui| {
                    self.description(ui, &page, wide);
                });
                ui.allocate_ui_with_layout(vec2(FACTS, 0.0), layout, |ui| {
                    self.facts(ui, &page, FACTS);
                });
            });
        });
        // A button may have led elsewhere already.
        if matches!(self.screen, Screen::Library) {
            self.screen = Screen::Mod(Box::new(page));
        }
    }

    fn collect_mod(&mut self, ui: &Ui, page: &mut Page) {
        if page.about.is_none() && page.asked.is_none() {
            let backend = self.backend.clone();
            let found = page.found.as_ref();
            let known = found.map(|found| (found.site, found.id.clone()));
            let file = page.file.as_ref().map(|file| file.path.clone());
            page.asked = Some(Asked::new(&self.wake, move || match (known, file) {
                (Some((site, id)), _) => backend.about(site, &id).map(Some),
                (None, Some(file)) => backend.about_file(&file),
                (None, None) => Ok(None),
            }));
        }
        match page.asked.take().map(Asked::take) {
            Some(Ok(about)) => {
                if let Ok(Some(about)) = &about {
                    page.text = prose::read(&about.text);
                    for block in &mut page.text {
                        keep_drawable(ui, block);
                    }
                    page.found = Some(super::discover::readable(ui.ctx(), about.found.clone()));
                }
                page.about = Some(about);
            }
            Some(Err(asked)) => page.asked = Some(asked),
            None => {}
        }
        match page.change.take().map(Asked::take) {
            Some(Ok(done)) => {
                match done {
                    Ok(Some(file)) => page.file = Some(file),
                    Ok(None) => {
                        page.file = None;
                        page.found = None;
                    }
                    Err(failure) => self.fail(&failure),
                }
                if let Screen::Instance(from) = page.from.as_mut() {
                    from.forget();
                }
                self.read();
            }
            Some(Err(change)) => page.change = Some(change),
            None => {}
        }
    }

    /// Shows its picture and name, and what can be done with it.
    fn mod_head(&mut self, ui: &mut Ui, page: &mut Page) {
        let labels = self.labels;
        let picture = page.picture();
        let (name, author) = page.title();
        let (name, author) = (name.to_owned(), author.to_owned());
        let left = |window: &mut Self, ui: &mut Ui| {
            window
                .pictures
                .icon(ui, &window.backend, picture, &name, 80.0);
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add_space(10.0);
                ui.add(label(style::heading(&name, 28.0)));
                ui.add(label(soft(&author)));
            });
        };
        style::card().show(ui, |ui| {
            // What is on the right is made first, and takes what it needs.
            let height = HEAD - 16.0;
            ui.set_width(ui.available_width());
            let whole = ui.available_rect_before_wrap();
            let whole = eframe::egui::Rect::from_min_size(whole.min, vec2(whole.width(), height));
            ui.allocate_rect(whole, eframe::egui::Sense::hover());
            let right = Layout::right_to_left(Align::Center);
            let mut buttons = ui.new_child(UiBuilder::new().max_rect(whole).layout(right));
            if let Some(found) = &page.found {
                let site = style::action(Icon::Page, labels.page);
                if buttons.add(site).clicked() {
                    show(&found.page);
                }
            }
            if page.file.is_some() {
                self.own_buttons(&mut buttons, page);
            } else if let Some(found) = page.found.clone() {
                if let Some(folder) = &page.folder {
                    self.installed
                        .follow(folder, found.site, &self.backend, &self.wake);
                }
                self.install_button(&mut buttons, page.folder.as_deref(), &found);
            }
            let mut rest = whole;
            rest.max.x = buttons.min_rect().left() - 12.0;
            super::tiles::inside(ui, rest, |ui| left(self, ui));
        });
    }

    /// What can be done with a mod that the instance has.
    fn own_buttons(&mut self, ui: &mut Ui, page: &mut Page) {
        let (Some(file), Some(folder)) = (&page.file, &page.folder) else {
            return;
        };
        let labels = self.labels;
        let can_change = page.change.is_none();
        let is_on = file.is_on;
        let remove = style::action(Icon::Remove, labels.remove);
        let is_removed = ui.add_enabled(can_change, remove).clicked();
        let switch = ui.add_enabled_ui(can_change, |ui| style::switch(ui, is_on));
        let is_switched = switch.inner.on_hover_text(labels.enabled).clicked();
        if !is_removed && !is_switched {
            return;
        }
        let (backend, folder, name) = (self.backend.clone(), folder.clone(), file.file.clone());
        page.change = Some(Asked::new(&self.wake, move || {
            if is_removed {
                backend.remove_mod(&folder, &name)?;
                return Ok(None);
            }
            backend.switch_mod(&folder, &name, !is_on)?;
            let mods = backend.mods(&folder)?;
            Ok(mods.into_iter().find(|each| each.file == name))
        }));
    }

    /// Lists what there is to know in few words.
    fn facts(&self, ui: &mut Ui, page: &Page, width: f32) {
        let labels = self.labels;
        let told = page.file.as_ref().and_then(|file| file.about.as_ref());
        let about = page
            .about
            .as_ref()
            .and_then(|about| about.as_ref().ok()?.as_ref());
        // What the file says is about the version that is there.
        let loaders = told
            .map(|told| &told.loaders)
            .or(page.found.as_ref().map(|found| &found.loaders));
        let minecraft = told.and_then(|told| told.minecraft.clone()).or_else(|| {
            let versions = &about?.minecraft;
            let more = if versions.len() > VERSIONS { "…" } else { "" };
            let shown = &versions[..versions.len().min(VERSIONS)];
            Some(shown.join(", ") + more)
        });
        // A modpack becomes an instance of its own.
        let is_mod = page
            .found
            .as_ref()
            .is_some_and(|found| found.kind == Kind::Mod);
        let instance = page.folder.as_deref();
        let instance = instance.filter(|_| page.file.is_none() && is_mod);
        let instance = instance.and_then(|folder| self.name_of(folder));
        let facts = [
            (
                Icon::Loader,
                labels.loader,
                loaders.map(|names| named(names)),
            ),
            (Icon::Game, "Minecraft", minecraft),
            (
                Icon::Done,
                labels.installed_version,
                told.map(|told| told.version.clone()),
            ),
            (Icon::Library, labels.install_in, instance),
            (
                Icon::Account,
                labels.author,
                Some(page.title().1.to_owned()),
            ),
            (
                Icon::Download,
                labels.downloads,
                page.found
                    .as_ref()
                    .map(|found| self.words.count(found.downloads)),
            ),
            (
                Icon::Report,
                labels.file,
                page.file.as_ref().map(|file| file.file.clone()),
            ),
        ];
        style::card().inner_margin(18).show(ui, |ui| {
            ui.set_width(width - 36.0);
            let facts = facts.into_iter().filter_map(|(icon, name, value)| {
                let value = value.filter(|value| !value.is_empty())?;
                Some((icon, name, value))
            });
            let count = if width > FACTS * 1.5 { 3 } else { 1 };
            ui.columns(count, |columns| {
                for (at, (icon, name, value)) in facts.enumerate() {
                    fact(&mut columns[at % count], icon, name, &value);
                }
            });
        });
    }

    fn description(&mut self, ui: &mut Ui, page: &Page, width: f32) {
        let labels = self.labels;
        ui.set_width(width);
        let told = page.file.as_ref().and_then(|file| file.about.as_ref());
        let own = page.found.as_ref().map(|found| found.about.as_str());
        let own = own.or(told.map(|told| told.text.as_str()));
        let own = own.filter(|text| !text.is_empty());
        if let Some(text) = own {
            ui.label(style::heading(text, 17.0));
            ui.add_space(8.0);
        }
        match &page.about {
            None => {
                ui.label(soft(labels.wait));
            }
            Some(Err(failure)) => {
                let notice = style::notice(style::WARNING);
                notice.show(ui, |ui| ui.label(self.words.failure(failure)));
            }
            Some(Ok(None)) => {
                ui.label(soft(labels.unknown_mod));
            }
            Some(Ok(Some(_))) if page.text.is_empty() => {
                if own.is_none() {
                    ui.label(soft(labels.nothing_written));
                }
            }
            Some(Ok(Some(_))) => {
                super::text::show(ui, &mut self.pictures, &self.backend, &page.text);
            }
        }
        ui.add_space(20.0);
    }

    fn name_of(&self, folder: &Path) -> Option<String> {
        let mut instances = self.instances.iter().flatten();
        let own = instances.find(|instance| instance.folder == folder)?;
        Some(own.name.clone())
    }
}

fn fact(ui: &mut Ui, icon: Icon, name: &str, value: &str) {
    ui.spacing_mut().item_spacing.y = 12.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.add(icon.image(17.0, style::KUBERS));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(soft(name));
            ui.label(value);
        });
    });
}

/// Names loaders, for a fact and not in a sentence.
pub(super) fn named(loaders: &[Loader]) -> String {
    let names: Vec<_> = loaders.iter().map(Loader::to_string).collect();
    names.join(", ")
}

fn keep_drawable(ui: &Ui, block: &mut Block) {
    let Block::Text { parts, .. } = block else {
        return;
    };
    for part in parts {
        if let Piece::Words { text, .. } = &mut part.what {
            *text = drawable(ui.ctx(), text);
        }
    }
}
