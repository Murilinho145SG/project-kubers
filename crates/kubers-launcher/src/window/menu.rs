//! The menu beside every screen: where to go, the instances played last, and
//! the account in use.

use eframe::egui::{Align, Align2, FontId, Layout, Rect, Response, Sense, Shape, Ui, pos2, vec2};
use kubers_look::icon::Icon;
use kubers_look::tip::Tip;
use kubers_look::{stack, style};

use super::motion::mark;
use super::tiles::{inside, light};
use super::{Screen, Window, label, soft};
use crate::Instance;
use crate::keys::Act;

/// How many instances the menu has.
const RECENT: usize = 5;
const ACCOUNT: f32 = 62.0;

impl Window {
    pub(super) fn menu(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        ui.horizontal(|ui| {
            ui.scope(|ui| {
                if !self.has_logo {
                    ui.set_invisible();
                }
                stack::logo(ui, 38.0);
            });
            ui.add(label(style::heading("kubers", 22.0)));
        });
        ui.add_space(18.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        // A mod's page belongs to where the player came from.
        let root = std::iter::once(&self.screen).chain(self.trail.behind());
        let root = { root }.find(|screen| !matches!(screen, Screen::Mod(_)));
        let chosen = match root.unwrap_or(&self.screen) {
            Screen::Library => Some(0),
            Screen::Discover => Some(1),
            Screen::Skins => Some(2),
            Screen::Accounts => Some(3),
            Screen::Instance(_) | Screen::Mod(_) | Screen::New(_) => None,
        };
        let entries = [
            (Icon::Library, labels.library, Act::Library),
            (Icon::Discover, labels.discover, Act::Discover),
            (Icon::Skin, labels.skins, Act::Skins),
            (Icon::Accounts, labels.accounts, Act::Accounts),
        ];
        // What marks the chosen one lies below them all.
        let ground = ui.painter().add(Shape::Noop);
        let mut marked = None;
        for (at, (icon, text, act)) in entries.into_iter().enumerate() {
            let is_chosen = chosen == Some(at);
            let (rect, response, color) = line(ui, 42.0, is_chosen);
            if is_chosen {
                marked = Some(rect);
            }
            response.tip_with(text, &act.keys(ui.ctx()));
            let place =
                Rect::from_center_size(rect.left_center() + vec2(24.0, 0.0), vec2(19.0, 19.0));
            let id = response.id.with("chosen");
            let part = ui.ctx().animate_bool_with_time(id, is_chosen, 0.16);
            let tint = color.lerp_to_gamma(style::KUBERS, part);
            icon.image(19.0, tint).paint_at(ui, place);
            let font = FontId::proportional(15.0);
            let from = rect.left_center() + vec2(46.0, 0.0);
            ui.painter()
                .text(from, Align2::LEFT_CENTER, text, font, color);
            if response.clicked() {
                self.go(match at {
                    1 => Screen::Discover,
                    2 => Screen::Skins,
                    3 => Screen::Accounts,
                    _ => Screen::Library,
                });
            }
        }
        let recent: Vec<Instance> = self
            .instances
            .iter()
            .flatten()
            .take(RECENT)
            .cloned()
            .collect();
        if !recent.is_empty() {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.add(label(soft(labels.recent)));
            });
            for instance in &recent {
                // A low window has no room for all.
                if ui.available_height() < self.update_height() + ACCOUNT + 50.0 {
                    break;
                }
                marked = self.recent_line(ui, instance).or(marked);
            }
        }
        mark(ui, ground, marked);
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            self.account_line(ui);
            self.update_line(ui);
        });
    }

    /// Gives its place if it is the one that is open.
    fn recent_line(&mut self, ui: &mut Ui, instance: &Instance) -> Option<Rect> {
        let open = match &self.screen {
            Screen::Instance(page) => Some(&page.folder),
            _ => None,
        };
        let is_chosen = open == Some(&instance.folder);
        let (rect, response, color) = line(ui, 42.0, is_chosen);
        let place = Rect::from_center_size(rect.left_center() + vec2(24.0, 0.0), vec2(30.0, 30.0));
        self.pictures.cover(ui, &self.backend, instance, place);
        let around = if is_chosen {
            style::RAISED
        } else {
            style::MENU.lerp_to_gamma(style::PANEL, light(&response))
        };
        style::round_off(ui.painter(), place, 7, around);
        let words = Rect::from_min_max(pos2(place.right() + 9.0, rect.top()), rect.right_bottom());
        inside(ui, words.with_max_x(rect.right() - 20.0), |ui| {
            ui.add(label(style::soft(&instance.name, 14.0).color(color)));
        });
        if self.is_running(&instance.folder) {
            let at = rect.right_center() - vec2(12.0, 0.0);
            ui.painter().circle_filled(at, 4.0, style::KUBERS);
        }
        if response.clicked() {
            self.manage(instance);
        }
        self.instance_menu(&response, instance);
        is_chosen.then_some(rect)
    }

    fn account_line(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        let size = vec2(ui.available_width(), ACCOUNT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        super::tiles::card(ui, rect, Some(&response));
        let account = self.accounts.iter().find(|account| account.is_used);
        let account = account.cloned();
        inside(ui, rect.shrink2(vec2(12.0, 10.0)), |ui| {
            if let Some(account) = &account {
                let (place, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                self.face(ui.painter(), place, account);
            } else {
                super::library::badge(ui, Icon::AddAccount, 36.0, style::KUBERS);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let name = account
                    .as_ref()
                    .map_or(labels.no_account, |account| &account.name);
                ui.add(label(style::heading(name, 14.0)));
                ui.add(label(soft(labels.offline_account)));
            });
        });
        if response.clicked() {
            self.go(Screen::Accounts);
        }
    }
}

/// The ground of one line, and the color for what is on it.
fn line(ui: &mut Ui, height: f32, is_chosen: bool) -> (Rect, Response, eframe::egui::Color32) {
    let size = vec2(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let lit = light(&response);
    if is_chosen {
        return (rect, response, style::TEXT);
    }
    let fill = style::PANEL.gamma_multiply(lit);
    ui.painter().rect_filled(rect, 10.0, fill);
    let color = style::SOFT.lerp_to_gamma(style::TEXT, lit);
    (rect, response, color)
}
