//! The `kubers` command: wires the feature crates together.

mod arguments;
mod game;
mod launcher;
mod mods;
mod setup;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use anyhow::Context;
use clap::Parser;
use kubers_core::{Diagnosis, Environment, Guest, Loader, ModFolder, Side};
use kubers_instance::{Game, Instance};

use crate::arguments::{Arguments, Check, Command, system_language};

fn main() -> anyhow::Result<ExitCode> {
    let Some(command) = Arguments::parse().command else {
        // This is how it starts when its file is opened by a double click.
        launcher::open(system_language())?;
        return Ok(ExitCode::SUCCESS);
    };
    match command {
        Command::Check(check) => run_check(&check),
        Command::Run(run) => game::run(&run),
        Command::Explain(explain) => game::explain(&explain),
        Command::Setup => {
            setup::open(system_language())?;
            Ok(ExitCode::SUCCESS)
        }
        Command::New(new) => mods::create(&new),
        Command::Build(build) => {
            let made = kubers_krs::build(&build.path)?;
            print(&format!("{}\n", made.display()))?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Dev(dev) => mods::develop(&dev),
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
    let environment = match check.game() {
        Some(game) => environment(&mods, game, None, check.side())?,
        None => detect(&mods, check.side()).context(
            "cannot tell which game these mods are for; \
             say it with --minecraft 1.21.1 --loader neoforge@21.1.224",
        )?,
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
/// mods need, which kubers brings, or both when they are of two kinds.
fn detect(mods: &Path, side: Side) -> anyhow::Result<Environment> {
    let minecraft = match kubers_instance::detect(mods)? {
        Instance::Modded(game) => return environment(mods, game, None, side),
        Instance::Vanilla { minecraft } => minecraft,
    };
    let mut needed = kubers_jars::needed_loaders(mods)?;
    if !kubers_bridge::supports(&minecraft) {
        // Those that most of the mods need come first.
        needed.truncate(1);
    }
    if !kubers_krs::find(mods)?.is_empty() {
        // It is NeoForge that takes mods of kubers' own into the game.
        anyhow::ensure!(
            kubers_krs::supports(&minecraft),
            "kubers cannot load .krs mods on Minecraft {minecraft}"
        );
        if !needed.contains(&Loader::NeoForge) {
            needed.push(Loader::NeoForge);
        }
    }
    let neoforge = if needed.contains(&Loader::NeoForge) {
        neoforge_for(mods, &minecraft)?.map(|version| (Loader::NeoForge, version))
    } else {
        None
    };
    let fabric = kubers_fabric::supports(&minecraft)
        .then_some((Loader::Fabric, kubers_fabric::VERSION))
        .filter(|_| neoforge.is_none() && needed.first() != Some(&Loader::NeoForge));
    let (loader, version) = neoforge.or(fabric).with_context(|| {
        let loader = needed.first().unwrap_or(&Loader::Fabric);
        format!(
            "this instance has no mod loader, and kubers cannot load \
             {loader} mods by itself on Minecraft {minecraft}"
        )
    })?;
    let guest = (loader == Loader::NeoForge && needed.contains(&Loader::Fabric)).then(|| Guest {
        loader: Loader::Fabric,
        version: kubers_bridge::FABRIC_VERSION.to_owned(),
    });
    let game = Game {
        minecraft,
        loader,
        loader_version: version.to_owned(),
    };
    environment(mods, game, guest, side)
}

/// The oldest `NeoForge` that all mods accept, or the newest when none is.
fn neoforge_for(mods: &Path, minecraft: &str) -> anyhow::Result<Option<&'static str>> {
    let versions: Vec<_> = kubers_neoforge::versions_for(minecraft).collect();
    let [_, _, ..] = versions[..] else {
        return Ok(versions.first().copied());
    };
    let found = kubers_jars::read_folder(mods, Loader::NeoForge, None)?.mods;
    let accept = |version: &&&str| kubers_resolve::accept(&found, Loader::NeoForge, version);
    let accepted = versions.iter().find(accept);
    Ok(accepted.or(versions.last()).copied())
}

fn environment(
    mods: &Path,
    game: Game,
    guest: Option<Guest>,
    side: Side,
) -> anyhow::Result<Environment> {
    Ok(Environment {
        waivers: kubers_instance::waivers(mods, game.loader)?,
        minecraft: game.minecraft,
        loader: game.loader,
        loader_version: game.loader_version,
        guest,
        side,
    })
}

fn read_mods(mods: &Path, environment: &Environment) -> anyhow::Result<ModFolder> {
    let guest = environment.guest.as_ref().map(|guest| guest.loader);
    Ok(kubers_jars::read_folder(mods, environment.loader, guest)?)
}

fn diagnose(mods: &Path, environment: &Environment) -> anyhow::Result<Diagnosis> {
    Ok(kubers_resolve::diagnose(
        read_mods(mods, environment)?,
        environment,
    ))
}

fn print(report: &str) -> anyhow::Result<()> {
    io::stdout()
        .write_all(report.as_bytes())
        .context("cannot write the report")
}
