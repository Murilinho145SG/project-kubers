use kubers_core::{Help, Loader, Order, Topic};

use super::{Labels, Words};
use crate::keys::Act;
use crate::{Failure, Stage};

pub(crate) struct English;

const LABELS: Labels = Labels {
    library: "Library",
    discover: "Discover",
    accounts: "Accounts",
    update: "Restart to update",
    get_update: "Get the new version",
    fetching_update: "Downloading the new version",
    installing_update: "Installing the new version",
    update_later: "Close your game first, and what is being installed",
    skins: "Skins",
    usual_skin: "No skin chosen: the game shows one of its own.",
    slim_arms: "Slim arms",
    widen_arms: "Wide arms",
    wear: "Wear this skin",
    take_off: "Take the skin off",
    add_skin: "Add a file",
    player_name: "Name of a player",
    copy_skin: "Get the skin that this player wears now",
    skins_about: "In the game from Minecraft 1.20.2 on. As the account is offline, only you see your skin.",
    no_skins: "Your collection is empty",
    no_skins_about: "Add a picture of a skin, or copy that of a player by name.",
    no_account: "Create account",
    offline_account: "Offline account",
    play: "Play",
    stop: "Close the game",
    cancel: "Cancel",
    close: "Close",
    back: "Back",
    forward: "Forward",
    keys: "Shortcuts",
    mouse_about: "The buttons at the side of the mouse go back and forward, and the right one \
                  shows what can be done with each thing.",
    details: "See details",
    copy_link: "Copy link",
    locked: "Protected",
    lock: "Protect mods",
    lock_about: "Nobody adds, turns off or removes mods by mistake. Modpacks come like this.",
    locked_hint: "The mods of this instance are protected",
    remove_about: "Remove from the instance",
    unlock: "Unlock mods",
    locked_about: "The mods of this instance are protected, so that they go on working \
                   together. You can unlock them whenever you want.",
    duplicate: "Duplicate",
    turn_on: "Turn on",
    turn_off: "Turn off",
    no_such_mod: "No mod of that name",
    no_such_mod_about: "You can also look for its author or the name of its file.",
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
    packs: "Modpacks",
    pack_hint: "Name of the modpack",
    find_packs: "Pick a modpack instead",
    no_pack_found: "No modpack found for kubers",
    any_version: "Any version",
    any_topic: "All categories",
    any_loader: "Any loader",
    hide_installed: "Hide installed",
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
    nothing_written: "The author wrote nothing about it.",
    again: "Try again",
    nothing_found: "No mod found for this instance",
    by_hand: "Almost there",
    by_hand_about: "Their authors only allow downloads from CurseForge's site. kubers opens the \
                    pages in your browser, and puts each file in its place once it is in your \
                    downloads folder.",
    download_all: "Download all",
    downloading: "Waiting…",
    there: "Done",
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
    nothing_found_about: "Try another name, other filters or the other site.",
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

    fn topic(&self, topic: Topic) -> &'static str {
        match topic {
            Topic::Performance => "Performance",
            Topic::Light => "Lightweight",
            Topic::Technology => "Technology",
            Topic::Magic => "Magic",
            Topic::Adventure => "Adventure",
            Topic::Quests => "Quests",
            Topic::Combat => "Combat",
            Topic::Multiplayer => "Multiplayer",
            Topic::Large => "Large and varied",
            Topic::World => "World and biomes",
            Topic::Mobs => "Creatures",
            Topic::Storage => "Storage",
            Topic::Decoration => "Decoration",
            Topic::Gear => "Gear",
            Topic::Food => "Food",
            Topic::Utility => "Utility",
        }
    }

    fn order(&self, order: Order) -> &'static str {
        match order {
            Order::Best => "Most relevant",
            Order::Downloads => "Most downloaded",
            Order::Updated => "Recently updated",
            Order::Newest => "Newest",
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

    fn act(&self, act: Act) -> &'static str {
        match act {
            Act::Back => "Go back (so does Esc)",
            Act::Forward => "Go forward",
            Act::Library => "Go to the library",
            Act::Discover => "Go to Discover",
            Act::Skins => "Go to the skins",
            Act::Accounts => "Go to the accounts",
            Act::Search => "Search",
            Act::New => "Create an instance",
            Act::Play => "Play the instance on the screen",
            Act::Refresh => "Refresh what is on the screen",
            Act::Keys => "Show these shortcuts",
        }
    }

    fn copy_of(&self, name: &str) -> String {
        format!("{name} (copy)")
    }

    fn is_copied(&self, name: &str) -> String {
        format!("The copy of {name} is in your library.")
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

    fn pack_is_ready(&self, name: &str) -> String {
        format!("{name} is in your library, ready to play.")
    }

    fn update_is_ready(&self, version: &str) -> String {
        format!("kubers {version} is here. Restart to use it.")
    }

    fn update_is_out(&self, version: &str) -> String {
        format!("kubers {version} is out.")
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
            Failure::NoPack(name) => format!("{name} has no version that kubers can open."),
            Failure::OnlyOnSite(name) => format!(
                "The author of {name} only allows downloads from CurseForge, and kubers respects that."
            ),
            Failure::BadName => LABELS.name_rules.into(),
            Failure::NameTaken => "You already have an account with this name.".into(),
            Failure::NoAccount => "Create an account to play. All it needs is a name.".into(),
            Failure::Locked => {
                "The mods of this instance are protected. Unlock them to change any.".into()
            }
            Failure::NoSkin => {
                "This file is no skin. One is a PNG picture of 64 by 64 pixels.".into()
            }
            Failure::NoPlayer(name) => format!("There is no skin of {name}. Check the name."),
            Failure::NotUpdated => "The new version could not be installed. This one goes on working, and the new one can be had from its page.".into(),
            Failure::Cancelled => "Cancelled.".into(),
            Failure::Other(reason) => format!("That did not work: {reason}"),
        }
    }
}
