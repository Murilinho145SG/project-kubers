//! What can be done to an instance from wherever it is shown, with the right
//! button.

use std::path::Path;

use eframe::egui::{Response, Sides, Ui};
use kubers_core::Help;
use kubers_look::icon::Icon;
use kubers_look::{menu, show, style};

use super::{Screen, Window, instance};
use crate::Instance;

impl Window {
    /// Whether the mods of an instance are to stay as they are.
    pub(super) fn is_locked(&self, folder: &Path) -> bool {
        let mut instances = self.instances.iter().flatten();
        instances.any(|instance| instance.folder == folder && instance.is_locked)
    }

    pub(super) fn lock(&mut self, folder: &Path, is_locked: bool) {
        let folder = folder.to_owned();
        self.change(move |backend| backend.lock(&folder, is_locked));
    }

    /// Says that the mods of an instance are to stay as they are, with the way
    /// to change that.
    pub(super) fn locked_notice(&mut self, ui: &mut Ui, instance: &Instance) {
        let labels = self.labels;
        let left = |ui: &mut Ui| {
            ui.add(Icon::Locked.image(18.0, style::KUBERS));
            ui.label(labels.locked_about);
        };
        let right = |ui: &mut Ui| {
            let unlock = style::action(Icon::Unlocked, labels.unlock);
            ui.add(unlock).clicked()
        };
        let sides = Sides::new().shrink_left().wrap();
        let shown = style::notice(style::KUBERS).show(ui, |ui| sides.show(ui, left, right).1);
        if shown.inner {
            self.lock(&instance.folder, false);
        }
    }

    pub(super) fn instance_menu(&mut self, response: &Response, instance: &Instance) {
        let labels = self.labels;
        menu::on(response, |menu| {
            let is_running = self.is_running(&instance.folder);
            if is_running {
                if menu.offers(Icon::Stop, labels.stop) {
                    self.stop(&instance.folder);
                }
            } else if menu.offers(Icon::Play, labels.play) {
                self.play(&instance.folder);
            }
            if menu.offers(Icon::Settings, labels.manage) {
                self.manage(instance);
            }
            let can_add = instance.help != Help::Nothing && !instance.is_locked;
            if menu.offers_if(can_add, Icon::Add, labels.add_mods) {
                self.discover.choose(&instance.folder);
                self.go(Screen::Discover);
            }
            menu.part();
            if menu.offers(Icon::Folder, labels.game_folder) {
                show(&instance.game);
            }
            if menu.offers(Icon::Mods, labels.mods_folder) {
                show(instance.game.join("mods"));
            }
            menu.part();
            let (icon, text) = if instance.is_locked {
                (Icon::Unlocked, labels.unlock)
            } else {
                (Icon::Locked, labels.lock)
            };
            if menu.offers(icon, text) {
                self.lock(&instance.folder, !instance.is_locked);
            }
            // A world that is being written to would be copied half.
            if menu.offers_if(!is_running, Icon::Duplicate, labels.duplicate) {
                let (folder, name) = (instance.folder.clone(), self.words.copy_of(&instance.name));
                let done = self.words.is_copied(&instance.name);
                self.change_and_tell(done, move |backend| backend.duplicate(&folder, &name));
            }
            if menu.warns_if(!is_running, Icon::Remove, labels.remove_instance) {
                let page = instance::Page::removing(instance);
                self.go(Screen::Instance(Box::new(page)));
            }
        });
    }
}
