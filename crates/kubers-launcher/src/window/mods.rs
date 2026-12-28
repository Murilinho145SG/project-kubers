//! The mods that an instance has: finding one among them, turning it on or
//! off, and removing it.

use std::sync::Arc;

use eframe::egui::{Button, ScrollArea, Sense, Sides, TextEdit, Ui, vec2};
use kubers_core::Help;
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{menu, show, style};

use super::instance::Page;
use super::mod_page::named;
use super::tiles::{Tiles, card, inside};
use super::{Screen, Window, label, mod_page, nothing, soft};
use crate::jobs::Asked;
use crate::pictures::Pictures;
use crate::words::Labels;
use crate::{Backend, Instance, ModFile, Picture};

/// How high a mod is in the list.
const MOD: f32 = 62.0;

/// What can be done to a mod.
#[derive(Clone, Copy)]
enum Change {
    Switch(bool),
    Remove,
}

/// Which of the mods to show.
#[derive(Default)]
pub(super) struct Filter {
    text: String,
    /// Whether the player wants to type it now.
    pub(super) wants_text: bool,
}

impl Filter {
    /// Whether a mod is one that the player looks for: by its name, its file
    /// or its author.
    fn shows(&self, each: &ModFile) -> bool {
        let wanted = self.text.trim().to_lowercase();
        let about = each.about.as_ref();
        let known = about.map_or(["", ""], |about| [&about.name, &about.author]);
        let mut known = known.into_iter().chain([each.file.as_str()]);
        known.any(|text| text.to_lowercase().contains(&wanted))
    }
}

impl Window {
    pub(super) fn mods(&mut self, ui: &mut Ui, page: &mut Page, instance: &Instance) {
        let labels = self.labels;
        if instance.is_locked {
            self.locked_notice(ui, instance);
        }
        self.mods_head(ui, page, instance);
        ui.add_space(6.0);
        let mods = match &page.contents {
            None => {
                ui.label(soft(labels.wait));
                return;
            }
            Some((Err(failure), _)) => {
                ui.label(self.words.failure(failure));
                return;
            }
            Some((Ok(mods), _)) => mods,
        };
        let shown: Vec<_> = mods.iter().filter(|each| page.filter.shows(each)).collect();
        if mods.is_empty() {
            nothing(ui, Icon::Mods, labels.no_mods, labels.no_mods_about);
        } else if shown.is_empty() {
            nothing(
                ui,
                Icon::Search,
                labels.no_such_mod,
                labels.no_such_mod_about,
            );
        }
        let mut change: Option<(String, Change)> = None;
        let mut opened = None;
        // Until it is done, a second one could be about a file that is gone.
        let can_change = page.changes.is_empty() && !instance.is_locked;
        let (pictures, backend) = (&mut self.pictures, &self.backend);
        let tiles = Tiles::new(ui, 460.0, MOD);
        tiles.scroll(ui, ScrollArea::vertical(), shown.len(), |ui, rect, at| {
            let each = shown[at];
            let response = ui.interact(rect, ui.scope_id().with(&each.file), Sense::click());
            card(ui, rect, Some(&response));
            let mut is_opened = response.clicked();
            let row = |ui: &mut Ui| {
                ui.push_id(&each.file, |ui| {
                    mod_row(ui, pictures, backend, each, labels, can_change)
                })
                .inner
            };
            let mut what = inside(ui, rect.shrink2(vec2(12.0, 9.0)), row);
            menu::on(&response, |menu| {
                is_opened |= menu.offers(Icon::Manage, labels.details);
                let (icon, text) = if each.is_on {
                    (Icon::Stop, labels.turn_off)
                } else {
                    (Icon::Done, labels.turn_on)
                };
                if menu.offers_if(can_change, icon, text) {
                    what = Some(Change::Switch(!each.is_on));
                }
                if menu.offers(Icon::Folder, labels.mods_folder) {
                    show(instance.game.join("mods"));
                }
                menu.part();
                if menu.warns_if(can_change, Icon::Remove, labels.remove) {
                    what = Some(Change::Remove);
                }
            });
            if is_opened {
                opened = Some(each.clone());
            }
            if let Some(what) = what {
                change = Some((each.file.clone(), what));
            }
        });
        if let Some(file) = opened {
            let page = mod_page::Page::of_file(page.folder.clone(), file);
            self.go(Screen::Mod(Box::new(page)));
        }
        if let Some((file, what)) = change {
            let (backend, folder) = (self.backend.clone(), page.folder.clone());
            let asked = Asked::new(&self.wake, move || match what {
                Change::Switch(is_on) => backend.switch_mod(&folder, &file, is_on),
                Change::Remove => backend.remove_mod(&folder, &file),
            });
            page.changes.push(((), asked));
        }
    }

    /// What there is above the list: getting more, and finding one in it.
    fn mods_head(&mut self, ui: &mut Ui, page: &mut Page, instance: &Instance) {
        let labels = self.labels;
        let has_mods = matches!(&page.contents, Some((Ok(mods), _)) if !mods.is_empty());
        let left = |ui: &mut Ui| {
            let can_add = instance.help != Help::Nothing && !instance.is_locked;
            let add = ui.add_enabled(can_add, style::main_action(Icon::Add, labels.add_mods));
            if add.clicked() {
                self.discover.choose(&instance.folder);
                self.go(Screen::Discover);
            }
            let folder = style::action(Icon::Folder, labels.mods_folder);
            if ui.add(folder).clicked() {
                show(instance.game.join("mods"));
            }
        };
        let right = |ui: &mut Ui| {
            if !has_mods {
                return;
            }
            let field = TextEdit::singleline(&mut page.filter.text)
                .hint_text(labels.search_hint)
                .prefix(Icon::Search.image(16.0, style::SOFT))
                .margin(vec2(10.0, 7.0))
                .desired_width(ui.available_width().min(280.0));
            let field = ui.add(field);
            if std::mem::take(&mut page.filter.wants_text) {
                field.request_focus();
            }
        };
        Sides::new().height(34.0).show(ui, left, right);
    }
}

/// Shows a mod. Tells what the player wants done to it.
fn mod_row(
    ui: &mut Ui,
    pictures: &mut Pictures,
    backend: &Arc<dyn Backend>,
    each: &ModFile,
    labels: &Labels,
    can_change: bool,
) -> Option<Change> {
    let (name, about) = match &each.about {
        Some(told) => {
            let minecraft = told.minecraft.as_ref();
            let minecraft = minecraft.map(|versions| format!("Minecraft {versions}"));
            let about = [
                Some(told.version.clone()),
                Some(named(&told.loaders)),
                minecraft,
            ];
            let about: Vec<_> = about.into_iter().flatten().collect();
            (told.name.as_str(), about.join("  ·  "))
        }
        None => (each.file.as_str(), String::new()),
    };
    let left = |ui: &mut Ui| {
        let picture = Some(Picture::Mod(each.path.clone()));
        pictures.icon(ui, backend, picture, name, 42.0);
        ui.add_space(2.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let color = if each.is_on { style::TEXT } else { style::SOFT };
            ui.add(label(style::heading(name, 15.0).color(color)));
            ui.add(label(soft(about)));
        });
    };
    let right = |ui: &mut Ui| {
        ui.add_enabled_ui(can_change, |ui| {
            let switched = style::switch(ui, each.is_on);
            let icon = Button::image(Icon::Remove.image(17.0, style::SOFT));
            let removed = ui.add(icon);
            if can_change {
                switched.tip(labels.enabled);
                removed.tip(labels.remove);
            }
            let is_removed = removed.clicked().then_some(Change::Remove);
            is_removed.or(switched.clicked().then_some(Change::Switch(!each.is_on)))
        })
        .inner
    };
    let sides = Sides::new().shrink_left().height(44.0);
    sides.show(ui, left, right).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Told;

    #[test]
    fn a_mod_is_found_by_its_name_its_author_or_its_file() {
        let about = Told {
            name: "Just Enough Items".into(),
            version: String::new(),
            author: "mezz".into(),
            text: String::new(),
            loaders: Vec::new(),
            minecraft: None,
        };
        let each = ModFile {
            file: "jei-1.jar".into(),
            path: "jei-1.jar".into(),
            about: Some(about),
            is_on: true,
        };
        let shows = |text: &str| {
            let filter = Filter {
                text: text.into(),
                wants_text: false,
            };
            filter.shows(&each)
        };
        assert!(shows("") && shows(" enough ") && shows("MEZZ") && shows("jei-"));
        assert!(!shows("create"));
    }
}
