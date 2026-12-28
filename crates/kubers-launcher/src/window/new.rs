//! Making an instance, or bringing one from another launcher.

use eframe::egui::{ComboBox, Rect, ScrollArea, Sense, Sides, TextEdit, Ui, UiBuilder, vec2};
use kubers_core::{Help, Kind};
use kubers_look::icon::Icon;
use kubers_look::{stack, style};

use super::{Screen, Window, label, soft};
use crate::jobs::Asked;
use crate::scenery::landscape;
use crate::{Answer, Other, Version};

#[derive(Default)]
pub(super) struct Page {
    name: String,
    chosen: Option<Version>,
    shows_all: bool,
    versions: Option<Asked<Answer<Vec<Version>>>>,
    others: Option<Asked<Answer<Vec<Other>>>>,
    /// The copy being made, which can take minutes.
    copy: Option<Asked<Answer<()>>>,
}

impl Window {
    pub(super) fn new_instance(&mut self, ui: &mut Ui, page: &mut Page) {
        let labels = self.labels;
        if let Some(done) = page.copy.as_mut().and_then(Asked::get) {
            if let Err(failure) = done.clone() {
                self.fail(&failure);
                page.copy = None;
            } else {
                self.read();
                self.leave_screen();
                return;
            }
        }
        let is_copying = page.copy.is_some();
        let (goes_back, wants_pack) = ui
            .horizontal(|ui| {
                let back = style::action(Icon::Back, labels.back);
                let packs = style::action(Icon::Discover, labels.find_packs);
                let back = ui.add_enabled(!is_copying, back).clicked();
                (back, ui.add_enabled(!is_copying, packs).clicked())
            })
            .inner;
        if wants_pack {
            self.discover.filters.switch(Kind::Pack);
            self.go(Screen::Discover);
            return;
        }
        ui.add_space(4.0);
        let is_made = ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let is_made = ui
                    .add_enabled_ui(!is_copying, |ui| self.draft(ui, page))
                    .inner;
                ui.add_space(14.0);
                self.others(ui, page);
                is_made
            })
            .inner;
        if is_made {
            self.leave_screen();
        } else if goes_back {
            self.go_back();
        }
    }

    /// The new instance being filled in. Tells whether it was made.
    fn draft(&mut self, ui: &mut Ui, page: &mut Page) -> bool {
        let labels = self.labels;
        let backend = &self.backend;
        let versions = page.versions.get_or_insert_with(|| {
            let backend = backend.clone();
            Asked::new(&self.wake, move || backend.versions())
        });
        let (versions, failure) = match versions.get() {
            Some(Ok(versions)) => (versions.as_slice(), None),
            Some(Err(failure)) => (&[][..], Some(failure.clone())),
            None => (&[][..], None),
        };
        if page.chosen.is_none() {
            page.chosen = versions.first().cloned();
        }
        let mut is_made = false;
        style::card().inner_margin(22).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let help = page.chosen.as_ref().map(|version| version.help);
                let has_kubers = help.is_some_and(|help| help != Help::Nothing);
                // The picture that the instance is going to have.
                let wide = (ui.available_width() * 0.45).clamp(240.0, 560.0);
                let (place, _) = ui.allocate_exact_size(vec2(wide, 270.0), Sense::hover());
                landscape(ui.painter(), place, page.name.trim());
                style::round_off(ui.painter(), place, 12, style::PANEL);
                let layers = Rect::from_center_size(place.center(), vec2(150.0, 150.0));
                let on_top = &mut ui.new_child(UiBuilder::new().max_rect(layers));
                stack::layers(on_top, 150.0, help, has_kubers);
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    ui.label(style::heading(labels.new_instance, 24.0));
                    ui.label(labels.name);
                    let field = TextEdit::singleline(&mut page.name)
                        .margin(vec2(10.0, 7.0))
                        .desired_width(340.0);
                    ui.add(field);
                    ui.label(labels.version);
                    ui.horizontal(|ui| {
                        let chosen = page.chosen.as_ref();
                        let chosen = chosen.map_or(labels.wait, |chosen| &chosen.minecraft);
                        let list = ComboBox::from_id_salt("version").width(180.0);
                        list.selected_text(chosen).show_ui(ui, |ui| {
                            let shown = versions.iter().filter(|version| {
                                page.shows_all
                                    || (version.is_finished && version.help != Help::Nothing)
                            });
                            for version in shown {
                                let is_chosen = page.chosen.as_ref() == Some(version);
                                if ui.selectable_label(is_chosen, &version.minecraft).clicked() {
                                    page.chosen = Some(version.clone());
                                }
                            }
                        });
                        ui.checkbox(&mut page.shows_all, labels.all_versions);
                    });
                    if let Some(help) = help {
                        ui.label(soft(self.words.help(help)));
                    }
                    if let Some(failure) = &failure {
                        ui.label(self.words.failure(failure));
                    }
                    ui.add_space(6.0);
                    let button = style::main_action(Icon::Add, labels.create);
                    let name = page.name.trim().to_owned();
                    let is_ready = !name.is_empty() && page.chosen.is_some();
                    is_made = ui.add_enabled(is_ready, button).clicked();
                });
            });
        });
        if let Some(version) = page.chosen.as_ref().filter(|_| is_made) {
            let (name, minecraft) = (page.name.trim().to_owned(), version.minecraft.clone());
            self.change(move |backend| backend.create(&name, &minecraft));
        }
        is_made
    }

    fn others(&mut self, ui: &mut Ui, page: &mut Page) {
        let backend = self.backend.clone();
        let others = page
            .others
            .get_or_insert_with(|| Asked::new(&self.wake, move || backend.others()));
        let Some(Ok(others)) = others.get() else {
            return;
        };
        if others.is_empty() {
            return;
        }
        let labels = self.labels;
        ui.label(style::heading(labels.bring, 19.0));
        ui.label(soft(labels.bring_about));
        let mut brought = None;
        for other in others.iter() {
            style::card().show(ui, |ui| {
                Sides::new().shrink_left().height(44.0).show(
                    ui,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.add(label(style::heading(&other.name, 15.0)));
                            let (launcher, version) = (&other.launcher, &other.minecraft);
                            let help = self.words.help(other.help);
                            let about = format!("{launcher} · Minecraft {version} · {help}");
                            ui.add(label(soft(about)));
                        });
                    },
                    |ui| {
                        let can_copy = page.copy.is_none() && other.help != Help::Nothing;
                        let button = style::action(Icon::Bring, labels.copy);
                        if ui.add_enabled(can_copy, button).clicked() {
                            brought = Some(other.clone());
                        }
                    },
                );
            });
        }
        if page.copy.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(labels.copying);
            });
        }
        if let Some(other) = brought {
            let backend = self.backend.clone();
            page.copy = Some(Asked::new(&self.wake, move || backend.bring(&other)));
        }
    }
}
