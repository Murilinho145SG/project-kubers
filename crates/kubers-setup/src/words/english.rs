use kubers_core::Help;

use super::Words;
use crate::SetupError;
use crate::desk::News;

pub(crate) struct English;

impl Words for English {
    fn title(&self) -> &'static str {
        "Where should kubers run?"
    }

    fn intro(&self) -> &'static str {
        "Turn it on for an instance, and it loads the mods, checks them and explains crashes."
    }

    fn new_instance(&self) -> &'static str {
        "New instance"
    }

    fn name(&self) -> &'static str {
        "Name"
    }

    fn version(&self) -> &'static str {
        "Minecraft version"
    }

    fn create(&self) -> &'static str {
        "Create instance"
    }

    fn cancel(&self) -> &'static str {
        "Cancel"
    }

    fn mods_folder(&self) -> &'static str {
        "Mods folder"
    }

    fn help(&self, help: Help) -> String {
        match help {
            Help::LoadsFabric => "Loads Fabric mods.".into(),
            Help::LoadsEither => "Loads Fabric mods or NeoForge mods.".into(),
            Help::LoadsAll => "Loads Fabric, NeoForge and kubers mods, even together.".into(),
            Help::Assists(loader) => {
                format!("{loader} loads the mods. kubers checks them and explains crashes.")
            }
            Help::Nothing => "kubers cannot load mods on this version yet.".into(),
        }
    }

    fn unknown_game(&self) -> &'static str {
        "kubers does not know this instance's game or mod loader."
    }

    fn no_instances(&self, launcher: &str) -> String {
        format!("{launcher} has no instances yet. Create one here, and kubers comes with it.")
    }

    fn launcher_open(&self, launcher: &str) -> String {
        format!("Close {launcher} to change anything here. While open, it would undo the changes.")
    }

    fn outdated(&self, launcher: &str) -> String {
        format!("{launcher} has a different version of kubers than this one.")
    }

    fn update(&self) -> &'static str {
        "Use this version"
    }

    fn no_launcher(&self) -> &'static str {
        "No launcher found"
    }

    fn which_launchers(&self) -> &'static str {
        "kubers works with Prism Launcher, PolyMC and MultiMC. Install one, open it once and \
         search again. If yours is in a folder of its own, say which."
    }

    fn get_prism(&self) -> &'static str {
        "Get Prism Launcher"
    }

    fn search_again(&self) -> &'static str {
        "Search again"
    }

    fn folder_hint(&self) -> &'static str {
        "The launcher's folder"
    }

    fn use_folder(&self) -> &'static str {
        "Use folder"
    }

    fn news(&self, news: &News, launcher: &str) -> String {
        match news {
            News::TurnedOn(name) => {
                format!("kubers is on for \"{name}\". Open {launcher} and play.")
            }
            News::TurnedOff(name) => {
                format!("kubers is off for \"{name}\". The mods and worlds are untouched.")
            }
            News::Created(row) => format!(
                "\"{}\" is ready. Put mods in its folder, open {launcher} and play.",
                row.instance.name
            ),
            News::Updated => format!("{launcher} now has this version of kubers."),
            News::NoLauncherThere => "There is no launcher that kubers knows in that folder. It \
                                      is the one with prismlauncher.cfg, polymc.cfg or \
                                      multimc.cfg in it."
                .into(),
            News::Failed(error) => self.error(error),
        }
    }

    fn error(&self, error: &SetupError) -> String {
        match error {
            SetupError::Read { path, source } => {
                format!("Could not read {}: {source}", path.display())
            }
            SetupError::Write { path, source } => format!(
                "Could not write {}: {source}. Close the game if it is open, and try again.",
                path.display()
            ),
            SetupError::LauncherOpen(launcher) => self.launcher_open(launcher),
            SetupError::Window(reason) => reason.clone(),
        }
    }
}
