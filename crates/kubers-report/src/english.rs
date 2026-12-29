use kubers_version::Placement;

use crate::phrases::Phrases;

pub(crate) struct English;

impl Phrases for English {
    fn mods(&self, count: usize) -> String {
        if count == 1 {
            "1 mod".into()
        } else {
            format!("{count} mods")
        }
    }
    fn verdict(&self, problems: usize) -> String {
        match problems {
            0 => "✓ No problems found in the mods' dependencies.".into(),
            1 => "The game will not start because of 1 problem:".into(),
            _ => format!("The game will not start because of {problems} problems:"),
        }
    }
    fn warnings_heading(&self) -> &'static str {
        "Warnings (these do not keep the game from starting):"
    }

    fn missing(&self, id: &str) -> String {
        format!("The mod \"{id}\" is not installed")
    }
    fn wrong_version(&self, name: &str, version: &str, placement: Placement) -> String {
        match placement {
            Placement::TooOld => format!("{name} is out of date (version {version})"),
            Placement::TooNew => format!("{name} is too new for other mods (version {version})"),
            _ => format!("{name} is in a version other mods do not accept ({version})"),
        }
    }
    fn wrong_platform(&self, count: usize, platform: &str, version: &str) -> String {
        if count == 1 {
            format!("1 mod does not work on {platform} {version}")
        } else {
            format!("{count} mods do not work on {platform} {version}")
        }
    }
    fn incompatible(&self, by: &str, with: &str) -> String {
        format!("{by} does not work together with {with}")
    }
    fn foreign(&self, file: &str, loaders: &str) -> String {
        format!("{file} is a {loaders} mod")
    }
    fn unreadable(&self, file: &str) -> String {
        format!("{file} is damaged")
    }

    fn asks(&self, name: &str, versions: &str) -> String {
        format!("{name} needs: {versions}")
    }
    fn needed_by(&self, names: &str) -> String {
        format!("Needed by: {names}")
    }
    fn and_more(&self, count: usize) -> String {
        format!("and {count} more")
    }
    fn blocked(&self, count: usize) -> String {
        if count == 1 {
            "1 other mod does not load only because of this.".into()
        } else {
            format!("{count} other mods do not load only because of this.")
        }
    }
    fn file(&self, file: &str) -> String {
        format!("File: {file}")
    }
    fn inside(&self, file: &str) -> String {
        format!("{file} (it comes inside)")
    }
    fn reason(&self, reason: &str) -> String {
        format!("The author's reason: {reason}")
    }
    fn detail(&self, detail: &str) -> String {
        format!("Technical detail: {detail}")
    }

    fn install(&self, id: &str, versions: &str) -> String {
        format!("Download \"{id}\", version: {versions}")
    }
    fn replace(&self, name: &str, versions: &str, placement: Placement) -> String {
        match placement {
            Placement::TooOld => format!("Update {name} to: {versions}"),
            _ => format!(
                "Look for a newer version of the mods above, or replace {name} with: {versions}"
            ),
        }
    }
    fn none_fits(&self, name: &str) -> String {
        format!(
            "No version of {name} suits them all. Update the mods above or remove one of those that disagree"
        )
    }
    fn match_minecraft(&self, version: &str) -> String {
        format!("Download these mods for Minecraft {version}, or remove them")
    }
    fn match_loader(&self, loader: &str) -> String {
        format!("Install a version of {loader} that suits the mods above")
    }
    fn match_foreign(&self, loader: &str) -> String {
        format!("Download its {loader} version, or remove the file")
    }
    fn keep_one(&self) -> &'static str {
        "Remove one of the two"
    }
    fn download_again(&self) -> &'static str {
        "Delete the file and download it again"
    }

    fn incomplete_game(&self, count: usize) -> String {
        if count == 1 {
            "1 of the game's own files is missing. No mod is to blame".into()
        } else {
            format!("{count} of the game's own files are missing. No mod is to blame")
        }
    }
    fn download_game(&self) -> &'static str {
        "Download the files with the launcher, while connected to the internet. In offline mode, or with an offline account, it may download nothing when opening the game"
    }
    fn crash_heading(&self) -> &'static str {
        "The game stopped because of an error:"
    }
    fn unknown_crash(&self) -> &'static str {
        "The game stopped because of an error, but which mod caused it could not be told"
    }
    fn missing_unknown(&self, package: &str) -> String {
        format!("A library kubers does not know is missing ({package})")
    }
    fn for_your_game(&self) -> &'static str {
        "the one for your Minecraft and loader"
    }
    fn see_mod_page(&self) -> &'static str {
        "See which other mods the ones above ask for on their pages"
    }
    fn made_for_other(&self, count: usize, name: &str) -> String {
        if count == 1 {
            format!("1 mod was made for another version of {name}")
        } else {
            format!("{count} mods were made for another version of {name}")
        }
    }
    fn update_these(&self, name: &str) -> String {
        format!("Look for a version of these mods made for your {name}, or remove them")
    }
    fn client_only(&self, count: usize) -> String {
        if count == 1 {
            "1 mod uses parts of the game that a server does not have".into()
        } else {
            format!("{count} mods use parts of the game that a server does not have")
        }
    }
    fn take_off_server(&self) -> &'static str {
        "Look for a version of these mods made for servers, or take them off the server"
    }
    fn update_both(&self, name: &str) -> String {
        format!("Update them all, {name} included")
    }
    fn failed_to_load(&self, name: &str) -> String {
        format!("{name} could not load")
    }
    fn failed_mixin(&self, name: &str) -> String {
        format!(
            "{name} could not change the game. It may be for another version or clash with another mod"
        )
    }
    fn suspect(&self, name: &str) -> String {
        format!("Main suspect: {name}")
    }
    fn surfaced_in(&self, library: &str, main: &str) -> String {
        format!("The error showed up in {library}, but it was {main} that called it")
    }
    fn try_again(&self) -> &'static str {
        "If this is the first time, try again: it may have been a one-off"
    }
    fn update_or_remove(&self, name: &str) -> String {
        format!("If it goes on, update {name}, or remove it to make sure")
    }
    fn changed_game_code(&self) -> &'static str {
        "The error was in Minecraft's own code, in a part these mods change"
    }
    fn remove_one_by_one(&self) -> &'static str {
        "Update these mods. If it goes on, remove them one at a time to find the culprit"
    }
    fn broken_thing(&self, thing: &str, name: &str) -> String {
        format!("\"{thing}\", from the mod {name}, broke the game")
    }
    fn update_or_report(&self, name: &str) -> String {
        format!(
            "Update {name}. If the world no longer opens, restore a backup before removing the mod"
        )
    }
    fn out_of_memory(&self, limit: Option<&str>) -> String {
        match limit {
            Some(limit) => format!("Out of memory: the game could only use {limit}"),
            None => "The game ran out of memory".into(),
        }
    }
    fn give_more_memory(&self) -> &'static str {
        "Raise the game's maximum memory in the launcher's settings"
    }
    fn old_java(&self, needed: u32) -> String {
        format!("The game or a mod needs Java {needed}, and the one in use is older")
    }
    fn pick_java(&self, needed: u32) -> String {
        format!("Pick Java {needed} or newer in the launcher's settings")
    }
    fn graphics_crash(&self) -> &'static str {
        "The graphics driver crashed"
    }
    fn update_graphics(&self) -> &'static str {
        "Update the graphics driver. If it goes on, remove shaders and graphics mods"
    }
    fn native_crash(&self, library: &str) -> String {
        format!("The game crashed outside Java, in {library}")
    }
    fn no_system_memory(&self) -> &'static str {
        "The computer had no memory left for the game"
    }
    fn killed(&self) -> &'static str {
        "The game was ended by force. If it was not you, the computer may have run out of memory"
    }
    fn close_programs(&self) -> &'static str {
        "Close other programs, or lower the game's maximum memory if it is nearly all the computer has"
    }
    fn ask_for_help(&self) -> &'static str {
        "Ask for help showing this text and the crash's file"
    }

    fn duplicate(&self, name: &str, used: &str, ignored: &str) -> String {
        format!("{name} is there more than once. {used} is used; you can delete: {ignored}")
    }
    fn discouraged(&self, by: &str, with: &str) -> String {
        format!("The author of {by} advises against using it with {with}")
    }
    fn not_a_mod(&self, file: &str) -> String {
        format!("{file} is not a mod and is ignored")
    }

    fn not_loaded(&self) -> &'static str {
        "The game was not opened: its mods could not be made ready"
    }
    fn why_not_opened(&self) -> &'static str {
        "Without them, the game would remove everything of theirs from your worlds."
    }
    fn check_connection(&self) -> &'static str {
        "Check your internet connection and try again"
    }

    fn any_version(&self) -> &'static str {
        "any version"
    }
    fn or_newer(&self, version: &str) -> String {
        format!("{version} or newer")
    }
    fn newer_than(&self, version: &str) -> String {
        format!("newer than {version}")
    }
    fn up_to(&self, version: &str) -> String {
        format!("up to {version}")
    }
    fn older_than(&self, version: &str) -> String {
        format!("older than {version}")
    }
    fn both(&self, min: &str, max: &str) -> String {
        format!("{min}, but {max}")
    }
    fn or(&self) -> &'static str {
        "; or "
    }
}
