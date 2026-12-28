//! The accounts, of which only offline ones exist so far.

use eframe::egui::{Key, Rect, ScrollArea, Sense, Sides, TextEdit, Ui, vec2};
use kubers_look::icon::Icon;
use kubers_look::style;

use super::tiles::{Tiles, card, inside, outline};
use super::{Screen, Window, label, soft};
use crate::Account;
use crate::scenery::face;

#[derive(Default)]
pub(super) struct Page {
    name: String,
}

/// What the player wants with an account.
enum Wish {
    Use,
    Dress,
    Remove,
}

impl Window {
    pub(super) fn accounts(&mut self, ui: &mut Ui) {
        ui.label(style::heading(self.labels.accounts, 26.0));
        ui.add_space(8.0);
        style::card().inner_margin(22).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // The face that the account is going to have.
                let (place, _) = ui.allocate_exact_size(vec2(128.0, 128.0), Sense::hover());
                let name = self.accounts_page.name.trim();
                face(ui.painter(), place, name);
                style::round_off(ui.painter(), place, 14, style::PANEL);
                ui.add_space(14.0);
                ui.vertical(|ui| self.account_draft(ui));
            });
        });
        ui.add_space(10.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let accounts = self.accounts.clone();
            Tiles::new(ui, 420.0, 72.0).show(ui, accounts.len(), |ui, rect, at| {
                self.account(ui, rect, &accounts[at]);
            });
        });
    }

    fn account_draft(&mut self, ui: &mut Ui) {
        let labels = self.labels;
        ui.label(style::heading(labels.new_account, 20.0));
        ui.label(soft(labels.new_account_about));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let field = TextEdit::singleline(&mut self.accounts_page.name)
                .hint_text(labels.name)
                .char_limit(16)
                .margin(vec2(10.0, 7.0))
                .desired_width((ui.available_width() - 190.0).min(260.0));
            let field = ui.add(field);
            let is_entered = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let name = self.accounts_page.name.trim().to_owned();
            let button = style::main_action(Icon::AddAccount, labels.add);
            let is_clicked = ui.add_enabled(!name.is_empty(), button).clicked();
            if is_clicked || (is_entered && !name.is_empty()) {
                self.accounts_page.name.clear();
                self.news = None;
                self.change(move |backend| backend.add_account(&name));
            }
        });
        ui.label(soft(labels.name_rules));
    }

    fn account(&mut self, ui: &mut Ui, rect: Rect, account: &Account) {
        let labels = self.labels;
        card(ui, rect, None);
        if account.is_used {
            outline(ui, rect, true);
        }
        let left = |ui: &mut Ui| {
            let (place, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
            self.face(ui.painter(), place, account);
            style::round_off(ui.painter(), place, 8, style::PANEL);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(label(style::heading(&account.name, 16.0)));
                ui.add(label(soft(labels.offline_account)));
            });
        };
        let right = |ui: &mut Ui| {
            let mut wish = None;
            if ui.add(style::action(Icon::Remove, labels.remove)).clicked() {
                wish = Some(Wish::Remove);
            }
            if !account.is_used {
                let use_it = ui.button(labels.use_it).clicked();
                return wish.or(use_it.then_some(Wish::Use));
            }
            if ui.add(style::action(Icon::Skin, labels.skins)).clicked() {
                wish = Some(Wish::Dress);
            }
            ui.label(style::heading(labels.in_use, 14.0).color(style::KUBERS));
            ui.add(Icon::Good.image(17.0, style::KUBERS));
            wish
        };
        let sides = Sides::new().shrink_left().height(46.0);
        let wish = inside(ui, rect.shrink2(vec2(16.0, 13.0)), |ui| {
            ui.push_id(&account.id, |ui| sides.show(ui, left, right).1)
                .inner
        });
        let id = account.id.clone();
        match wish {
            Some(Wish::Use) => self.change(move |backend| backend.use_account(&id)),
            Some(Wish::Dress) => self.go(Screen::Skins),
            Some(Wish::Remove) => self.change(move |backend| backend.remove_account(&id)),
            None => {}
        }
    }
}
