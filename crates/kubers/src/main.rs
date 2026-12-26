//! The `kubers` command: wires the feature crates together.

mod arguments;
mod game;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use anyhow::Context;
use clap::Parser;
use kubers_core::{Diagnosis, Environment, Loader};
use kubers_instance::{Game, Instance};

use crate::arguments::{Arguments, Check, Command};

fn main() -> anyhow::Result<ExitCode> {
    match Arguments::parse().command {
        Command::Check(check) => run_check(&check),
        Command::Run(run) => game::run(&run),
        Command::Explain(explain) => game::explain(&explain),
        #[cfg(target_os = "linux")]
        Command::BecomeGame { parent, command } => {
            Err(kubers_launch::become_game(&command, parent)).context("cannot start the game")
        }
    }
}

/// Reports on a set of mods; the exit code is 1 when they cannot run.
fn run_check(check: &Check) -> anyhow::Result<ExitCode> {
    let path = check
        .path
        .canonicalize()
        .with_context(|| format!("cannot open {}", check.path.display()))?;
    let mods = kubers_instance::mods_folder(&path);
    let game = match check.game() {
        Some(game) => game,
        None => detect(&mods).context(
            "cannot tell which game these mods are for; \
             say it with --minecraft 1.21.1 --loader neoforge@21.1.224",
        )?,
    };
    let environment = Environment {
        waivers: kubers_instance::waivers(&mods, game.loader)?,
        minecraft: game.minecraft,
        loader: game.loader,
        loader_version: game.loader_version,
        side: check.side(),
    };

    let diagnosis = diagnose(&mods, &environment)?;
    print(&kubers_report::render(
        &diagnosis,
        &environment,
        check.language.get(),
    ))?;
    Ok(if diagnosis.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Finds the game of an instance. One without a loader gets the one its
/// mods need, which kubers brings.
fn detect(mods: &Path) -> anyhow::Result<Game> {
    let minecraft = match kubers_instance::detect(mods)? {
        Instance::Modded(game) => return Ok(game),
        Instance::Vanilla { minecraft } => minecraft,
    };
    let (loader, version) = match kubers_jars::main_loader(mods)? {
        Some(Loader::NeoForge) => (Loader::NeoForge, kubers_neoforge::version_for(&minecraft)),
        _ => (
            Loader::Fabric,
            kubers_fabric::supports(&minecraft).then_some(kubers_fabric::VERSION),
        ),
    };
    let version = version.with_context(|| {
        format!(
            "this instance has no mod loader, and kubers cannot load \
             {loader} mods by itself on Minecraft {minecraft}"
        )
    })?;
    Ok(Game {
        minecraft,
        loader,
        loader_version: version.to_owned(),
    })
}

fn diagnose(mods: &Path, environment: &Environment) -> anyhow::Result<Diagnosis> {
    let folder = kubers_jars::read_folder(mods, environment.loader)?;
    Ok(kubers_resolve::diagnose(folder, environment))
}

fn print(report: &str) -> anyhow::Result<()> {
    io::stdout()
        .write_all(report.as_bytes())
        .context("cannot write the report")
}
