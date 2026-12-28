//! The first screen: the last played instance, large, all others, and mods to
//! find. Without any instance it shows how to begin.

use eframe::egui::{
    Align2, Button, Color32, FontId, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, vec2,
};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{stack, style};

use super::hero::{Shown, front};
use super::tiles::{Tiles, awaited, card, inside, light, outline};
use super::{Screen, Window, discover, instance, label, new, soft};
use crate::jobs::Asked;
use crate::scenery::landscape;
use crate::{Answer, Found, Instance, Stage};

/// How high the pictures on top are: a part of the window, within limits.
const HERO: std::ops::RangeInclusive<f32> = 270.0..=440.0;
const COVER: f32 = 122.0;
/// The least width of an instance's card, and its height.
const CARD: (f32, f32) = (250.0, 200.0);
const FOUND: (f32, f32) = (330.0, 84.0);
const STEP: (f32, f32) = (260.0, 92.0);
/// How many rows of mods to show.
const ROWS: usize = 4;

/// What most players have, once it is known.
#[derive(Default)]
pub(super) struct Popular {
    asked: Option<Asked<Answer<Vec<Found>>>>,
    found: Option<Vec<Found>>,
}

impl Window {
    pub(super) fn library(&mut self, ui: &mut Ui) {
        let Some(instances) = self.instances.clone() else {
            ui.label(soft(self.labels.wait));
            return;
        };
        let height = (ui.available_height() * 0.42).clamp(*HERO.start(), *HERO.end());
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if let Some(first) = instances.first() {
                if self.hero(ui, first, height, Shown::Library) {
                    self.manage(first);
                }
                ui.add_space(16.0);
                section(ui, Icon::Library, self.labels.your_instances);
                self.grid(ui, &instances);
            } else {
                self.welcome(ui, height);
                ui.add_space(6.0);
                self.steps(ui);
            }
            ui.add_space(10.0);
            self.popular(ui);
        });
    }

    fn welcome(&mut self, ui: &mut Ui, height: f32) {
        let labels = self.labels;
        let size = vec2(ui.available_width(), height);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        landscape(ui.painter(), rect, "kubers");
        front(ui, rect);
        style::round_off(ui.painter(), rect, 14, style::BACKGROUND);
        let words = Rect::from_min_max(
            pos2(rect.left() + 30.0, rect.bottom() - 150.0),
            rect.right_bottom() - vec2(30.0, 24.0),
        );
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(words));
        ui.add(label(style::heading(labels.first_instance, 34.0)));
        ui.add(label(style::soft(labels.first_instance_about, 15.0)));
        ui.add_space(8.0);
        let button = style::main_action(Icon::Add, labels.new_instance);
        if ui.add(button.min_size(vec2(0.0, 44.0))).clicked() {
            self.go(Screen::New(new::Page::default()));
        }
    }

    /// What there is to do before playing, and what of it is done.
    fn steps(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let has_account = !self.accounts.is_empty();
        let steps = [
            (
                Icon::AddAccount,
                labels.add,
                labels.account_step,
                has_account,
            ),
            (Icon::Game, labels.create, labels.instance_step, false),
            (Icon::Mods, labels.add_mods, labels.mods_step, false),
        ];
        let tiles = Tiles::few(ui, steps.len(), STEP.0, STEP.1);
        tiles.show(ui, steps.len(), |ui, rect, at| {
            let (icon, title, about, is_done) = steps[at];
            // The last one needs an instance first.
            let sense = if at == 2 {
                Sense::hover()
            } else {
                Sense::click()
            };
            let response = ui.interact(rect, ui.scope_id().with(at), sense);
            card(ui, rect, (at < 2).then_some(&response));
            inside(ui, rect.shrink(18.0), |ui| {
                let (icon, color) = if is_done {
                    (Icon::Done, style::KUBERS)
                } else {
                    (icon, style::TEXT)
                };
                badge(ui, icon, 46.0, color);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(6.0);
                    ui.add(label(style::heading(title, 16.0)));
                    ui.add(label(soft(about)));
                });
            });
            if response.clicked() {
                self.go(match at {
                    0 => Screen::Accounts,
                    _ => Screen::New(new::Page::default()),
                });
            }
        });
    }

    fn grid(&mut self, ui: &mut Ui, instances: &[Instance]) {
        let tiles = Tiles::new(ui, CARD.0, CARD.1);
        tiles.show(ui, instances.len() + 1, |ui, rect, at| {
            if let Some(instance) = instances.get(at) {
                self.card(ui, rect, instance);
            } else if new_card(ui, rect, self.labels.new_instance) {
                self.go(Screen::New(new::Page::default()));
            }
        });
    }

    fn card(&mut self, ui: &mut Ui, rect: Rect, instance: &Instance) {
        let labels = self.labels;
        let id = ui.scope_id().with(&instance.folder);
        let response = ui.interact(rect, id, Sense::click());
        card(ui, rect, Some(&response));
        let (cover, below) = rect.split_top_bottom_at_y(rect.top() + COVER);
        self.pictures.cover(ui, &self.backend, instance, cover);
        let (strip, below) = below.split_top_bottom_at_y(below.top() + 4.0);
        stack::strata(ui, strip, instance.help);
        style::round_off(ui.painter(), rect, 12, style::BACKGROUND);
        let lit = light(&response);
        outline(ui, rect, lit);

        inside(ui, below.shrink2(vec2(16.0, 10.0)), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    if instance.is_locked {
                        let lock = ui.add(Icon::Locked.image(14.0, style::KUBERS));
                        lock.tip(labels.locked);
                    }
                    ui.add(label(style::heading(&instance.name, 16.0)));
                });
                let mods = self.words.mods(instance.mods);
                let loaders = self.loaders(instance);
                let about = format!("Minecraft {} · {loaders} · {mods}", instance.minecraft);
                ui.add(label(soft(about)));
            });
        });
        let stage = self.stage_of(&instance.folder);
        if stage == Some(Stage::Playing) {
            let corner = Rect::from_min_size(cover.min + vec2(10.0, 10.0), cover.size());
            let ui = &mut ui.new_child(UiBuilder::new().max_rect(corner));
            style::chip(ui, Icon::Play, self.labels.running);
        } else if lit > 0.0 && stage.is_none() {
            let corner = cover.right_bottom() - vec2(54.0, 54.0);
            let place = Rect::from_min_size(corner, vec2(44.0, 44.0));
            let play = Button::image(Icon::Play.image(20.0, style::BACKGROUND));
            let play = play.fill(style::KUBERS).stroke(Stroke::NONE);
            let ui = &mut ui.new_child(UiBuilder::new().max_rect(place));
            ui.multiply_opacity(lit);
            let play = ui.put(place, play.corner_radius(22));
            if play.tip(self.labels.play).clicked() {
                self.play(&instance.folder);
            }
        }
        if response.clicked() {
            self.manage(instance);
        }
        self.instance_menu(&response, instance);
    }

    pub(super) fn manage(&mut self, instance: &Instance) {
        self.go(Screen::Instance(Box::new(instance::Page::new(instance))));
    }

    fn popular(&mut self, ui: &mut Ui) {
        let backend = &self.backend;
        let asked = self.popular.asked.get_or_insert_with(|| {
            let backend = backend.clone();
            Asked::new(&self.wake, move || backend.popular())
        });
        if self.popular.found.is_none() {
            self.popular.found = asked.get().map(|found| {
                // Without internet there are other things to do here.
                let found = found.clone().unwrap_or_default().into_iter();
                found
                    .map(|found| discover::readable(ui.ctx(), found))
                    .collect()
            });
        }
        let found = self.popular.found.clone();
        if found.as_ref().is_some_and(Vec::is_empty) {
            return;
        }
        section(ui, Icon::Popular, self.labels.popular);
        let tiles = Tiles::new(ui, FOUND.0, FOUND.1);
        let most = tiles.columns * ROWS;
        let count = found.as_ref().map_or(most, |found| found.len().min(most));
        // Whole rows look better, if there is one.
        let count = (count / tiles.columns).max(1) * tiles.columns;
        tiles.show(ui, count, |ui, rect, at| {
            let Some(found) = found.as_ref().map(|found| found.get(at)) else {
                awaited(ui, rect);
                return;
            };
            if let Some(found) = found {
                self.popular_mod(ui, rect, found);
            }
        });
    }

    fn popular_mod(&mut self, ui: &mut Ui, rect: Rect, found: &Found) {
        let response = ui.interact(rect, ui.scope_id().with(&found.id), Sense::click());
        card(ui, rect, Some(&response));
        inside(ui, rect.shrink2(vec2(14.0, 12.0)), |ui| {
            let icon = found.icon.clone().map(crate::Picture::Online);
            self.pictures
                .icon(ui, &self.backend, icon, &found.name, 56.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add_space(8.0);
                ui.add(label(style::heading(&found.name, 15.0)));
                ui.add(label(soft(&found.about)));
            });
        });
        self.found_menu(&response, found);
        if response.clicked() {
            self.open_found(found.clone());
        }
    }
}

/// The place where the next instance will be. Tells whether it was clicked.
fn new_card(ui: &mut Ui, rect: Rect, text: &str) -> bool {
    let response = ui.interact(rect, ui.scope_id().with("new"), Sense::click());
    let lit = light(&response);
    let color = style::SOFT.lerp_to_gamma(style::KUBERS, lit);
    let fill = style::PANEL.gamma_multiply(lit);
    ui.painter().rect_filled(rect, 12.0, fill);
    outline(ui, rect, lit);
    let icon = Rect::from_center_size(rect.center() - vec2(0.0, 16.0), vec2(30.0, 30.0));
    Icon::Add.image(30.0, color).paint_at(ui, icon);
    let at = rect.center() + vec2(0.0, 20.0);
    let font = FontId::proportional(15.0);
    ui.painter()
        .text(at, Align2::CENTER_CENTER, text, font, color);
    response.clicked()
}

/// What a part of the screen is about.
fn section(ui: &mut Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.set_min_height(30.0);
        ui.add(icon.image(20.0, style::KUBERS));
        ui.add(label(style::heading(text, 19.0)));
    });
    ui.add_space(2.0);
}

/// An icon on a ground of its own.
pub(super) fn badge(ui: &mut Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let ground = color.gamma_multiply(0.12);
    ui.painter().rect_filled(rect, size * 0.26, ground);
    let place = Rect::from_center_size(rect.center(), vec2(size, size) * 0.5);
    icon.image(size * 0.5, color).paint_at(ui, place);
}
