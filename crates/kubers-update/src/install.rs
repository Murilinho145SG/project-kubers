//! How this copy of kubers was installed, for a new one has to come the same
//! way: over the file itself, by the system's packages, or by an installer.

use std::env::consts::{ARCH, OS};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

use flate2::read::GzDecoder;
use tar::Archive;

use crate::{Next, UpdateError};

/// Says how it was installed. Each package has its own in it.
const MARK: &str = "install-kind";
/// Where a system's package has it, from the program's folder.
const PACKAGE_MARK: &str = "../lib/kubers/install-kind";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Install {
    kind: Kind,
    /// The end of the name that its files have.
    end: &'static str,
    /// What is replaced: a file, or on macOS the folder of the app.
    place: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    AppImage,
    Archive,
    Deb,
    Rpm,
    Pacman,
    App,
    Setup,
    Msi,
}

impl Install {
    /// Tells how a program was installed, if it is a way that a new version
    /// can come by too.
    pub(crate) fn of(program: &Path) -> Option<Self> {
        if let Some(image) = image(program) {
            return Self::new(Kind::AppImage, image, ARCH);
        }
        if let Some(app) = app(program) {
            return Self::new(Kind::App, app, ARCH);
        }
        let folder = program.parent()?;
        let mark = fs::read_to_string(folder.join(MARK))
            .or_else(|_| fs::read_to_string(folder.join(PACKAGE_MARK)))
            .ok()?;
        let kind = match (OS, mark.trim()) {
            ("linux", "archive") => Kind::Archive,
            ("linux", "deb") => Kind::Deb,
            ("linux", "rpm") => Kind::Rpm,
            ("linux", "pacman") => Kind::Pacman,
            ("windows", "setup") => Kind::Setup,
            ("windows", "msi") => Kind::Msi,
            _ => return None,
        };
        Self::new(kind, program.to_owned(), ARCH)
    }

    fn new(kind: Kind, place: PathBuf, arch: &str) -> Option<Self> {
        let (x86, arm) = match kind {
            Kind::AppImage => ("-x86_64.AppImage", "-aarch64.AppImage"),
            Kind::Archive => ("-x86_64-linux.tar.gz", "-aarch64-linux.tar.gz"),
            Kind::Deb => ("_amd64.deb", "_arm64.deb"),
            Kind::Rpm => (".x86_64.rpm", ".aarch64.rpm"),
            Kind::Pacman => ("-x86_64.pkg.tar.zst", "-aarch64.pkg.tar.zst"),
            Kind::App => ("-x86_64-macos.tar.gz", "-aarch64-macos.tar.gz"),
            Kind::Setup => ("-x86_64-setup.exe", "-arm64-setup.exe"),
            Kind::Msi => ("-x86_64.msi", "-arm64.msi"),
        };
        let end = match arch {
            "x86_64" => x86,
            "aarch64" => arm,
            _ => return None,
        };
        Some(Self { kind, end, place })
    }

    pub(crate) fn file_end(&self) -> &'static str {
        self.end
    }

    /// Puts a file of a release in place, or prepares its installer.
    pub(crate) fn put(&self, file: &Path) -> Result<Next, UpdateError> {
        let place = self.place.as_path();
        match self.kind {
            Kind::AppImage => {
                let new = beside(place, "new");
                fs::copy(file, &new)?;
                make_runnable(&new)?;
                fs::rename(&new, place)?;
            }
            Kind::Archive => {
                let new = beside(place, "new");
                unpack_program(file, place.file_name().unwrap_or_default(), &new)?;
                make_runnable(&new)?;
                fs::rename(&new, place)?;
            }
            Kind::App => swap_app(file, place)?,
            Kind::Deb | Kind::Rpm | Kind::Pacman => {
                let command = package_command(self.kind, is_there);
                // Asks for the administrator's password in a window.
                let status = Command::new("pkexec").args(command).arg(file).status()?;
                if !status.success() {
                    return Err(UpdateError::Refused(status.to_string()));
                }
            }
            Kind::Setup => {
                return Ok(Next::Install {
                    program: file.to_owned(),
                    arguments: ["/SILENT", "/NORESTART"].map(OsString::from).into(),
                });
            }
            Kind::Msi => {
                return Ok(Next::Install {
                    program: "msiexec".into(),
                    arguments: vec![
                        "/i".into(),
                        file.into(),
                        "/passive".into(),
                        // Has it start kubers after.
                        "KUBERS_RESTART=1".into(),
                    ],
                });
            }
        }
        // What is in place does not need its package any more.
        fs::remove_file(file)?;
        Ok(Next::Start(match self.kind {
            Kind::App => place.join("Contents/MacOS/kubers"),
            _ => place.to_owned(),
        }))
    }
}

/// The `AppImage` that a program runs from. Its variables are inherited by
/// all that is started from one, so they may be those of another program.
pub(crate) fn image(program: &Path) -> Option<PathBuf> {
    let unpacked = PathBuf::from(env::var_os("APPDIR")?);
    let image = PathBuf::from(env::var_os("APPIMAGE")?);
    program.starts_with(unpacked).then_some(image)
}

/// The app that a program is in, on macOS.
fn app(program: &Path) -> Option<PathBuf> {
    let app = program.ancestors().nth(3)?;
    let is_app = app.extension() == Some(OsStr::new("app"))
        && program
            .strip_prefix(app)
            .ok()?
            .starts_with("Contents/MacOS");
    is_app.then(|| app.to_owned())
}

/// Another name in the same folder, so that moving it there is one step.
fn beside(place: &Path, end: &str) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(place.file_name().unwrap_or_default());
    name.push(".");
    name.push(end);
    place.with_file_name(name)
}

/// What installs a package along with what it needs.
fn package_command(kind: Kind, is_there: impl Fn(&str) -> bool) -> &'static [&'static str] {
    match kind {
        Kind::Deb => &["apt-get", "install", "-y"],
        Kind::Pacman => &["pacman", "-U", "--noconfirm"],
        _ if is_there("dnf") => &["dnf", "install", "-y"],
        _ if is_there("zypper") => &[
            "zypper",
            "--non-interactive",
            "install",
            "--allow-unsigned-rpm",
        ],
        _ => &["rpm", "-U"],
    }
}

fn is_there(program: &str) -> bool {
    env::var_os("PATH")
        .is_some_and(|path| env::split_paths(&path).any(|folder| folder.join(program).is_file()))
}

/// Writes the program that is in an archive.
fn unpack_program(archive: &Path, name: &OsStr, into: &Path) -> Result<(), UpdateError> {
    let mut archive = Archive::new(GzDecoder::new(fs::File::open(archive)?));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if entry.header().entry_type().is_file() && entry.path()?.file_name() == Some(name) {
            io::copy(&mut entry, &mut fs::File::create(into)?)?;
            return Ok(());
        }
    }
    Err(UpdateError::Missing(name.to_string_lossy().into_owned()))
}

/// Puts the app of an archive in the place of another one. That one comes back
/// when it fails.
fn swap_app(archive: &Path, place: &Path) -> Result<(), UpdateError> {
    let (new, old) = (beside(place, "new"), beside(place, "old"));
    for left in [&new, &old] {
        if left.exists() {
            fs::remove_dir_all(left)?;
        }
    }
    Archive::new(GzDecoder::new(fs::File::open(archive)?)).unpack(&new)?;
    let unpacked = new.join("kubers.app");
    if !unpacked.join("Contents/MacOS/kubers").is_file() {
        fs::remove_dir_all(&new)?;
        return Err(UpdateError::Missing("kubers.app".into()));
    }
    fs::rename(place, &old)?;
    if let Err(error) = fs::rename(&unpacked, place) {
        fs::rename(&old, place)?;
        return Err(error.into());
    }
    fs::remove_dir_all(&new)?;
    // The new one is in place. Should the old one stay, it is in nobody's way.
    let _ = fs::remove_dir_all(&old);
    Ok(())
}

#[cfg(unix)]
fn make_runnable(file: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(file, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail on Unix")]
fn make_runnable(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Turns into the new version, so that there are never two: the second would
/// find the first one open and end.
#[cfg(unix)]
pub(crate) fn start(next: Next) -> io::Result<()> {
    use std::os::unix::process::CommandExt;
    let mut command = match next {
        Next::Start(program) => Command::new(program),
        Next::Install { program, arguments } => {
            let mut command = Command::new(program);
            command.args(arguments);
            command
        }
    };
    Err(command.exec())
}

#[cfg(not(unix))]
pub(crate) fn start(next: Next) -> io::Result<()> {
    let mut command = match next {
        Next::Start(program) => Command::new(program),
        Next::Install { program, arguments } => {
            let mut command = Command::new(program);
            command.args(arguments);
            command
        }
    };
    command.spawn().map(drop)
}

#[cfg(test)]
mod tests {
    use flate2::Compression;
    use flate2::write::GzEncoder;

    use super::*;

    fn archive(path: &Path, files: &[(&str, &[u8])]) {
        let gzip = GzEncoder::new(fs::File::create(path).unwrap(), Compression::fast());
        let mut archive = tar::Builder::new(gzip);
        for (name, bytes) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o755);
            header.set_cksum();
            archive.append_data(&mut header, name, *bytes).unwrap();
        }
        archive.into_inner().unwrap().finish().unwrap();
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn packages_are_told_by_their_mark() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("bin/kubers");
        fs::create_dir_all(folder.path().join("bin")).unwrap();
        fs::create_dir_all(folder.path().join("lib/kubers")).unwrap();
        assert_eq!(Install::of(&program), None);
        fs::write(folder.path().join("lib/kubers/install-kind"), "rpm\n").unwrap();
        assert_eq!(Install::of(&program).unwrap().kind, Kind::Rpm);
        fs::write(folder.path().join("bin/install-kind"), "archive\n").unwrap();
        assert_eq!(Install::of(&program).unwrap().kind, Kind::Archive);
        // Nobody makes files for other computers.
        assert_eq!(Install::new(Kind::Deb, program, "riscv64"), None);
    }

    #[test]
    fn the_program_of_an_archive_takes_the_place_of_the_old_one() {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("kubers");
        fs::write(&place, "old").unwrap();
        let file = folder.path().join("new.tar.gz");
        archive(
            &file,
            &[
                ("kubers-9.9.9/kubers.desktop", b"entry"),
                ("kubers-9.9.9/kubers", b"new"),
            ],
        );
        let install = Install::new(Kind::Archive, place.clone(), "x86_64").unwrap();
        assert_eq!(install.put(&file).unwrap(), Next::Start(place.clone()));
        assert_eq!(fs::read(&place).unwrap(), b"new");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn apps_are_swapped_whole_or_not_at_all() {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("My kubers.app");
        let program = place.join("Contents/MacOS/kubers");
        fs::create_dir_all(program.parent().unwrap()).unwrap();
        fs::write(&program, "old").unwrap();
        fs::write(place.join("Contents/gone"), "old").unwrap();
        assert_eq!(app(&program), Some(place.clone()));

        let file = folder.path().join("new.tar.gz");
        archive(&file, &[("other/file", b"new")]);
        let install = Install::new(Kind::App, place.clone(), "aarch64").unwrap();
        assert!(install.put(&file).is_err());
        assert_eq!(fs::read(&program).unwrap(), b"old");

        archive(&file, &[("kubers.app/Contents/MacOS/kubers", b"new")]);
        assert_eq!(install.put(&file).unwrap(), Next::Start(program.clone()));
        assert_eq!(fs::read(&program).unwrap(), b"new");
        assert!(!place.join("Contents/gone").exists());
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn rpms_are_installed_by_what_the_system_has() {
        let with = |there: &str| package_command(Kind::Rpm, |name| name == there)[0];
        assert_eq!(
            [with("dnf"), with("zypper"), with("")],
            ["dnf", "zypper", "rpm"]
        );
    }
}
