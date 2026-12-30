use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::{Args, Parser, Subcommand, ValueEnum};
use kubers_core::{Language, Loader, Side};
use kubers_instance::Game;
use kubers_krs::Starter;

/// A Minecraft mod loader that says what is wrong.
///
/// Without a command it opens its own launcher.
#[derive(Debug, Parser)]
#[command(version)]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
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
    /// Runs a dedicated server, with the mods in its folder.
    ///
    /// Players with kubers learn from it which mods they need.
    Server(Server),
    /// Explains a crash that already happened.
    Explain(Explain),
    /// Opens the window that sets kubers up in other launchers.
    Setup,
    /// Starts a mod of kubers' own, in a new folder.
    New(New),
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
    /// Also writes what is told about a crash to this file.
    #[arg(long, hide = true)]
    pub(crate) report: Option<PathBuf>,
    /// The command the launcher would run the game with.
    #[arg(last = true, required = true)]
    pub(crate) command: Vec<OsString>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum Engine {
    Java,
    Rust,
}

#[derive(Debug, Args)]
pub(crate) struct Server {
    /// The server's folder.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
    /// The Minecraft version, for making a new server.
    #[arg(long)]
    pub(crate) minecraft: Option<String>,
    /// What runs the world of a new server: Minecraft's own server in Java, or
    /// kubers' own in Rust, which is not finished and takes only kubers' own mods.
    #[arg(long, value_enum, requires = "minecraft", default_value = "java")]
    pub(crate) engine: Engine,
    #[command(flatten)]
    pub(crate) language: LanguageChoice,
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
pub(crate) struct New {
    /// The folder to make. Its name becomes the mod's id, such as `big_lamps`.
    pub(crate) path: PathBuf,
    /// The mod to start from, which works as it is.
    #[arg(long, default_value = Starter::ALL[0].name(), value_parser = starters())]
    pub(crate) from: &'static Starter,
    /// The folder of `kubers-mod`, the library that mods are written with, to
    /// use that instead of the one in kubers' repository.
    #[arg(long)]
    pub(crate) sdk: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub(crate) struct Build {
    /// The mod's folder, with its `Cargo.toml`.
    #[arg(default_value = ".")]
    pub(crate) path: PathBuf,
}

#[derive(Debug, Args)]
pub(crate) struct Dev {
    /// The mod's folder, with its `Cargo.toml`.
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
            None => system_language(),
        }
    }
}

pub(crate) fn system_language() -> Language {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|name| env::var(name).ok().filter(|value| !value.is_empty()))
        // Windows and macOS tell it in ways of their own.
        .or_else(sys_locale::get_locale)
        .map_or(Language::English, |locale| Language::from_locale(&locale))
}

fn starters() -> impl TypedValueParser<Value = &'static Starter> {
    let all = Starter::ALL;
    let values = all
        .iter()
        .map(|starter| PossibleValue::new(starter.name()).help(starter.about()));
    PossibleValuesParser::new(values).try_map(|name| {
        let starter = all.iter().find(|starter| starter.name() == name);
        starter.ok_or("there is no such mod")
    })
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
