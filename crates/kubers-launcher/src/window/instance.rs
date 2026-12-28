//! One instance: its mods, what is wrong with them, and its settings.

use std::path::PathBuf;

use eframe::egui::{Button, Sense, Slider, TextEdit, Ui, vec2};
use kubers_look::icon::Icon;
use kubers_look::style;

use super::hero::Shown;
use super::mods::Filter;
use super::notice::report_text;
use super::{Window, label, nothing, soft};
use crate::jobs::{Asked, finished};
use crate::{Answer, Instance, ModFile};

/// The least and most memory to choose from, in gigabytes.
const MEMORY: std::ops::RangeInclusive<u32> = 2..=24;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Mods,
    Problems,
    Settings,
}

type Contents = (Answer<Vec<ModFile>>, Answer<Option<String>>);

pub(super) struct Page {
    pub(super) folder: PathBuf,
    tab: Tab,
    name: String,
    gigabytes: u32,
    is_removing: bool,
    pub(super) contents: Option<Contents>,
    /// Whether the mods may have changed since they were read.
    is_stale: bool,
    reading: Vec<((), Asked<Contents>)>,
    pub(super) changes: Vec<((), Asked<Answer<()>>)>,
    pub(super) filter: Filter,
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
            is_stale: true,
            reading: Vec::new(),
            changes: Vec::new(),
            filter: Filter::default(),
        }
    }

    /// The page as it asks whether to remove the instance.
    pub(super) fn removing(instance: &Instance) -> Self {
        Self {
            tab: Tab::Settings,
            is_removing: true,
            ..Self::new(instance)
        }
    }

    /// Has the mods read again, for they may have been changed elsewhere.
    pub(super) fn refresh(&mut self) {
        self.is_stale = true;
    }

    /// Lets the player type which of the mods to show.
    pub(super) fn search(&mut self) {
        self.tab = Tab::Mods;
        self.filter.wants_text = true;
    }
}

impl Window {
    pub(super) fn instance(&mut self, ui: &mut Ui, page: &mut Page) {
        let instances = self.instances.iter().flatten();
        let mut own = instances.filter(|instance| instance.folder == page.folder);
        let Some(instance) = own.next().cloned() else {
            // It was removed.
            self.leave_screen();
            return;
        };
        self.collect_page(page);
        let labels = self.labels;
        let height = (ui.available_height() * 0.3).clamp(210.0, 300.0);
        if self.hero(ui, &instance, height, Shown::OwnPage) {
            self.go_back();
        }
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
                self.mods(ui, page, &instance);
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
            Tab::Settings => self.settings(ui, page, &instance),
        }
    }

    fn collect_page(&mut self, page: &mut Page) {
        for ((), contents) in finished(&mut page.reading) {
            page.contents = Some(contents);
        }
        for ((), done) in finished(&mut page.changes) {
            if let Err(failure) = done {
                self.fail(&failure);
            }
            self.read();
            page.is_stale = true;
        }
        if std::mem::take(&mut page.is_stale) {
            let (backend, folder) = (self.backend.clone(), page.folder.clone());
            let asked = Asked::new(&self.wake, move || {
                (backend.mods(&folder), backend.problems(&folder))
            });
            page.reading.push(((), asked));
        }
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
            ui.horizontal(|ui| {
                if style::switch(ui, instance.is_locked).clicked() {
                    self.lock(&page.folder, !instance.is_locked);
                }
                ui.label(labels.lock);
            });
            ui.label(soft(labels.lock_about));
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
