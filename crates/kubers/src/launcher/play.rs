//! Playing an instance: getting the game, then running it as `kubers run`
//! does for any launcher.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, io, thread};

use kubers_core::Language;
use kubers_launcher::{Answer, Failure, Job, Stage};
use kubers_minecraft::{Player, Step};

use super::{Desk, fail};

/// What the game writes while it runs, in the instance's folder.
const LOG: &str = "kubers.log";
const REPORT: &str = "kubers-report.txt";
/// Tells the game which system to make its window with.
const DRIVER: &str = "SDL_VIDEO_DRIVER";
/// How often to look whether the game has been closed.
const LOOK_AGAIN: Duration = Duration::from_millis(200);
/// How much of the log to show when nothing else tells what happened.
const LAST_LINES: usize = 25;

impl Desk {
    pub(super) fn run(&self, folder: &Path, job: &Job) -> Answer<Option<String>> {
        let player = self.with_accounts(|accounts| {
            Ok(accounts.used().map(|account| Player {
                name: account.name.clone(),
                uuid: account.uuid.clone(),
                token: None,
            }))
        })?;
        let player = player.ok_or(Failure::NoAccount)?;
        let mut instance = self.library.open(folder).map_err(fail)?;
        let minecraft = instance.about.minecraft.clone();
        let start = self.minecraft.prepare(&minecraft, &job.progress, |step| {
            job.enter(match step {
                Step::Looking => Stage::Looking,
                Step::Java => Stage::Java,
                Step::Game => Stage::Game,
                Step::Assets => Stage::Assets,
            });
        });
        let start = start.map_err(fail)?;
        if job.progress.is_cancelled() {
            return Err(Failure::Cancelled);
        }

        // Players also put mods in the folder themselves.
        self.bring_port(folder, job)?;

        instance.note_opened().map_err(fail)?;
        let skin = self.dress(&player.uuid);
        let game = instance.game();
        let report = folder.join(REPORT);
        match fs::remove_file(&report) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(fail(error)),
            _ => {}
        }
        let log = fs::File::create(folder.join(LOG)).map_err(fail)?;
        let language = match self.language {
            Language::English => "en",
            Language::Portuguese => "pt",
        };
        let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let command = start.command(&player, &game, instance.about.memory);
        let mut child = Command::new(&self.kubers)
            .args(["run", "--lang", language, "--report"])
            .arg(&report)
            .arg("--")
            .args(kubers_launch::add_options(&command, &skin))
            .current_dir(&game)
            .envs(
                window_system(
                    |name| env::var_os(name).is_some_and(|set| !set.is_empty()),
                    &desktop,
                )
                .iter()
                .copied(),
            )
            .stdin(Stdio::null())
            // To a file, so that the game goes on when the launcher is closed.
            .stderr(log.try_clone().map_err(fail)?)
            .stdout(log)
            .spawn()
            .map_err(fail)?;
        job.enter(Stage::Playing);
        let opened = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().map_err(fail)? {
                break status;
            }
            if job.progress.is_cancelled() {
                child.kill().map_err(fail)?;
            }
            thread::sleep(LOOK_AGAIN);
        };
        // The player may have changed something about it meanwhile.
        let mut instance = self.library.open(folder).map_err(fail)?;
        instance.note_played(opened.elapsed()).map_err(fail)?;
        if job.progress.is_cancelled() {
            return Err(Failure::Cancelled);
        }
        match fs::read_to_string(&report) {
            Ok(report) => Ok(Some(report)),
            Err(_) if status.success() => Ok(None),
            Err(_) => Ok(Some(last_lines(&folder.join(LOG)))),
        }
    }
}

/// Has the game's window get a bar with its name and buttons.
///
/// On Wayland, GNOME leaves that to programs. The game leaves it to a library
/// whose usual plugin, with GTK, refuses to work in Java: that never runs a
/// program in the thread that it was started in. By way of X11 GNOME makes the
/// bar itself.
///
/// LWJGL picks the kind of OpenGL by what the session is, not by what the game
/// uses, and X11 takes no other than its own. So it is told the same.
fn window_system(
    is_set: impl Fn(&str) -> bool,
    desktop: &str,
) -> &'static [(&'static str, &'static str)] {
    let is_bare = desktop.split(':').any(|name| name == "GNOME")
        && is_set("WAYLAND_DISPLAY")
        && is_set("DISPLAY");
    let is_chosen = is_set(DRIVER) || is_set("SDL_VIDEODRIVER");
    if is_bare && !is_chosen {
        &[(DRIVER, "x11"), ("XDG_SESSION_TYPE", "x11")]
    } else {
        &[]
    }
}

fn last_lines(log: &Path) -> String {
    let log = fs::read(log).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let lines: Vec<&str> = log.lines().collect();
    lines[lines.len().saturating_sub(LAST_LINES)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_game_that_would_have_no_bar_goes_by_way_of_x11() {
        let with = |set: &[&str], desktop: &str| {
            !window_system(|name| set.contains(&name), desktop).is_empty()
        };
        let both = ["WAYLAND_DISPLAY", "DISPLAY"];
        assert!(with(&both, "ubuntu:GNOME"));
        assert!(!with(&both, "KDE"));
        assert!(!with(&["WAYLAND_DISPLAY"], "GNOME"));
        assert!(!with(&["DISPLAY"], "GNOME"));
        assert!(!with(&["WAYLAND_DISPLAY", "DISPLAY", DRIVER], "GNOME"));
    }
}
