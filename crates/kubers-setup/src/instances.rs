//! The instances of a launcher, and turning kubers on and off in them.

use std::path::{Path, PathBuf};
use std::{fs, io};

use kubers_files::write_whole;
use serde_json::json;

use crate::SetupError;
use crate::command::{with_kubers, without_kubers};
use crate::settings::Settings;

const FILE: &str = "instance.cfg";
const OVERRIDE: &str = "OverrideCommands";
const WRAPPER: &str = "WrapperCommand";
/// The settings that the one switch of an instance takes over from the
/// launcher's, all together.
const COMMANDS: [&str; 3] = ["PreLaunchCommand", WRAPPER, "PostExitCommand"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Instance {
    pub(crate) folder: PathBuf,
    pub(crate) name: String,
    pub(crate) has_kubers: bool,
}

impl Instance {
    /// The folder that the game runs in, which goes by one of two names.
    pub(crate) fn game(&self) -> PathBuf {
        let hidden = self.folder.join(".minecraft");
        if hidden.is_dir() {
            hidden
        } else {
            self.folder.join("minecraft")
        }
    }
}

/// Lists the instances in a folder, by name.
pub(crate) fn list(folder: &Path, launcher: &Settings) -> Result<Vec<Instance>, SetupError> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        // The launcher makes it along with the first instance.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(SetupError::read(folder, error)),
    };
    let mut instances: Vec<Instance> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| read(&entry.path(), launcher))
        .collect();
    instances.sort_by_cached_key(|instance| instance.name.to_lowercase());
    Ok(instances)
}

/// Folders that are not instances are passed over, and so are those that
/// cannot be read: the launcher does not show them either.
fn read(folder: &Path, launcher: &Settings) -> Option<Instance> {
    let settings = Settings::parse(&fs::read_to_string(folder.join(FILE)).ok()?);
    let name = settings.get("name");
    let [_, wrapper, _] = commands(&settings, launcher);
    Some(Instance {
        name: if name.is_empty() {
            folder.file_name()?.to_string_lossy().into_owned()
        } else {
            name
        },
        has_kubers: without_kubers(&wrapper).is_some(),
        folder: folder.to_owned(),
    })
}

/// The commands that count for an instance, its own or the launcher's.
fn commands(settings: &Settings, launcher: &Settings) -> [String; 3] {
    let from = if settings.is_on(OVERRIDE) {
        settings
    } else {
        launcher
    };
    COMMANDS.map(|key| from.get(key))
}

/// Has the launcher run an instance's game with kubers.
pub(crate) fn turn_on(
    folder: &Path,
    launcher: &Settings,
    program: &Path,
) -> Result<(), SetupError> {
    change(folder, launcher, |wrapper| {
        let rest = without_kubers(wrapper).unwrap_or(wrapper);
        with_kubers(program, rest)
    })
}

/// Has the launcher run an instance's game the way it did before kubers.
pub(crate) fn turn_off(folder: &Path, launcher: &Settings) -> Result<(), SetupError> {
    change(folder, launcher, |wrapper| {
        without_kubers(wrapper).unwrap_or(wrapper).to_owned()
    })
}

fn change(
    folder: &Path,
    launcher: &Settings,
    wrapper: impl FnOnce(&str) -> String,
) -> Result<(), SetupError> {
    let file = folder.join(FILE);
    let text = fs::read_to_string(&file).map_err(|error| SetupError::read(&file, error))?;
    let mut settings = Settings::parse(&text);
    let mut commands = commands(&settings, launcher);
    commands[1] = wrapper(&commands[1]);
    if commands == COMMANDS.map(|key| launcher.get(key)) {
        settings.set(OVERRIDE, "false");
        settings.set(WRAPPER, "");
    } else {
        settings.set(OVERRIDE, "true");
        for (key, command) in COMMANDS.iter().zip(&commands) {
            settings.set(key, command);
        }
    }
    write_whole(&file, settings.text().as_bytes()).map_err(|error| SetupError::write(&file, error))
}

/// Makes an instance of plain Minecraft, which the launcher completes with
/// the libraries that go with it. Gives its folder.
pub(crate) fn create(instances: &Path, name: &str, minecraft: &str) -> Result<PathBuf, SetupError> {
    let folder = free_folder(instances, name);
    // The launcher only takes a folder with this file for an instance, so it
    // comes last.
    let pack = json!({
        "components": [{ "uid": "net.minecraft", "version": minecraft, "important": true }],
        "formatVersion": 1,
    });
    let mut settings = Settings::parse("InstanceType=OneSix\niconKey=default\n");
    settings.set("name", name);
    let mods = folder.join("minecraft/mods");
    fs::create_dir_all(&mods).map_err(|error| SetupError::write(&mods, error))?;
    for (file, text) in [
        ("mmc-pack.json", format!("{pack:#}\n")),
        (FILE, settings.text()),
    ] {
        let file = folder.join(file);
        write_whole(&file, text.as_bytes()).map_err(|error| SetupError::write(&file, error))?;
    }
    Ok(folder)
}

/// A folder of the instance's name, as far as every system allows it, that is
/// not there yet.
fn free_folder(instances: &Path, name: &str) -> PathBuf {
    let plain: String = name
        .chars()
        .map(|letter| match letter {
            letter if letter.is_alphanumeric() || " -_()+.".contains(letter) => letter,
            _ => '-',
        })
        .collect();
    let plain = plain.trim_matches([' ', '.']);
    let plain = if plain.is_empty() { "kubers" } else { plain };
    let first = instances.join(plain);
    let others = (2..).map(|number| instances.join(format!("{plain} {number}")));
    std::iter::once(first)
        .chain(others)
        .find(|folder| !folder.exists())
        .unwrap_or_else(|| instances.join(plain))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KUBERS: &str = "/data/kubers/kubers";

    fn instance(settings: &str) -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join(FILE), settings).unwrap();
        folder
    }

    fn settings(folder: &Path) -> Settings {
        Settings::parse(&fs::read_to_string(folder.join(FILE)).unwrap())
    }

    #[test]
    fn turning_off_undoes_turning_on() {
        let launcher = Settings::parse("");
        for before in ["", "OverrideCommands=true\nWrapperCommand=gamemoderun\n"] {
            let folder = instance(before);
            let was = commands(&settings(folder.path()), &launcher);
            turn_on(folder.path(), &launcher, Path::new(KUBERS)).unwrap();
            assert!(read(folder.path(), &launcher).unwrap().has_kubers);
            assert!(settings(folder.path()).is_on(OVERRIDE));

            turn_off(folder.path(), &launcher).unwrap();
            assert!(!read(folder.path(), &launcher).unwrap().has_kubers);
            assert_eq!(commands(&settings(folder.path()), &launcher), was);
            assert_eq!(settings(folder.path()).is_on(OVERRIDE), !before.is_empty());
        }
    }

    #[test]
    fn the_launchers_own_commands_go_on_working() {
        let launcher = Settings::parse("PreLaunchCommand=backup\nWrapperCommand=mangohud\n");
        // What an instance has does not count while it is switched off.
        let folder = instance("OverrideCommands=false\nWrapperCommand=old\n");
        turn_on(folder.path(), &launcher, Path::new(KUBERS)).unwrap();
        let on = settings(folder.path());
        assert_eq!(on.get("PreLaunchCommand"), "backup");
        assert_eq!(on.get(WRAPPER), format!("'{KUBERS}' run -- mangohud"));

        turn_off(folder.path(), &launcher).unwrap();
        assert!(!settings(folder.path()).is_on(OVERRIDE));
    }

    #[test]
    fn one_instance_can_do_without_a_kubers_that_is_there_for_all() {
        let launcher = Settings::parse("WrapperCommand=/x/kubers run --\n");
        let folder = instance("name=A\n");
        assert!(read(folder.path(), &launcher).unwrap().has_kubers);
        turn_off(folder.path(), &launcher).unwrap();
        assert!(!read(folder.path(), &launcher).unwrap().has_kubers);
    }

    #[test]
    fn new_instances_never_take_the_place_of_others() {
        let launcher = Settings::parse("");
        let instances = tempfile::tempdir().unwrap();
        let first = create(instances.path(), "My: #1", "26.1.2").unwrap();
        let second = create(instances.path(), "My: #1", "26.1.2").unwrap();
        assert_eq!(first, instances.path().join("My- -1"));
        assert_ne!(first, second);
        create(instances.path(), "../..", "26.1.2").unwrap();
        fs::create_dir(instances.path().join("no instance")).unwrap();

        let names = list(instances.path(), &launcher).unwrap();
        let names: Vec<&str> = names.iter().map(|each| each.name.as_str()).collect();
        assert_eq!(names, ["../..", "My: #1", "My: #1"]);
        assert!(first.join("minecraft/mods").is_dir());
        assert!(
            list(&instances.path().join("none"), &launcher)
                .unwrap()
                .is_empty()
        );
    }
}
