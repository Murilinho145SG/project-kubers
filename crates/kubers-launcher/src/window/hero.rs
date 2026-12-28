//! An instance in large: its picture, with its name and the button to play it
//! in front.

use eframe::egui::{Color32, Rect, Sense, Sides, Ui, pos2, vec2};
use kubers_look::icon::Icon;
use kubers_look::{show, stack, style};

use super::tiles::inside;
use super::{Window, label};
use crate::Instance;

const STRIP: f32 = 5.0;
const EDGE: f32 = 26.0;
const WORDS: f32 = 82.0;
/// Up to here there is no room for all that is told of an instance.
const NARROW: f32 = 680.0;

/// Where it is shown, which decides what there is beside playing.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    Library,
    OwnPage,
}

impl Window {
    /// Tells whether the player goes to the instance's page, or back from it.
    pub(super) fn hero(
        &mut self,
        ui: &mut Ui,
        instance: &Instance,
        height: f32,
        shown: Shown,
    ) -> bool {
        let size = vec2(ui.available_width(), height);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        self.pictures.cover(ui, &self.backend, instance, rect);
        front(ui, rect);
        let (_, strip) = rect.split_top_bottom_at_y(rect.bottom() - STRIP);
        stack::strata(ui, strip, instance.help);
        style::round_off(ui.painter(), rect, 14, style::BACKGROUND);

        let labels = self.labels;
        let loaders = self.loaders(instance);
        let mut goes = false;
        if shown == Shown::OwnPage {
            let corner = Rect::from_min_size(rect.min + vec2(16.0, 14.0), vec2(200.0, 34.0));
            goes = inside(ui, corner, |ui| {
                ui.add(style::action(Icon::Back, labels.back)).clicked()
            });
        }
        let bottom = rect.bottom() - STRIP - 20.0;
        let words = Rect::from_min_max(
            pos2(rect.left() + EDGE, bottom - WORDS),
            pos2(rect.right() - EDGE, bottom),
        );
        inside(ui, words, |ui| {
            Sides::new().shrink_left().height(WORDS).show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.add(label(style::heading(&instance.name, 34.0)));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            style::chip(
                                ui,
                                Icon::Game,
                                &format!("Minecraft {}", instance.minecraft),
                            );
                            style::chip(ui, Icon::Loader, &loaders);
                            style::chip(ui, Icon::Mods, &self.words.mods(instance.mods));
                            if rect.width() > NARROW {
                                let played = self.words.played(instance.played);
                                style::chip(ui, Icon::Time, &played);
                            }
                        });
                    });
                },
                |ui| {
                    self.play_button(ui, &instance.folder);
                    if shown == Shown::OwnPage {
                        let folder = style::action(Icon::Folder, labels.game_folder);
                        if ui.add(folder).clicked() {
                            show(&instance.game);
                        }
                    } else {
                        let manage = style::action(Icon::Settings, labels.manage);
                        goes |= ui.add(manage).clicked();
                    }
                },
            );
        });
        goes
    }
}

impl Window {
    /// Names what loads the mods of an instance, or could.
    pub(super) fn loaders(&self, instance: &Instance) -> String {
        if instance.loaders.is_empty() {
            self.words.kinds(instance.help).to_owned()
        } else {
            instance.loaders.join(" + ")
        }
    }
}

/// Darkens the lower part of a picture, for words to stand on.
pub(super) fn front(ui: &Ui, rect: Rect) {
    let lower = rect.split_top_bottom_at_fraction(0.42).1;
    let dark = style::BACKGROUND.gamma_multiply(0.94);
    style::fade(ui.painter(), lower, Color32::TRANSPARENT, dark);
}
