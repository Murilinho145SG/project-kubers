use kubers_core::{Help, Loader};

use super::{Labels, Words};
use crate::{Failure, Stage};

pub(crate) struct English;

const LABELS: Labels = Labels {
    library: "Library",
    discover: "Discover",
    accounts: "Accounts",
    no_account: "Create account",
    offline_account: "Offline account",
    play: "Play",
    stop: "Close the game",
    cancel: "Cancel",
    close: "Close",
    back: "Back",
    manage: "Manage",
    your_instances: "Your instances",
    new_instance: "New instance",
    first_instance: "Create your first instance",
    first_instance_about: "Each instance is a Minecraft of its own, with its mods and worlds.",
    name: "Name",
    version: "Minecraft version",
    all_versions: "Show all versions",
    create: "Create instance",
    bring: "Bring from another launcher",
    bring_about: "kubers makes a copy, with mods and worlds. The original stays where it is.",
    copy: "Bring",
    copying: "Copying…",
    mods: "Mods",
    problems: "Problems",
    settings: "Settings",
    add_mods: "Add mods",
    mods_folder: "Mods folder",
    game_folder: "Game folder",
    no_mods: "No mods yet",
    remove: "Remove",
    no_problems: "All good",
    no_problems_about: "kubers checked the mods and found nothing that keeps the game from \
                        opening.",
    memory: "Memory for the game",
    memory_about: "4 GB is enough for most. Big modpacks need 6 to 10 GB.",
    save: "Save",
    remove_instance: "Delete instance",
    search: "Search",
    search_hint: "Name of the mod",
    install_in: "Install in",
    install: "Install",
    installed: "Installed",
    page: "See on the site",
    enabled: "In use",
    loader: "Loader",
    author: "Author",
    file: "File",
    downloads: "Downloads",
    installed_version: "Installed version",
    unknown_mod: "This file is not on Modrinth or CurseForge. All that kubers knows is what the \
                  mod says of itself.",
    nothing_written: "The author wrote nothing about this mod.",
    again: "Try again",
    nothing_found: "No mod found for this instance",
    by_hand: "Download these from the site",
    by_hand_about: "Their authors only allow downloads from CurseForge. Download each one and \
                    put the file in the mods folder.",
    new_account: "New offline account",
    new_account_about: "All it needs is a name. It is for playing alone, on a local network and \
                        on servers that accept offline accounts.",
    name_rules: "3 to 16 letters without accents, digits or _. Your inventory in worlds belongs \
                 to this name.",
    add: "Create account",
    use_it: "Use this one",
    in_use: "In use",
    crashed: "The game closed because of an error",
    copy_report: "Copy report",
    crash_reports: "The game's reports",
    play_again: "Play again",
    wait: "Loading…",
    recent: "Played last",
    popular: "Popular mods",
    running: "Open",
    account_step: "Offline, with just a name",
    instance_step: "Pick a version of Minecraft",
    mods_step: "With all that they need",
    no_instance_about: "Mods go into an instance, so make one first.",
    no_mods_about: "Find some here, or put files in the mods folder.",
    nothing_found_about: "Try another name, or the other site.",
    open_kubers: "Open kubers",
    quit: "Quit kubers",
};

impl Words for English {
    fn labels(&self) -> &'static Labels {
        &LABELS
    }

    fn help(&self, help: Help) -> &'static str {
        match help {
            Help::LoadsEither => "Takes Fabric mods or NeoForge mods.",
            Help::LoadsAll => "Takes Fabric, NeoForge and kubers mods, even together.",
            Help::Assists(Loader::NeoForge) => "Takes NeoForge mods.",
            Help::LoadsFabric | Help::Assists(_) => "Takes Fabric mods.",
            Help::Nothing => "No mods: kubers does not load them on this version yet.",
        }
    }

    fn mods(&self, count: usize) -> String {
        match count {
            0 => "no mods".into(),
            1 => "1 mod".into(),
            _ => format!("{count} mods"),
        }
    }

    fn kinds(&self, help: Help) -> &'static str {
        match help {
            Help::LoadsAll => "Fabric, NeoForge or kubers",
            Help::LoadsEither => "Fabric or NeoForge",
            Help::Assists(Loader::NeoForge) => "NeoForge",
            Help::LoadsFabric | Help::Assists(_) => "Fabric",
            Help::Nothing => "Without mods",
        }
    }

    fn count(&self, count: u64) -> String {
        match count {
            0..1_000 => count.to_string(),
            1_000..1_000_000 => format!("{}K", count / 1_000),
            _ => format!("{}M", count / 1_000_000),
        }
    }

    fn played(&self, minutes: u64) -> String {
        match minutes {
            0 => "not played yet".into(),
            1..60 => format!("played for {minutes} min"),
            _ => format!("played for {} h", minutes / 60),
        }
    }

    fn has_problems(&self) -> &'static str {
        "There are problems to solve before playing"
    }

    fn stage(&self, stage: Stage) -> &'static str {
        match stage {
            Stage::Looking => "Getting ready…",
            Stage::Java => "Downloading Java…",
            Stage::Game => "Downloading Minecraft…",
            Stage::Assets => "Downloading sounds and languages…",
            Stage::Mods => "Downloading mods…",
            Stage::Playing => "The game is open",
        }
    }

    fn confirm_removal(&self, name: &str) -> String {
        format!("Delete \"{name}\"? Its worlds, mods and screenshots go with it, for good.")
    }

    fn play(&self, name: &str) -> String {
        format!("Play {name}")
    }

    fn is_open(&self, name: &str) -> String {
        format!("{name} is open")
    }

    fn installed(&self, name: &str) -> String {
        format!("{name} was installed, along with what it needs to work.")
    }

    fn failure(&self, failure: &Failure) -> String {
        match failure {
            Failure::NoInternet => {
                "The download did not work. Check your internet and try again.".into()
            }
            Failure::NoKey => {
                "CurseForge is not available in this copy of kubers yet. Use Modrinth.".into()
            }
            Failure::KeyRefused => {
                "CurseForge has not opened its search to kubers yet. Use Modrinth for now.".into()
            }
            Failure::NoFile(name) => format!("{name} has no version for this instance's game."),
            Failure::BadName => LABELS.name_rules.into(),
            Failure::NameTaken => "You already have an account with this name.".into(),
            Failure::NoAccount => "Create an account to play. All it needs is a name.".into(),
            Failure::Cancelled => "Cancelled.".into(),
            Failure::Other(reason) => format!("That did not work: {reason}"),
        }
    }
}
