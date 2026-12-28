//! Getting around: from screen to screen, and what the keyboard does.

use std::path::Path;

use eframe::egui::{Button, Context, Id, Modal, Popup, Rect, Sides, Ui, pos2, vec2};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{frame, style, tip};

use super::tiles::inside;
use super::trail::Go;
use super::{Screen, Window, new};
use crate::keys::Act;

impl Window {
    pub(super) fn go(&mut self, screen: Screen) {
        self.trail.go(Go::To(screen));
    }

    pub(super) fn go_back(&mut self) {
        self.trail.go(Go::Back);
    }

    pub(super) fn go_forward(&mut self) {
        self.trail.go(Go::Forward);
    }

    /// Goes back for good, for this screen has nothing more to show.
    pub(super) fn leave_screen(&mut self) {
        self.trail.go(Go::Leave);
    }

    /// Shows another screen from the next picture on, if one was asked for.
    pub(super) fn follow_trail(&mut self, ctx: &Context) {
        if self.trail.follow(&mut self.screen, Screen::is_same) {
            self.entrance.begin(ctx);
            ctx.request_repaint();
        }
    }

    /// Does what the player asks for without pointing at it.
    pub(super) fn heed_keys(&mut self, ctx: &Context) {
        // A text field gives up the keyboard at Escape before this is asked.
        let is_typing = std::mem::replace(&mut self.is_typing, ctx.egui_wants_keyboard_input());
        if self.notice.is_some() || self.shows_keys || Popup::is_any_open(ctx) {
            return;
        }
        let Some(act) = Act::asked(ctx, is_typing) else {
            return;
        };
        match act {
            Act::Back => self.go_back(),
            Act::Forward => self.go_forward(),
            Act::Library => self.go(Screen::Library),
            Act::Discover => self.go(Screen::Discover),
            Act::Skins => self.go(Screen::Skins),
            Act::Accounts => self.go(Screen::Accounts),
            Act::New => self.go(Screen::New(new::Page::default())),
            Act::Search => {
                if let Screen::Instance(page) = &mut self.screen {
                    page.search();
                } else {
                    self.discover.filters.wants_text = true;
                    self.go(Screen::Discover);
                }
            }
            Act::Play => {
                if let Some(folder) = self.instance_in_sight().map(Path::to_owned) {
                    self.play(&folder);
                }
            }
            Act::Refresh => {
                self.pictures.refresh();
                self.discover.forget();
                self.read();
            }
            Act::Keys => self.shows_keys = true,
        }
    }

    /// The instance that the player looks at, or the one played last.
    fn instance_in_sight(&self) -> Option<&Path> {
        match &self.screen {
            Screen::Instance(page) => Some(&page.folder),
            Screen::Library => {
                let first = self.instances.iter().flatten().next()?;
                Some(&first.folder)
            }
            _ => None,
        }
    }

    /// The buttons in the bar at the top: back, forward, and what else the
    /// keyboard does.
    pub(super) fn arrows(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let bar = Rect::from_min_size(
            pos2(ui.max_rect().left() - 6.0, ui.ctx().viewport_rect().top()),
            vec2(120.0, frame::BAR),
        );
        inside(ui, bar.translate(vec2(0.0, 2.0)), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().button_padding = vec2(6.0, 6.0);
            for (icon, act, text, is_there) in [
                (Icon::Back, Act::Back, labels.back, self.trail.has_behind()),
                (
                    Icon::Forward,
                    Act::Forward,
                    labels.forward,
                    self.trail.has_ahead(),
                ),
                (Icon::Keys, Act::Keys, labels.keys, true),
            ] {
                let color = if is_there { style::SOFT } else { style::LINE };
                let button = Button::image(icon.image(17.0, color)).frame_when_inactive(false);
                let button = ui.add_enabled(is_there, button);
                if !button.tip_with(text, &act.keys(ui.ctx())).clicked() {
                    continue;
                }
                match act {
                    Act::Back => self.go_back(),
                    Act::Forward => self.go_forward(),
                    _ => self.shows_keys = true,
                }
            }
        });
    }

    /// Lists what the keyboard does, if the player wants to know.
    pub(super) fn keys(&mut self, ctx: &Context) {
        if !self.shows_keys {
            return;
        }
        let shown = Modal::new(Id::unique("keys"))
            .frame(style::card().inner_margin(24))
            .show(ctx, |ui| {
                ui.set_width(400.0);
                ui.horizontal(|ui| {
                    ui.add(Icon::Keys.image(24.0, style::KUBERS));
                    ui.label(style::heading(self.labels.keys, 21.0));
                });
                ui.add_space(6.0);
                for act in Act::all() {
                    Sides::new().height(24.0).show(
                        ui,
                        |ui| ui.label(self.words.act(act)),
                        |ui| tip::key(ui, &act.keys(ctx)),
                    );
                }
                ui.add_space(4.0);
                ui.label(super::soft(self.labels.mouse_about));
                ui.add_space(6.0);
                ui.button(self.labels.close).clicked()
            });
        if shown.inner || shown.should_close() {
            self.shows_keys = false;
        }
    }
}
