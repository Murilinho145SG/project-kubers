//! What can be done to an instance from wherever it is shown, with the right
//! button.

use eframe::egui::Response;
use kubers_core::Help;
use kubers_look::icon::Icon;
use kubers_look::{menu, show};

use super::{Screen, Window, instance};
use crate::Instance;

impl Window {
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
            let can_add = instance.help != Help::Nothing;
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
