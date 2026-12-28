//! One instance: its mods, what is wrong with them, and its settings.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{Button, ScrollArea, Sense, Sides, Slider, TextEdit, Ui, vec2};
use kubers_look::icon::Icon;
use kubers_look::{show, style};

use super::hero::Shown;
use super::mod_page::named;
use super::notice::report_text;
use super::tiles::{Tiles, card, inside};
use super::{Screen, Window, label, mod_page, nothing, soft};
use crate::jobs::{Asked, finished};
use crate::pictures::Pictures;
use crate::{Answer, Backend, Instance, ModFile, Picture};

/// The least and most memory to choose from, in gigabytes.
const MEMORY: std::ops::RangeInclusive<u32> = 2..=24;

/// How high a mod is in the list.
const MOD: f32 = 62.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Mods,
    Problems,
    Settings,
}

/// What can be done to a mod.
enum Change {
    Switch(bool),
    Remove,
}

type Contents = (Answer<Vec<ModFile>>, Answer<Option<String>>);

pub(super) struct Page {
    pub(super) folder: PathBuf,
    tab: Tab,
    name: String,
    gigabytes: u32,
    is_removing: bool,
    contents: Option<Contents>,
    reading: Vec<((), Asked<Contents>)>,
    changes: Vec<((), Asked<Answer<()>>)>,
    /// The mod whose page the player wants to see.
    opened: Option<ModFile>,
}

impl Page {
    pub(super) fn new(instance: &Instance) -> Self {
        Self {
            folder: instance.folder.clone(),
            tab: Tab::Mods,
            name: instance.name.clone(),
            gigabytes: instance.memory / 1024,
            is_removing: false,
            contents: None,
            reading: Vec::new(),
            changes: Vec::new(),
            opened: None,
        }
    }
}

impl Page {
    /// Has the mods read again, for they were changed elsewhere.
    pub(super) fn forget(&mut self) {
        self.contents = None;
    }
}

impl Window {
    pub(super) fn instance(&mut self, ui: &mut Ui, mut page: Page) {
        let instances = self.instances.iter().flatten();
        let mut own = instances.filter(|instance| instance.folder == page.folder);
        let Some(instance) = own.next().cloned() else {
            // It was removed, and the library is what is shown then.
            return;
        };
        self.collect_page(&mut page);
        let labels = self.labels;
        let height = (ui.available_height() * 0.3).clamp(210.0, 300.0);
        let mut goes_back = self.hero(ui, &instance, height, Shown::OwnPage);
        ui.add_space(6.0);
        let problems = page.contents.as_ref();
        let has_problems = problems.is_some_and(|(_, problems)| matches!(problems, Ok(Some(_))));
        ui.horizontal(|ui| {
            for (tab, icon, name) in [
                (Tab::Mods, Icon::Mods, labels.mods),
                (Tab::Problems, Icon::Problem, labels.problems),
                (Tab::Settings, Icon::Settings, labels.settings),
            ] {
                let is_chosen = page.tab == tab;
                let color = match (tab == Tab::Problems && has_problems, is_chosen) {
                    (true, _) => style::WARNING,
                    (false, true) => style::KUBERS,
                    (false, false) => style::SOFT,
                };
                let text = style::heading(name, 15.0);
                let text = if has_problems && tab == Tab::Problems {
                    text.color(color)
                } else {
                    text
                };
                let button = Button::selectable(is_chosen, (icon.image(17.0, color), text));
                if ui.add(button).clicked() {
                    page.tab = tab;
                }
            }
        });
        ui.add_space(8.0);
        match page.tab {
            Tab::Mods => {
                if has_problems {
                    let notice = style::notice(style::WARNING).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(label(self.words.has_problems().into()));
                    });
                    let notice = notice.response.interact(Sense::click());
                    if notice.clicked() {
                        page.tab = Tab::Problems;
                    }
                }
                goes_back |= self.mods(ui, &mut page, &instance);
                if let Some(file) = page.opened.take() {
                    let folder = page.folder.clone();
                    let from = Screen::Instance(Box::new(page));
                    self.screen =
                        Screen::Mod(Box::new(mod_page::Page::of_file(from, folder, file)));
                    return;
                }
            }
            Tab::Problems => match &page.contents {
                None => {
                    ui.label(soft(labels.wait));
                }
                Some((_, Ok(Some(report)))) => {
                    let height = ui.available_height() - 30.0;
                    style::card().show(ui, |ui| report_text(ui, report, height));
                }
                Some((_, Ok(None))) => {
                    nothing(ui, Icon::Good, labels.no_problems, labels.no_problems_about);
                }
                Some((_, Err(failure))) => {
                    ui.label(self.words.failure(failure));
                }
            },
            Tab::Settings => self.settings(ui, &mut page, &instance),
        }
        // Something on the page may have led elsewhere already.
        if !goes_back && matches!(self.screen, Screen::Library) {
            self.screen = Screen::Instance(Box::new(page));
        }
    }

    fn collect_page(&mut self, page: &mut Page) {
        for ((), contents) in finished(&mut page.reading) {
            page.contents = Some(contents);
        }
        let mut is_stale = page.contents.is_none() && page.reading.is_empty();
        for ((), done) in finished(&mut page.changes) {
            if let Err(failure) = done {
                self.fail(&failure);
            }
            self.read();
            is_stale = true;
        }
        if is_stale {
            let (backend, folder) = (self.backend.clone(), page.folder.clone());
            let asked = Asked::new(&self.wake, move || {
                (backend.mods(&folder), backend.problems(&folder))
            });
            page.reading.push(((), asked));
        }
    }

    /// Lists the mods. Tells whether the player left for other ones.
    fn mods(&mut self, ui: &mut Ui, page: &mut Page, instance: &Instance) -> bool {
        let labels = self.labels;
        let mut leaves = false;
        ui.horizontal(|ui| {
            let can_add = instance.help != kubers_core::Help::Nothing;
            let add = ui.add_enabled(can_add, style::main_action(Icon::Add, labels.add_mods));
            if add.clicked() {
                self.discover.choose(&instance.folder);
                self.screen = Screen::Discover;
                leaves = true;
            }
            if ui
                .add(style::action(Icon::Folder, labels.mods_folder))
                .clicked()
            {
                show(instance.game.join("mods"));
            }
        });
        ui.add_space(6.0);
        let mods = match &page.contents {
            None => {
                ui.label(soft(labels.wait));
                return leaves;
            }
            Some((Err(failure), _)) => {
                ui.label(self.words.failure(failure));
                return leaves;
            }
            Some((Ok(mods), _)) => mods,
        };
        if mods.is_empty() {
            nothing(ui, Icon::Mods, labels.no_mods, labels.no_mods_about);
        }
        let mut change: Option<(String, Change)> = None;
        let mut opened = None;
        // Until it is done, a second one could be about a file that is gone.
        let can_change = page.changes.is_empty();
        let (pictures, backend) = (&mut self.pictures, &self.backend);
        let tiles = Tiles::new(ui, 460.0, MOD);
        tiles.scroll(ui, ScrollArea::vertical(), mods.len(), |ui, rect, at| {
            let each = &mods[at];
            let response = ui.interact(rect, ui.scope_id().with(&each.file), Sense::click());
            card(ui, rect, Some(&response));
            if response.clicked() {
                opened = Some(each.clone());
            }
            let row = |ui: &mut Ui| {
                ui.push_id(&each.file, |ui| {
                    ui.add_enabled_ui(can_change, |ui| {
                        mod_row(ui, pictures, backend, each, labels.remove)
                    })
                    .inner
                })
                .inner
            };
            if let Some(what) = inside(ui, rect.shrink2(vec2(12.0, 9.0)), row) {
                change = Some((each.file.clone(), what));
            }
        });
        page.opened = opened;
        if let Some((file, what)) = change {
            let (backend, folder) = (self.backend.clone(), page.folder.clone());
            let asked = Asked::new(&self.wake, move || match what {
                Change::Switch(is_on) => backend.switch_mod(&folder, &file, is_on),
                Change::Remove => backend.remove_mod(&folder, &file),
            });
            page.changes.push(((), asked));
        }
        leaves
    }

    fn settings(&mut self, ui: &mut Ui, page: &mut Page, instance: &Instance) {
        let labels = self.labels;
        style::card().inner_margin(22).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(labels.name);
            let field = TextEdit::singleline(&mut page.name).margin(vec2(10.0, 7.0));
            ui.add(field.desired_width(360.0));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add(Icon::Memory.image(18.0, style::KUBERS));
                ui.label(labels.memory);
            });
            ui.spacing_mut().slider_width = 360.0;
            ui.add(
                Slider::new(&mut page.gigabytes, MEMORY)
                    .suffix(" GB")
                    .trailing_fill(true),
            );
            ui.label(soft(labels.memory_about));
            ui.add_space(10.0);
            let name = page.name.trim().to_owned();
            let memory = page.gigabytes * 1024;
            let is_new = name != instance.name || memory != instance.memory;
            let save = style::main_action(Icon::Done, labels.save);
            if ui.add_enabled(is_new && !name.is_empty(), save).clicked() {
                let folder = page.folder.clone();
                self.change(move |backend| backend.change(&folder, &name, memory));
            }
        });
        ui.add_space(10.0);
        let is_running = self.is_running(&page.folder);
        if !page.is_removing {
            let button = style::action(Icon::Remove, labels.remove_instance);
            page.is_removing = ui.add_enabled(!is_running, button).clicked();
            return;
        }
        style::notice(style::WARNING).show(ui, |ui| {
            ui.label(self.words.confirm_removal(&instance.name));
            ui.horizontal(|ui| {
                let button = style::action(Icon::Remove, labels.remove_instance);
                if ui.add_enabled(!is_running, button).clicked() {
                    let folder = page.folder.clone();
                    self.change(move |backend| backend.remove(&folder));
                    page.is_removing = false;
                }
                if ui.button(labels.cancel).clicked() {
                    page.is_removing = false;
                }
            });
        });
    }
}

/// Shows a mod. Tells what the player wants done to it.
fn mod_row(
    ui: &mut Ui,
    pictures: &mut Pictures,
    backend: &Arc<dyn Backend>,
    each: &ModFile,
    remove: &str,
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
        let switched = style::switch(ui, each.is_on).clicked();
        let icon = Button::image(Icon::Remove.image(17.0, style::SOFT));
        let is_removed = ui.add(icon).on_hover_text(remove).clicked();
        is_removed
            .then_some(Change::Remove)
            .or(switched.then_some(Change::Switch(!each.is_on)))
    };
    let sides = Sides::new().shrink_left().height(44.0);
    sides.show(ui, left, right).1
}
