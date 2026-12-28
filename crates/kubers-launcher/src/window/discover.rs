//! Finding mods and installing them in an instance.

use std::path::{Path, PathBuf};

use eframe::egui::{
    Align, ComboBox, Context, FontId, Key, Layout, ProgressBar, Rect, ScrollArea, Sense, Sides,
    TextEdit, Ui, vec2,
};
use kubers_core::{Help, Site};
use kubers_look::icon::Icon;
use kubers_look::style;

use super::mod_page::named;
use super::tiles::{Tiles, card, inside};
use super::{Notice, Screen, Window, label, mod_page, new, nothing, soft};
use crate::jobs::Asked;
use crate::{Answer, ByHand, Found, Job, Picture};

/// The mod and the instance that an installation is about.
type What = (PathBuf, Site, String);

/// How many rows before the end the next mods are asked for, so that players
/// seldom see it.
const AHEAD: usize = 6;
/// How many empty cards stand for the first mods until they are there.
const PLACES: usize = 24;

pub(super) struct Page {
    /// The instance to install in; without one, the first that takes mods.
    folder: Option<PathBuf>,
    site: Site,
    text: String,
    found: Vec<Found>,
    /// How many the site has given, some of them maybe twice.
    given: usize,
    has_more: bool,
    /// Whether another search began, which is shown from its top.
    is_new: bool,
    asked: Option<Asked<Answer<Vec<Found>>>>,
    /// The instance and site that what is shown was found for.
    is_for: Option<(PathBuf, Site)>,
    failure: Option<String>,
    installs: Vec<Install>,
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
            given: 0,
            has_more: false,
            is_new: false,
            asked: None,
            is_for: None,
            failure: None,
            installs: Vec::new(),
        }
    }
}

impl Page {
    /// Installs in this instance from now on.
    pub(super) fn choose(&mut self, folder: &Path) {
        self.folder = Some(folder.to_owned());
    }

    fn clear(&mut self) {
        self.found.clear();
        self.given = 0;
        self.is_new = true;
    }

    /// Adds what the site gave next. When mods change places meanwhile, some
    /// come a second time.
    fn add(&mut self, next: Vec<Found>) {
        self.has_more = !next.is_empty();
        self.given += next.len();
        for found in next {
            if self.found.iter().all(|known| known.id != found.id) {
                self.found.push(found);
            }
        }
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
                    let (folder, site, id) = install.what;
                    if files.is_empty() {
                        self.installed.add(folder, site, id);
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
                let loaders = self.loaders(chosen);
                let game = format!("Minecraft {}  ·  {loaders}", chosen.minecraft);
                ui.label(soft(game));
            });
        });
        ui.add_space(6.0);

        self.discover.folder = Some(folder.clone());
        let is_for = Some((folder.clone(), self.discover.site));
        if searches || self.discover.is_for != is_for {
            self.discover.is_for = is_for;
            self.discover.clear();
            self.search(&folder);
            // Players also put files in the folder themselves.
            self.installed.refresh();
        }
        let site = self.discover.site;
        self.installed
            .follow(&folder, site, &self.backend, &self.wake);
        self.collect_found(ui.ctx());
        self.results(ui, &folder);
    }

    /// Asks for what comes after what is shown.
    fn search(&mut self, folder: &Path) {
        let page = &mut self.discover;
        page.failure = None;
        page.has_more = false;
        let (backend, folder) = (self.backend.clone(), folder.to_owned());
        let (site, text, skip) = (page.site, page.text.trim().to_owned(), page.given);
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
                let found = found.into_iter();
                page.add(found.map(|found| readable(ctx, found)).collect());
            }
            Ok(Err(failure)) => page.failure = Some(self.words.failure(&failure)),
            Err(asked) => page.asked = Some(asked),
        }
    }

    fn results(&mut self, ui: &mut Ui, folder: &Path) {
        let labels = self.labels;
        if let Some(failure) = &self.discover.failure {
            let notice = style::notice(style::WARNING).show(ui, |ui| {
                Sides::new().shrink_left().wrap().show(
                    ui,
                    |ui| ui.label(failure),
                    |ui| ui.add(style::action(Icon::Again, labels.again)).clicked(),
                )
            });
            if notice.inner.1 {
                self.search(folder);
            }
        }
        let is_waiting = self.discover.asked.is_some();
        let has_failed = self.discover.failure.is_some();
        // Taken out while they are shown, for there may be thousands.
        let found = std::mem::take(&mut self.discover.found);
        if found.is_empty() && !is_waiting {
            if !has_failed {
                let about = labels.nothing_found_about;
                nothing(ui, Icon::Search, labels.nothing_found, about);
            }
            return;
        }
        let tiles = Tiles::new(ui, 560.0, 86.0);
        let to_come = if !is_waiting && !self.discover.has_more {
            0
        } else if found.is_empty() {
            PLACES
        } else {
            // The rest of the last row, and another one.
            tiles.columns * 2 - found.len() % tiles.columns
        };
        let mut area = ScrollArea::vertical().id_salt("found");
        if std::mem::take(&mut self.discover.is_new) {
            area = area.vertical_scroll_offset(0.0);
        }
        let mut opened = None;
        let shown = tiles.scroll(ui, area, found.len() + to_come, |ui, rect, at| {
            let within = rect.shrink2(vec2(14.0, 12.0));
            let Some(found) = found.get(at) else {
                card(ui, rect, None);
                place(ui, within);
                return;
            };
            let response = ui.interact(rect, ui.scope_id().with(&found.id), Sense::click());
            card(ui, rect, Some(&response));
            if response.clicked() {
                opened = Some(found.clone());
            }
            inside(ui, within, |ui| {
                ui.push_id(&found.id, |ui| self.found(ui, folder, found));
            });
        });
        let is_near = shown.end + tiles.columns * AHEAD >= found.len();
        self.discover.found = found;
        if is_near && self.discover.has_more && !is_waiting {
            self.search(folder);
        }
        if let Some(found) = opened {
            self.open_found(Screen::Discover, found);
        }
    }

    fn found(&mut self, ui: &mut Ui, folder: &Path, found: &Found) {
        // Installing comes first, for the rest takes what room it leaves.
        let layout = Layout::right_to_left(Align::Center);
        ui.with_layout(layout, |ui| {
            self.install_button(ui, Some(folder), found);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let icon = found.icon.clone().map(Picture::Online);
                self.pictures
                    .icon(ui, &self.backend, icon, &found.name, 58.0);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(label(style::heading(&found.name, 16.0)));
                    let by = [found.author.clone(), named(&found.loaders)];
                    let by: Vec<_> = by.into_iter().filter(|text| !text.is_empty()).collect();
                    ui.add(label(soft(by.join("  ·  "))));
                    ui.add(label(found.about.as_str().into()));
                });
            });
        });
    }

    /// The button that installs a mod, or how far that is. Without an
    /// instance to install in, it leads to making one.
    pub(super) fn install_button(&mut self, ui: &mut Ui, folder: Option<&Path>, found: &Found) {
        let labels = self.labels;
        let install = style::main_action(Icon::Download, labels.install);
        let Some(folder) = folder else {
            if ui.add(install).clicked() {
                self.screen = Screen::New(new::Page::default());
            }
            return;
        };
        let what: What = (folder.to_owned(), found.site, found.id.clone());
        let mut installs = self.discover.installs.iter();
        if let Some(install) = installs.find(|install| install.what == what) {
            let bar = ProgressBar::new(install.job.progress.part());
            ui.add(bar.desired_width(110.0).fill(style::KUBERS));
            return;
        }
        let has = self.installed.has(folder, found.site, &found.id);
        if has == Some(true) {
            ui.label(style::heading(labels.installed, 14.0).color(style::KUBERS));
            return;
        }
        // Until it is known, a click might install it twice.
        if !ui.add_enabled(has.is_some(), install).clicked() {
            return;
        }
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

    /// Opens the page of a mod that was found, to install in the instance
    /// that is chosen.
    pub(super) fn open_found(&mut self, from: Screen, found: Found) {
        let mut fitting = self.instances.iter().flatten();
        let mut fitting = fitting.by_ref().filter(|one| one.help != Help::Nothing);
        let first = fitting.next().map(|one| one.folder.clone());
        let chosen = self.discover.folder.clone().filter(|_| first.is_some());
        let page = mod_page::Page::of_found(from, chosen.or(first), found);
        self.screen = Screen::Mod(Box::new(page));
    }
}

/// Shows where a mod is going to be.
fn place(ui: &Ui, rect: Rect) {
    let color = style::LINE.gamma_multiply(0.5);
    let icon = Rect::from_min_size(rect.min + vec2(0.0, 2.0), vec2(58.0, 58.0));
    ui.painter().rect_filled(icon, 10.0, color);
    for (down, width) in [(6.0, 0.22), (27.0, 0.12), (46.0, 0.5)] {
        let line = vec2(rect.width() * width, 10.0);
        let line = Rect::from_min_size(icon.right_top() + vec2(14.0, down), line);
        ui.painter().rect_filled(line, 5.0, color);
    }
}

/// Has a mod described in letters that the window has.
pub(super) fn readable(ctx: &Context, found: Found) -> Found {
    Found {
        name: title(ctx, &found.name),
        about: title(ctx, &found.about),
        ..found
    }
}

/// Leaves out what the letters of the window do not have, such as pictures.
pub(super) fn drawable(ctx: &Context, text: &str) -> String {
    let font = FontId::default();
    let has = |letter: &char| {
        let is_there = ctx.fonts_mut(|fonts| fonts.has_glyph(&font, *letter));
        is_there || letter.is_whitespace()
    };
    text.chars().filter(has).collect()
}

/// As [`drawable`], but something for a text that would have nothing left:
/// boxes tell a little more than nothing.
fn title(ctx: &Context, text: &str) -> String {
    let drawable = drawable(ctx, text);
    let drawable = drawable.trim();
    let shown = if drawable.is_empty() { text } else { drawable };
    shown.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(ids: &[&str]) -> Vec<Found> {
        let found = ids.iter().map(|id| Found {
            site: Site::Modrinth,
            id: (*id).to_owned(),
            name: String::new(),
            author: String::new(),
            about: String::new(),
            page: String::new(),
            icon: None,
            loaders: Vec::new(),
        });
        found.collect()
    }

    #[test]
    fn a_mod_that_comes_twice_is_shown_once_and_skipped_twice() {
        let mut page = Page::default();
        page.add(found(&["a", "b"]));
        page.add(found(&["b", "c"]));
        let ids: Vec<_> = page.found.iter().map(|found| found.id.as_str()).collect();
        assert_eq!(ids, ["a", "b", "c"]);
        assert_eq!((page.given, page.has_more), (4, true));
        page.add(Vec::new());
        assert!(!page.has_more);
    }
}
