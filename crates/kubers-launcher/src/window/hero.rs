//! An instance in large: its picture, with its name and the button to play it
//! in front.

use std::path::Path;

use eframe::egui::{Button, Color32, Rect, Sense, Sides, Stroke, Ui, Vec2, pos2, vec2};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{show, stack, style};

use super::tiles::inside;
use super::{Running, Window, label};
use crate::{Instance, Stage};

/// How big the button to play is.
const PLAY: Vec2 = vec2(170.0, 52.0);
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
        let is_open = self.stage_of(&instance.folder) == Some(Stage::Playing);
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
                            if rect.width() > NARROW && is_open {
                                style::chip(ui, Icon::Play, labels.running);
                            } else if rect.width() > NARROW {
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
    /// How far the game of an instance is, if it was started.
    pub(super) fn stage_of(&self, folder: &Path) -> Option<Stage> {
        let mut running = self.running.iter();
        let (_, own) = running.find(|(running, _)| running == folder)?;
        Some(own.job.stage())
    }

    /// The button that plays an instance or closes its game, or how far it is
    /// between. All are as high, so that nothing beside them moves.
    fn play_button(&mut self, ui: &mut Ui, folder: &Path) {
        let labels = self.labels;
        let running = self.running.iter().find(|(running, _)| running == folder);
        let Some((_, Running { job, .. })) = running else {
            let text = style::heading(labels.play, 19.0).color(style::BACKGROUND);
            let icon = Icon::Play.image(20.0, style::BACKGROUND);
            let button = Button::image_and_text(icon, text)
                .fill(style::KUBERS)
                .stroke(Stroke::NONE)
                .min_size(PLAY);
            if ui.add(button).clicked() {
                self.play(folder);
            }
            return;
        };
        let stage = job.stage();
        let can_stop = !job.progress.is_cancelled();
        if stage == Stage::Playing {
            let text = style::heading(labels.stop, 16.0);
            let icon = Icon::Stop.image(18.0, style::KUBERS);
            let button = Button::image_and_text(icon, text)
                .stroke(Stroke::new(1.0, style::KUBERS.gamma_multiply(0.6)))
                .min_size(PLAY);
            if ui.add_enabled(can_stop, button).clicked() {
                job.progress.cancel();
            }
            return;
        }
        let (rect, _) = ui.allocate_exact_size(vec2(250.0, PLAY.y), Sense::hover());
        ui.painter().rect_filled(rect, 8.0, style::RAISED);
        let id = ui.scope_id().with("part");
        let part = job.progress.part().clamp(0.0, 1.0);
        let part = ui.ctx().animate_value_with_time(id, part, 0.3);
        let (done, _) = rect.split_left_right_at_fraction(part);
        ui.painter()
            .with_clip_rect(done)
            .rect_filled(rect, 8.0, style::DEEP);
        let (words, stop) = rect.split_left_right_at_x(rect.right() - PLAY.y);
        inside(ui, words.shrink2(vec2(16.0, 0.0)), |ui| {
            ui.add(label(style::heading(self.words.stage(stage), 14.0)));
        });
        let button = Button::image(Icon::Close.image(18.0, style::SOFT)).frame(false);
        let stop = ui.add_enabled_ui(can_stop, |ui| ui.put(stop, button)).inner;
        if stop.tip(labels.cancel).clicked() {
            job.progress.cancel();
        }
    }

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
