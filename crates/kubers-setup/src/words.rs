//! What the window says, in the player's language.

mod english;
mod portuguese;

use kubers_core::Language;

use crate::desk::News;
use crate::{Help, SetupError};

/// Every language owns its whole sentences.
pub(crate) trait Words {
    fn title(&self) -> &'static str;
    fn intro(&self) -> &'static str;

    fn new_instance(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn create(&self) -> &'static str;
    fn cancel(&self) -> &'static str;
    fn mods_folder(&self) -> &'static str;

    fn help(&self, help: Help) -> String;
    fn unknown_game(&self) -> &'static str;
    fn no_instances(&self, launcher: &str) -> String;

    fn launcher_open(&self, launcher: &str) -> String;
    fn outdated(&self, launcher: &str) -> String;
    fn update(&self) -> &'static str;

    fn no_launcher(&self) -> &'static str;
    fn which_launchers(&self) -> &'static str;
    fn get_prism(&self) -> &'static str;
    fn search_again(&self) -> &'static str;
    fn folder_hint(&self) -> &'static str;
    fn use_folder(&self) -> &'static str;

    fn news(&self, news: &News, launcher: &str) -> String;
    fn error(&self, error: &SetupError) -> String;
}

pub(crate) fn words(language: Language) -> &'static dyn Words {
    match language {
        Language::English => &english::English,
        Language::Portuguese => &portuguese::Portuguese,
    }
}
