//! The launchers on this computer that kubers can be set up in: those that
//! have a setting for a program to run the game with.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

use kubers_files::write_whole;

use crate::SetupError;
use crate::settings::Settings;

#[derive(Debug, PartialEq, Eq)]
struct Kind {
    name: &'static str,
    /// Its settings file, by which its folder is known.
    file: &'static str,
    /// The folder's name among the data of programs.
    folder: &'static str,
    /// The one it has inside of Flatpak.
    flatpak: Option<&'static str>,
    /// What the name of its running program starts with.
    program: &'static str,
}

const KINDS: [Kind; 3] = [
    Kind {
        name: "Prism Launcher",
        file: "prismlauncher.cfg",
        folder: "PrismLauncher",
        flatpak: Some("org.prismlauncher.PrismLauncher"),
        program: "prismlauncher",
    },
    Kind {
        name: "PolyMC",
        file: "polymc.cfg",
        folder: "PolyMC",
        flatpak: Some("org.polymc.PolyMC"),
        program: "polymc",
    },
    Kind {
        name: "MultiMC",
        file: "multimc.cfg",
        folder: "multimc",
        flatpak: None,
        program: "multimc",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Launcher {
    kind: &'static Kind,
    folder: PathBuf,
}

/// Finds the launchers in the folders they use when nobody tells them
/// otherwise.
pub(crate) fn find() -> Vec<Launcher> {
    let home = env::home_dir();
    let in_home = |path: &str| home.as_ref().map(|home| home.join(path));
    let data = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        in_home("Library/Application Support")
    } else {
        let set = env::var_os("XDG_DATA_HOME").filter(|path| !path.is_empty());
        set.map(PathBuf::from).or_else(|| in_home(".local/share"))
    };
    let flatpaks = in_home(".var/app").filter(|_| cfg!(target_os = "linux"));
    find_in(data.as_deref(), flatpaks.as_deref())
}

fn find_in(data: Option<&Path>, flatpaks: Option<&Path>) -> Vec<Launcher> {
    let folders = KINDS.iter().flat_map(|kind| {
        let usual = data.map(|data| data.join(kind.folder));
        let flatpak = flatpaks.zip(kind.flatpak);
        let flatpak = flatpak.map(|(all, id)| all.join(id).join("data").join(kind.folder));
        usual.into_iter().chain(flatpak)
    });
    folders.filter_map(|folder| at(&folder)).collect()
}

/// The launcher that keeps its things in a folder, if one does.
pub(crate) fn at(folder: &Path) -> Option<Launcher> {
    let kind = KINDS.iter().find(|kind| folder.join(kind.file).is_file())?;
    Some(Launcher {
        kind,
        folder: folder.to_owned(),
    })
}

impl Launcher {
    pub(crate) fn name(&self) -> &'static str {
        self.kind.name
    }

    pub(crate) fn settings(&self) -> Result<Settings, SetupError> {
        let file = self.folder.join(self.kind.file);
        let text = fs::read_to_string(&file).map_err(|error| SetupError::read(&file, error))?;
        Ok(Settings::parse(&text))
    }

    pub(crate) fn instances(&self, settings: &Settings) -> PathBuf {
        let set = settings.get("InstanceDir");
        let folder = if set.is_empty() { "instances" } else { &set };
        self.folder.join(folder)
    }

    /// Where the launcher runs kubers from. It is in the launcher's own
    /// folder because one inside of Flatpak sees no other.
    pub(crate) fn program(&self) -> PathBuf {
        let name = format!("kubers{}", env::consts::EXE_SUFFIX);
        self.folder.join("kubers").join(name)
    }

    /// Whether the launcher has another version of kubers than this one.
    pub(crate) fn is_outdated(&self, kubers: &Path) -> Result<bool, SetupError> {
        let there = match fs::read(self.program()) {
            Ok(there) => there,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(SetupError::read(&self.program(), error)),
        };
        let this = fs::read(kubers).map_err(|error| SetupError::read(kubers, error))?;
        Ok(there != this)
    }

    /// Puts this kubers where the launcher runs it from.
    pub(crate) fn install(&self, kubers: &Path) -> Result<(), SetupError> {
        let bytes = fs::read(kubers).map_err(|error| SetupError::read(kubers, error))?;
        let program = self.program();
        write_whole(&program, &bytes)
            .and_then(|()| fs::set_permissions(&program, fs::metadata(kubers)?.permissions()))
            .map_err(|error| SetupError::write(&program, error))
    }

    /// Whether the launcher is open. It would then write over what is changed
    /// in its files. When the system does not tell, it counts as closed.
    pub(crate) fn is_open(&self) -> bool {
        let mut command = if cfg!(windows) {
            let mut command = Command::new("tasklist");
            command.args(["/FO", "CSV", "/NH"]);
            command
        } else {
            let mut command = Command::new("ps");
            command.args(["-A", "-o", "comm="]);
            command
        };
        command.output().is_ok_and(|output| {
            is_among(self.kind.program, &String::from_utf8_lossy(&output.stdout))
        })
    }
}

/// Looks for a program in a list with one in each line.
fn is_among(program: &str, running: &str) -> bool {
    running.lines().any(|line| {
        // A path on macOS, a name in quotes on Windows, and a name with a dot
        // before it on NixOS.
        let name = line.rsplit('/').next().unwrap_or(line);
        let name = name.trim_start_matches(['"', '.', ' ']).to_lowercase();
        name.starts_with(program)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launchers_are_found_with_their_instances() {
        let home = tempfile::tempdir().unwrap();
        let polymc = home.path().join("PolyMC");
        let prism = home
            .path()
            .join("apps/org.prismlauncher.PrismLauncher/data/PrismLauncher");
        for (folder, file, text) in [
            (&polymc, "polymc.cfg", "InstanceDir=/games\n"),
            (&prism, "prismlauncher.cfg", "[General]\nInstanceDir=mine\n"),
        ] {
            fs::create_dir_all(folder).unwrap();
            fs::write(folder.join(file), text).unwrap();
        }
        // One that was removed, but left its folder.
        fs::create_dir(home.path().join("multimc")).unwrap();

        let found = find_in(Some(home.path()), Some(&home.path().join("apps")));
        let instances: Vec<PathBuf> = found
            .iter()
            .map(|each| each.instances(&each.settings().unwrap()))
            .collect();
        assert_eq!(instances, [prism.join("mine"), "/games".into()]);
    }

    #[test]
    fn a_launcher_gets_the_kubers_that_is_open() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("polymc.cfg"), "").unwrap();
        let launcher = at(folder.path()).unwrap();
        let kubers = folder.path().join("download");
        fs::write(&kubers, "one").unwrap();
        assert!(!launcher.is_outdated(&kubers).unwrap());

        launcher.install(&kubers).unwrap();
        assert!(!launcher.is_outdated(&kubers).unwrap());
        fs::write(&kubers, "two").unwrap();
        assert!(launcher.is_outdated(&kubers).unwrap());
        launcher.install(&kubers).unwrap();
        assert_eq!(fs::read(launcher.program()).unwrap(), b"two");
    }

    #[test]
    fn open_launchers_are_known_on_every_system() {
        assert!(is_among("polymc", "systemd\npolymc\n"));
        assert!(is_among("prismlauncher", ".prismlauncher-\n"));
        assert!(is_among("prismlauncher", "\"PrismLauncher.exe\",\"12\"\n"));
        assert!(is_among(
            "multimc",
            "/Applications/MultiMC.app/Contents/MacOS/MultiMC\n"
        ));
        assert!(!is_among("polymc", "java\nnot-polymc\n"));
    }
}
