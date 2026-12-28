//! What the launcher says, in the player's language.

mod english;
mod portuguese;

use kubers_core::{Help, Language, Order, Topic};

use crate::keys::Act;
use crate::{Failure, Stage};

/// The names of things, and what buttons do. They stand alone, never as part
/// of a sentence.
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        dead_code,
        reason = "kubers has an icon in the system's bar only on Linux"
    )
)]
pub(crate) struct Labels {
    pub(crate) library: &'static str,
    pub(crate) discover: &'static str,
    pub(crate) accounts: &'static str,
    pub(crate) update: &'static str,
    pub(crate) get_update: &'static str,
    pub(crate) fetching_update: &'static str,
    pub(crate) installing_update: &'static str,
    pub(crate) update_later: &'static str,
    pub(crate) skins: &'static str,
    pub(crate) usual_skin: &'static str,
    pub(crate) slim_arms: &'static str,
    pub(crate) widen_arms: &'static str,
    pub(crate) wear: &'static str,
    pub(crate) take_off: &'static str,
    pub(crate) add_skin: &'static str,
    pub(crate) player_name: &'static str,
    pub(crate) copy_skin: &'static str,
    pub(crate) skins_about: &'static str,
    pub(crate) no_skins: &'static str,
    pub(crate) no_skins_about: &'static str,
    pub(crate) no_account: &'static str,
    pub(crate) offline_account: &'static str,
    pub(crate) play: &'static str,
    pub(crate) stop: &'static str,
    pub(crate) cancel: &'static str,
    pub(crate) close: &'static str,
    pub(crate) back: &'static str,
    pub(crate) forward: &'static str,
    pub(crate) keys: &'static str,
    pub(crate) mouse_about: &'static str,
    pub(crate) details: &'static str,
    pub(crate) copy_link: &'static str,
    pub(crate) locked: &'static str,
    pub(crate) lock: &'static str,
    pub(crate) lock_about: &'static str,
    pub(crate) locked_hint: &'static str,
    pub(crate) remove_about: &'static str,
    pub(crate) unlock: &'static str,
    pub(crate) locked_about: &'static str,
    pub(crate) duplicate: &'static str,
    pub(crate) turn_on: &'static str,
    pub(crate) turn_off: &'static str,
    pub(crate) no_such_mod: &'static str,
    pub(crate) no_such_mod_about: &'static str,
    pub(crate) manage: &'static str,
    pub(crate) your_instances: &'static str,
    pub(crate) new_instance: &'static str,
    pub(crate) first_instance: &'static str,
    pub(crate) first_instance_about: &'static str,
    pub(crate) name: &'static str,
    pub(crate) version: &'static str,
    pub(crate) all_versions: &'static str,
    pub(crate) create: &'static str,
    pub(crate) bring: &'static str,
    pub(crate) bring_about: &'static str,
    pub(crate) copy: &'static str,
    pub(crate) copying: &'static str,
    pub(crate) mods: &'static str,
    pub(crate) problems: &'static str,
    pub(crate) settings: &'static str,
    pub(crate) add_mods: &'static str,
    pub(crate) mods_folder: &'static str,
    pub(crate) game_folder: &'static str,
    pub(crate) no_mods: &'static str,
    pub(crate) remove: &'static str,
    pub(crate) no_problems: &'static str,
    pub(crate) no_problems_about: &'static str,
    pub(crate) memory: &'static str,
    pub(crate) memory_about: &'static str,
    pub(crate) save: &'static str,
    pub(crate) remove_instance: &'static str,
    pub(crate) search: &'static str,
    pub(crate) search_hint: &'static str,
    pub(crate) packs: &'static str,
    pub(crate) pack_hint: &'static str,
    pub(crate) find_packs: &'static str,
    pub(crate) no_pack_found: &'static str,
    pub(crate) any_version: &'static str,
    pub(crate) any_topic: &'static str,
    pub(crate) any_loader: &'static str,
    pub(crate) hide_installed: &'static str,
    pub(crate) install_in: &'static str,
    pub(crate) install: &'static str,
    pub(crate) installed: &'static str,
    pub(crate) page: &'static str,
    pub(crate) enabled: &'static str,
    pub(crate) loader: &'static str,
    pub(crate) author: &'static str,
    pub(crate) file: &'static str,
    pub(crate) downloads: &'static str,
    pub(crate) installed_version: &'static str,
    pub(crate) unknown_mod: &'static str,
    pub(crate) nothing_written: &'static str,
    pub(crate) again: &'static str,
    pub(crate) nothing_found: &'static str,
    pub(crate) by_hand: &'static str,
    pub(crate) by_hand_about: &'static str,
    pub(crate) download_all: &'static str,
    pub(crate) downloading: &'static str,
    pub(crate) there: &'static str,
    pub(crate) new_account: &'static str,
    pub(crate) new_account_about: &'static str,
    pub(crate) name_rules: &'static str,
    pub(crate) add: &'static str,
    pub(crate) use_it: &'static str,
    pub(crate) in_use: &'static str,
    pub(crate) crashed: &'static str,
    pub(crate) copy_report: &'static str,
    pub(crate) crash_reports: &'static str,
    pub(crate) play_again: &'static str,
    pub(crate) wait: &'static str,
    pub(crate) recent: &'static str,
    pub(crate) popular: &'static str,
    pub(crate) running: &'static str,
    pub(crate) account_step: &'static str,
    pub(crate) instance_step: &'static str,
    pub(crate) mods_step: &'static str,
    pub(crate) no_instance_about: &'static str,
    pub(crate) no_mods_about: &'static str,
    pub(crate) nothing_found_about: &'static str,
    pub(crate) open_kubers: &'static str,
    pub(crate) quit: &'static str,
}

/// Every language owns its whole sentences.
#[cfg_attr(
    not(target_os = "linux"),
    expect(
        dead_code,
        reason = "kubers has an icon in the system's bar only on Linux"
    )
)]
pub(crate) trait Words: Sync {
    fn labels(&self) -> &'static Labels;
    fn help(&self, help: Help) -> &'static str;
    fn mods(&self, count: usize) -> String;
    /// Names the kinds of mods that an instance without any can have.
    fn kinds(&self, help: Help) -> &'static str;
    /// Tells about how many there are, in few letters.
    fn count(&self, count: u64) -> String;
    fn topic(&self, topic: Topic) -> &'static str;
    fn order(&self, order: Order) -> &'static str;
    fn played(&self, minutes: u64) -> String;
    fn has_problems(&self) -> &'static str;
    /// Tells what some keys do.
    fn act(&self, act: Act) -> &'static str;
    /// Names a copy of an instance.
    fn copy_of(&self, name: &str) -> String;
    fn is_copied(&self, name: &str) -> String;
    fn stage(&self, stage: Stage) -> &'static str;
    /// Asks whether to remove an instance, saying what goes with it.
    fn confirm_removal(&self, name: &str) -> String;
    /// Offers to play an instance.
    fn play(&self, name: &str) -> String;
    /// Tells that an instance is being played.
    fn is_open(&self, name: &str) -> String;
    fn installed(&self, name: &str) -> String;
    /// Tells that a modpack became an instance.
    fn pack_is_ready(&self, name: &str) -> String;
    /// Tells that a newer version of kubers is ready to take over.
    fn update_is_ready(&self, version: &str) -> String;
    /// Tells that there is one to be had by hand.
    fn update_is_out(&self, version: &str) -> String;
    fn failure(&self, failure: &Failure) -> String;
}

pub(crate) fn words(language: Language) -> &'static dyn Words {
    match language {
        Language::English => &english::English,
        Language::Portuguese => &portuguese::Portuguese,
    }
}
