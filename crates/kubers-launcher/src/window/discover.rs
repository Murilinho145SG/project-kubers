//! Finding mods and modpacks.

use std::path::{Path, PathBuf};

use eframe::egui::{
    Align, Context, FontId, Layout, Rect, Response, ScrollArea, Sense, Sides, Ui, vec2,
};
use kubers_core::{Help, Kind};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{menu, show, style};

use super::filters::Filters;
use super::mod_page::named;
use super::motion::pulse;
use super::tiles::{Tiles, awaited, card, inside};
use super::{Screen, Window, label, mod_page, new, nothing, soft};
use crate::jobs::Asked;
use crate::{Answer, Found, Picture, Search};

/// How many rows before the end the next mods are asked for, so that players
/// seldom see it.
const AHEAD: usize = 6;
/// How many empty cards stand for the first mods until they are there.
const PLACES: usize = 24;

#[derive(Default)]
pub(super) struct Page {
    pub(super) filters: Filters,
    /// The instance to install in; without one, the first that takes mods.
    folder: Option<PathBuf>,
    found: Vec<Found>,
    /// How many the site has given, some of them maybe twice.
    given: usize,
    has_more: bool,
    /// Whether another search began, which is shown from its top.
    is_new: bool,
    asked: Option<Asked<Answer<Vec<Found>>>>,
    /// What was searched for to find what is shown.
    is_for: Option<Search>,
    failure: Option<String>,
}

impl Page {
    /// Installs in this instance from now on.
    pub(super) fn choose(&mut self, folder: &Path) {
        self.folder = Some(folder.to_owned());
        self.filters.switch(Kind::Mod);
    }

    /// Searches again when it is shown next.
    pub(super) fn forget(&mut self) {
        self.is_for = None;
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
    pub(super) fn discover(&mut self, ui: &mut Ui) {
        self.discover_head(ui);
        let instances = self.instances.clone().unwrap_or_default();
        let fitting = instances.iter().filter(|one| one.help != Help::Nothing);
        let fitting: Vec<_> = fitting.collect();
        let folder = self.discover.folder.as_ref();
        let chosen = fitting.iter().find(|one| Some(&one.folder) == folder);
        // Rather one that takes mods right away.
        let first = fitting.iter().find(|one| !one.is_locked);
        let chosen = chosen.or(first).or(fitting.first()).copied();
        let is_mods = self.discover.filters.kind == Kind::Mod;
        if is_mods && chosen.is_none() {
            self.no_instance(ui);
            return;
        }
        ui.add_space(4.0);
        let is_asked = self.search_field(ui);
        ui.add_space(2.0);
        let chosen = self.filters(ui, &fitting, chosen);
        ui.add_space(6.0);

        let folder = chosen.as_ref().map(|one| one.folder.clone());
        self.discover.folder.clone_from(&folder);
        let search = self.discover.filters.search(chosen.as_ref());
        let site = search.site;
        if is_asked || self.discover.is_for.as_ref() != Some(&search) {
            self.discover.is_for = Some(search);
            self.discover.clear();
            self.search();
            // Players also put files in the folder themselves.
            self.installed.refresh();
        }
        let folder = folder.filter(|_| is_mods);
        if let Some(instance) = chosen.filter(|one| is_mods && one.is_locked) {
            self.locked_notice(ui, &instance);
        }
        if let Some(folder) = &folder {
            self.installed
                .follow(folder, site, &self.backend, &self.wake);
        }
        self.collect_found(ui.ctx());
        self.results(ui, folder.as_deref());
    }

    /// Mods have nowhere to go yet.
    fn no_instance(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let about = labels.no_instance_about;
        nothing(ui, Icon::Discover, labels.first_instance, about);
        ui.vertical_centered(|ui| {
            let button = style::main_action(Icon::Add, labels.new_instance);
            if ui.add(button).clicked() {
                self.go(Screen::New(new::Page::default()));
            }
        });
    }

    /// Asks for what comes after what is shown.
    fn search(&mut self) {
        let page = &mut self.discover;
        let Some(search) = page.is_for.clone() else {
            return;
        };
        page.failure = None;
        page.has_more = false;
        let (backend, skip) = (self.backend.clone(), page.given);
        page.asked = Some(Asked::new(&self.wake, move || {
            backend.search(&search, skip)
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

    fn results(&mut self, ui: &mut Ui, folder: Option<&Path>) {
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
                self.search();
            }
        }
        let is_waiting = self.discover.asked.is_some();
        let has_failed = self.discover.failure.is_some();
        // Taken out while they are shown, for there may be thousands.
        let all = std::mem::take(&mut self.discover.found);
        let owned = folder.filter(|_| self.discover.filters.hides_installed);
        let owned = owned.and_then(|folder| {
            let site = self.discover.is_for.as_ref()?.site;
            self.installed.of(folder, site)
        });
        let is_new = |found: &&Found| owned.is_none_or(|owned| !owned.contains(&found.id));
        let found: Vec<&Found> = all.iter().filter(is_new).collect();
        if found.is_empty() && !is_waiting && !self.discover.has_more {
            if !has_failed {
                let title = match self.discover.filters.kind {
                    Kind::Mod => labels.nothing_found,
                    Kind::Pack => labels.no_pack_found,
                };
                nothing(ui, Icon::Search, title, labels.nothing_found_about);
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
            let Some(found) = found.get(at).copied() else {
                awaited(ui, rect);
                place(ui, within);
                return;
            };
            let response = ui.interact(rect, ui.scope_id().with(&found.id), Sense::click());
            card(ui, rect, Some(&response));
            self.found_menu(&response, found);
            if response.clicked() {
                opened = Some(found.clone());
            }
            inside(ui, within, |ui| {
                ui.push_id(&found.id, |ui| self.found(ui, folder, found));
            });
        });
        let is_near = shown.end + tiles.columns * AHEAD >= found.len();
        self.discover.found = all;
        if is_near && self.discover.has_more && !is_waiting {
            self.search();
        }
        if let Some(found) = opened {
            self.open_found(found);
        }
    }

    fn found(&mut self, ui: &mut Ui, folder: Option<&Path>, found: &Found) {
        // Installing comes first, for the rest takes what room it leaves.
        let layout = Layout::right_to_left(Align::Center);
        ui.with_layout(layout, |ui| {
            // As wide for each, so that they stand below each other.
            ui.allocate_ui_with_layout(vec2(128.0, 34.0), layout, |ui| {
                ui.set_min_width(128.0);
                self.install_button(ui, folder, found);
            });
            ui.allocate_ui_with_layout(vec2(74.0, 24.0), layout, |ui| {
                ui.set_min_width(74.0);
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.add(label(soft(self.words.count(found.downloads))));
                ui.add(Icon::Download.image(14.0, style::SOFT));
            })
            .response
            .tip(self.labels.downloads);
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

    /// What can be done with a mod that was found, with the right button.
    pub(super) fn found_menu(&mut self, response: &Response, found: &Found) {
        let labels = self.labels;
        menu::on(response, |menu| {
            if menu.offers(Icon::Manage, labels.details) {
                self.open_found(found.clone());
            }
            if menu.offers(Icon::Page, labels.page) {
                show(&found.page);
            }
            if menu.offers(Icon::Copy, labels.copy_link) {
                response.ctx.copy_text(found.page.clone());
            }
        });
    }

    /// Opens the page of a mod that was found, to install in the instance
    /// that is chosen.
    pub(super) fn open_found(&mut self, found: Found) {
        let mut fitting = self.instances.iter().flatten();
        let mut fitting = fitting.by_ref().filter(|one| one.help != Help::Nothing);
        let first = fitting.next().map(|one| one.folder.clone());
        let chosen = self.discover.folder.clone().filter(|_| first.is_some());
        let page = mod_page::Page::of_found(chosen.or(first), found);
        self.go(Screen::Mod(Box::new(page)));
    }
}

/// Shows where a mod is going to be.
fn place(ui: &Ui, rect: Rect) {
    let color = style::LINE.gamma_multiply(0.5 * pulse(ui));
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
    use kubers_core::Site;

    use super::*;

    fn found(ids: &[&str]) -> Vec<Found> {
        let found = ids.iter().map(|id| Found {
            site: Site::Modrinth,
            kind: Kind::Mod,
            downloads: 0,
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
