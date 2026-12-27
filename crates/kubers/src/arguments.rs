use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use kubers_core::{Loader, Side};
use kubers_instance::Game;
use kubers_report::Language;

/// A Minecraft mod loader that says what is wrong.
#[derive(Debug, Parser)]
#[command(version)]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Checks whether the mods of an instance can run together.
    Check(Check),
    /// Runs the game and explains what happened if it crashes.
    ///
    /// Made to be a launcher's wrapper command: in Prism Launcher or
    /// PolyMC, set it to `kubers run --`.
    Run(Run),
    /// Explains a crash that already happened.
    Explain(Explain),
    /// Builds a mod of kubers' own from its folder, into a `.krs` file.
    Build(Build),
    /// Builds a mod again whenever it changes, and has the running game take
    /// it over.
    Dev(Dev),
    /// Turns into the game; `run` uses it on itself.
    #[cfg(target_os = "linux")]
    #[command(hide = true)]
    BecomeGame {
        /// The process whose end ends the game.
        parent: u32,
        /// The game's command.
        #[arg(last = true)]
        command: Vec<OsString>,
    },
}

#[derive(Debug, Args)]
pub(crate) struct Run {
    #[command(flatten)]
    pub(crate) language: LanguageChoice,
    /// Leaves the game's loading as it is, without kubers' speedups.
    #[arg(long)]
    pub(crate) no_boost: bool,
    /// The command the launcher would run the game with.
    #[arg(last = true, required = true)]
    pub(crate) command: Vec<OsString>,
}

#[derive(Debug, Args)]
pub(crate) struct Explain {
    /// The crash report, or the instance's folder to explain its latest.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
    #[command(flatten)]
    pub(crate) language: LanguageChoice,
}

#[derive(Debug, Args)]
pub(crate) struct Build {
    /// The mod's folder, with its `mod.toml`.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
}

#[derive(Debug, Args)]
pub(crate) struct Dev {
    /// The mod's folder, with its `mod.toml`.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
    /// The folder of the instance to try it in.
    #[arg(long)]
    pub(crate) game: PathBuf,
}

#[derive(Debug, Args)]
pub(crate) struct LanguageChoice {
    /// The report's language; the system's by default.
    #[arg(long, value_enum)]
    lang: Option<Lang>,
}

#[derive(Debug, Args)]
pub(crate) struct Check {
    /// The instance's folder, or its mods folder.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
    /// The Minecraft version, when it cannot be found out.
    #[arg(long, requires = "loader")]
    minecraft: Option<String>,
    /// The mod loader and its version, such as `neoforge@21.1.224`.
    #[arg(long, requires = "minecraft", value_parser = parse_loader)]
    loader: Option<(Loader, String)>,
    /// Checks for a dedicated server instead of the game.
    #[arg(long)]
    server: bool,
    #[command(flatten)]
    pub(crate) language: LanguageChoice,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Lang {
    En,
    Pt,
}

impl Check {
    /// The game given by hand, if it was.
    pub(crate) fn game(&self) -> Option<Game> {
        let (loader, loader_version) = self.loader.clone()?;
        Some(Game {
            minecraft: self.minecraft.clone()?,
            loader,
            loader_version,
        })
    }

    pub(crate) fn side(&self) -> Side {
        if self.server {
            Side::Server
        } else {
            Side::Client
        }
    }
}

impl LanguageChoice {
    pub(crate) fn get(&self) -> Language {
        match self.lang {
            Some(Lang::En) => Language::English,
            Some(Lang::Pt) => Language::Portuguese,
            None => ["LC_ALL", "LC_MESSAGES", "LANG"]
                .into_iter()
                .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
                .map_or(Language::English, |locale| Language::from_locale(&locale)),
        }
    }
}

fn parse_loader(text: &str) -> Result<(Loader, String), String> {
    let (name, version) = text.split_once('@').ok_or("expected <loader>@<version>")?;
    let loader = match name {
        "neoforge" => Loader::NeoForge,
        "fabric" => Loader::Fabric,
        _ => return Err("the loader must be neoforge or fabric".to_owned()),
    };
    Ok((loader, version.to_owned()))
}
