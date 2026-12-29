//! Running the game, and explaining why it stopped.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

use anyhow::Context;
use kubers_boost::Boost;
use kubers_core::{ClassHolders, Crash, Environment, Finding, Language, Loader, Mod, Side};
use kubers_crash::CrashReport;
use kubers_files::write_whole;
use kubers_instance::Instance;
use kubers_launch::{Ending, Outcome};
use kubers_screen::Screen;

use crate::arguments::{Explain, Run};
use crate::{detect, diagnose, print, read_mods};

/// Where kubers keeps its files, inside the game's folder.
pub(crate) const OWN_FOLDER: &str = ".kubers";

/// Runs the game in place of the launcher, passing on its exit code.
pub(crate) fn run(run: &Run) -> anyhow::Result<ExitCode> {
    let game = Game {
        side: Side::Client,
        language: run.language.get(),
        speeds_up: !run.no_boost,
        report: run.report.as_deref(),
    };
    game.run(&run.command)
}

/// How to run a game, or a dedicated server.
#[derive(Debug)]
pub(crate) struct Game<'a> {
    pub(crate) side: Side,
    pub(crate) language: Language,
    /// Whether its loading is made faster.
    pub(crate) speeds_up: bool,
    /// Where to write too what is told about a crash.
    pub(crate) report: Option<&'a Path>,
}

impl Game<'_> {
    /// Runs the command in the current folder, which is the game's, with the mods
    /// that are there.
    ///
    /// Whatever goes wrong on kubers' side is only mentioned: it must never be
    /// the reason a game does not open.
    pub(crate) fn run(&self, command: &[OsString]) -> anyhow::Result<ExitCode> {
        let language = self.language;
        let given = command;
        let folder = env::current_dir().context("cannot tell the game's folder")?;
        let mods = kubers_instance::mods_folder(&folder);
        let krs = kubers_krs::find(&mods).unwrap_or_default();
        let environment = match detect(&mods, self.side) {
            Err(error) if !krs.is_empty() || self.needs_mods(&mods) => {
                return Ok(self.refuse(&error));
            }
            detected => mention(detected),
        };
        let problems = environment
            .as_ref()
            .and_then(|environment| mention(find_problems(&mods, environment, language)).flatten());
        if let Some(problems) = &problems {
            mention(print(&framed(problems)));
        }

        // Kept until the game ends, for the game reads from it.
        let boost = if self.speeds_up {
            mention(Boost::prepare().context("cannot speed the game up"))
        } else {
            None
        };
        let mut command = given.to_vec();
        if let Some(boost) = &boost {
            command = kubers_launch::add_options(&command, &boost.options());
        }
        if let Some(environment) = &environment {
            match own_loader(&folder, &mods, environment, &krs, given) {
                Ok(options) if options.is_empty() => {}
                Ok(options) => {
                    command = kubers_launch::add_options(&command, &options);
                    if self.side == Side::Client {
                        // In front of the loader, which is how it goes before NeoForge's.
                        let screen = Screen::prepare(&folder, Path::new(OWN_FOLDER));
                        let screen =
                            mention(screen.context("the game loads without kubers' screen"));
                        let options = screen.map_or_default(|screen| screen.options());
                        command = kubers_launch::add_options(&command, &options);
                    }
                }
                Err(error) => return Ok(self.refuse(&error)),
            }
        }
        let outcome = kubers_launch::run(&command, &wrapper()?)?;
        if let Some(crash) = mention(explain_outcome(&folder, &outcome, self.side)).flatten() {
            // What was wrong from the start has scrolled away by now, and is
            // the likeliest cause.
            let problems = problems.map_or_default(|problems| problems + "\n");
            let explained = kubers_report::render_crash(&crash, language);
            let file = outcome.report.as_ref().or(outcome.native_log.as_ref());
            let file = file.map_or_default(|file| format!("\n{}\n", file.display()));
            self.tell(&(problems + &explained + &file));
        }
        Ok(ExitCode::from(outcome.code))
    }

    /// Whether a server has mods, without which it would ruin its world. For the
    /// game, a launcher may have put a loader there that kubers does not know.
    fn needs_mods(&self, mods: &Path) -> bool {
        let needed = kubers_jars::needed_loaders(mods);
        self.side == Side::Server && needed.is_ok_and(|needed| !needed.is_empty())
    }

    /// Tells why the game is not open, also to the launcher that wants to know.
    fn tell(&self, report: &str) {
        mention(print(&framed(report)));
        if let Some(file) = self.report {
            let written = write_whole(file, report.as_bytes());
            mention(written.with_context(|| format!("cannot write {}", file.display())));
        }
    }

    /// Leaves the game closed. Opened without its mods, it would drop all that is
    /// theirs from the player's worlds.
    fn refuse(&self, error: &anyhow::Error) -> ExitCode {
        let reason = format!("{error:#}");
        self.tell(&kubers_report::render_not_loaded(&reason, self.language));
        ExitCode::FAILURE
    }
}

/// Explains a crash that already happened.
pub(crate) fn explain(explain: &Explain) -> anyhow::Result<ExitCode> {
    let path = explain
        .path
        .canonicalize()
        .with_context(|| format!("cannot open {}", explain.path.display()))?;
    let file = if path.is_dir() {
        let game = kubers_instance::game_folder(&path);
        kubers_launch::newest_report(&game)
            .with_context(|| format!("no crash report in {}", game.display()))?
    } else {
        path
    };
    let crash = if is_native_log(&file) {
        kubers_crash::explain_native(&read(&file)?)
    } else {
        // `<game>/crash-reports/<file>`
        let game = file.ancestors().nth(2).unwrap_or(&file);
        let side = match kubers_server::Server::open(game) {
            Ok(_) => Side::Server,
            Err(_) => Side::Client,
        };
        explain_report(game, &CrashReport::parse(&read(&file)?), side)?
    };
    let report = kubers_report::render_crash(&crash, explain.language.get());
    print(&format!("{}\n\n{report}", file.display()))?;
    Ok(ExitCode::SUCCESS)
}

fn is_native_log(file: &Path) -> bool {
    file.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with("hs_err_pid"))
}

/// Checks the mods before the game opens, giving the report on what is
/// wrong, if anything is.
fn find_problems(
    mods: &Path,
    environment: &Environment,
    language: Language,
) -> anyhow::Result<Option<String>> {
    let diagnosis = diagnose(mods, environment)?;
    Ok((!diagnosis.problems.is_empty())
        .then(|| kubers_report::render(&diagnosis, environment, language)))
}

/// Gets a loader ready for an instance that has mods but nothing to load
/// them, giving what Java is to be told.
fn own_loader(
    folder: &Path,
    mods: &Path,
    environment: &Environment,
    krs: &[PathBuf],
    command: &[OsString],
) -> anyhow::Result<Vec<OsString>> {
    if matches!(kubers_instance::detect(mods)?, Instance::Modded(_)) {
        anyhow::ensure!(
            krs.is_empty(),
            "kubers only loads .krs mods in an instance without a mod loader"
        );
        return Ok(Vec::new());
    }
    let found = read_mods(mods, environment)?.mods;
    let guest_files = guest_files(&found, environment);
    let chosen = kubers_resolve::select(found, environment);
    if chosen.is_empty() && krs.is_empty() {
        return Ok(Vec::new());
    }
    let program = kubers_launch::java(command).context("the game's command does not run Java")?;
    let own = Path::new(OWN_FOLDER);
    let minecraft = &environment.minecraft;
    if environment.loader == Loader::NeoForge {
        let class_path = kubers_launch::class_path(command)
            .context("the game's command does not say where its files are")?;
        let java = kubers_neoforge::Java {
            program,
            class_path,
        };
        let ids = chosen
            .iter()
            .map(|each| (each.id.to_string(), each.source.file.clone()))
            .collect();
        let mut options = Vec::new();
        let mut extra = kubers_neoforge::ExtraMods::default();
        if environment.guest.is_some() {
            let guests = chosen
                .into_iter()
                .filter(|each| guest_files.contains(&each.source.file))
                .collect();
            let guests = kubers_jars::unpack(mods, guests, &folder.join(own).join("mods"))?;
            let bridge = kubers_bridge::prepare(folder, own, environment.side, &guests)?;
            options.extend(bridge.options());
            extra.load.extend_from_slice(bridge.jars());
            extra.hide = guest_files;
        }
        if !krs.is_empty() {
            let krs = kubers_krs::prepare(folder, own, krs, &ids)?;
            options.extend(krs.options());
            extra.load.extend_from_slice(krs.jars());
        }
        let neoforge =
            kubers_neoforge::prepare(folder, own, minecraft, environment.side, java, &extra)?;
        return Ok([neoforge.options(), options].concat());
    }
    let unpacked = kubers_jars::unpack(mods, chosen, &folder.join(own).join("mods"))?;
    let loader = kubers_fabric::prepare(folder, own, minecraft, environment.side, &unpacked)?;
    Ok(loader.options())
}

/// The jars in the mods folder that the installed loader cannot load.
fn guest_files(found: &[Mod], environment: &Environment) -> Vec<String> {
    found
        .iter()
        .filter(|each| !each.source.is_bundled() && each.loader != environment.loader)
        .map(|each| each.source.file.clone())
        .collect()
}

/// Explains how the game ended, or gives nothing when it ended well.
fn explain_outcome(folder: &Path, outcome: &Outcome, side: Side) -> anyhow::Result<Option<Crash>> {
    let mut crash = explain_ending(folder, outcome, side)?;
    if let Some(crash) = crash.as_mut().filter(|_| !outcome.missing_files.is_empty()) {
        // Without its files the game fails in all sorts of ways, none of
        // which means anything until they are there.
        crash.findings = vec![Finding::IncompleteGame {
            missing: outcome.missing_files.clone(),
        }];
        crash.technical = None;
    }
    Ok(crash)
}

fn explain_ending(folder: &Path, outcome: &Outcome, side: Side) -> anyhow::Result<Option<Crash>> {
    // The loader's own error screen writes a report and then ends normally.
    if let Some(file) = &outcome.report {
        return explain_report(folder, &CrashReport::parse(&read(file)?), side).map(Some);
    }
    if let Some(file) = &outcome.native_log {
        return Ok(Some(kubers_crash::explain_native(&read(file)?)));
    }
    match outcome.ending {
        Ending::Normal => Ok(None),
        Ending::Killed => Ok(Some(Crash {
            findings: vec![Finding::Killed],
            technical: None,
        })),
        Ending::Failed => match CrashReport::parse_output(&outcome.output) {
            Some(report) => explain_report(folder, &report, side).map(Some),
            None => Ok(Some(Crash::default())),
        },
    }
}

fn explain_report(folder: &Path, report: &CrashReport, side: Side) -> anyhow::Result<Crash> {
    let mods = kubers_instance::mods_folder(folder);
    // Without knowing the loader the mods cannot be read, but the report
    // still says something by itself.
    let Some(environment) = mention(detect(&mods, side)) else {
        return Ok(kubers_crash::explain(
            report,
            &[],
            &ClassHolders::new(),
            side,
        ));
    };
    let installed = read_mods(&mods, &environment)?.mods;
    let holders = kubers_jars::find_holders(&mods, &environment.loaders(), &report.classes())?;
    Ok(kubers_crash::explain(report, &installed, &holders, side))
}

fn read(file: &Path) -> anyhow::Result<String> {
    let bytes = fs::read(file).with_context(|| format!("cannot read {}", file.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Sets a report apart from the game's own output around it.
fn framed(report: &str) -> String {
    let rule = "═".repeat(72);
    format!("\n{rule}\n kubers\n{rule}\n\n{report}\n{rule}\n")
}

/// Gives the value, or says why there is none and goes on without it.
pub(crate) fn mention<T>(result: anyhow::Result<T>) -> Option<T> {
    result
        .inspect_err(|error| {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "kubers: {error:#}");
        })
        .ok()
}

/// The command that turns into the game, tied to this process.
#[cfg(target_os = "linux")]
fn wrapper() -> anyhow::Result<Vec<OsString>> {
    let kubers = env::current_exe().context("cannot find kubers' own program")?;
    let parent = std::process::id().to_string();
    Ok(vec![
        kubers.into(),
        "become-game".into(),
        parent.into(),
        "--".into(),
    ])
}

#[cfg(not(target_os = "linux"))]
#[expect(clippy::unnecessary_wraps, reason = "it can fail on Linux")]
fn wrapper() -> anyhow::Result<Vec<OsString>> {
    Ok(Vec::new())
}
