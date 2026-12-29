//! Running a dedicated server: getting the game, loading its mods, and
//! standing in front of it.

use std::env;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};
use std::process::ExitCode;

use anyhow::Context;
use kubers_core::Side;
use kubers_minecraft::{Minecraft, Step};
use kubers_net::{Net, Progress};
use kubers_server::{Door, Engine, Server, ServerError};

use crate::game::Game;
use crate::{arguments, engine};

/// Runs the server in a folder, which is made when a version of Minecraft is
/// given and there is none yet.
pub(crate) fn run(run: &arguments::Server) -> anyhow::Result<ExitCode> {
    let server = match (Server::open(&run.path), &run.minecraft) {
        (Err(ServerError::NoServer(_)), Some(minecraft)) => {
            let engine = match run.engine {
                arguments::Engine::Java => Engine::Java,
                arguments::Engine::Rust => Engine::Rust,
            };
            Server::create(&run.path, minecraft, engine)?
        }
        (Err(error @ ServerError::NoServer(_)), None) => {
            return Err(error).context("to make one, say which Minecraft: --minecraft 26.1.2");
        }
        (server, _) => server?,
    };
    let settings = &server.settings;
    if let Some(asked) = run
        .minecraft
        .as_ref()
        .filter(|asked| **asked != settings.minecraft)
    {
        // Worlds do not go back to older versions, so this is not done in passing.
        anyhow::bail!(
            "this server is of Minecraft {}, not {asked}; to change it, edit kubers.json",
            settings.minecraft
        );
    }

    if !server.is_agreed()? {
        note(&format!(
            "to run a server you have to agree to Minecraft's terms: \
             https://aka.ms/MinecraftEULA. If you do, write eula=true in {}",
            server.folder().join("eula.txt").display()
        ));
        return Ok(ExitCode::FAILURE);
    }

    let data = kubers_files::data_folder().context("cannot tell where to keep the game")?;
    let minecraft = Minecraft::new(data.join("kubers"), Net::default());
    let step = |step| {
        note(match step {
            Step::Looking => "looking for the game",
            Step::Java => "getting Java",
            Step::Game | Step::Assets => "getting the server",
        });
    };
    if server.settings.engine == Engine::Rust {
        let data = minecraft.prepare_data(&settings.minecraft, &Progress::default(), step)?;
        return engine::run(&server, data);
    }
    let start = minecraft.prepare_server(&settings.minecraft, &Progress::default(), step)?;

    server.close_in()?;
    let port = free_port()?;
    let command = start.command(settings.memory, port);
    env::set_current_dir(server.folder())
        .with_context(|| format!("cannot enter {}", server.folder().display()))?;
    let door = Door::open(&server, SocketAddr::from((Ipv4Addr::LOCALHOST, port)))?;
    note(&format!("players come in at {}", door.address()));
    if server.asks_mojang()? {
        note(
            "only players with a Microsoft account can enter. To let in those without one, \
             set online-mode=false in server.properties. Anyone can then use any name, \
             so turn on the white-list too, or keep the server among friends",
        );
    }
    Game {
        side: Side::Server,
        language: run.language.get(),
        speeds_up: false,
        report: None,
    }
    .run(&command)
}

pub(crate) fn note(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "kubers: {text}");
}

/// One that nothing else on this computer listens at.
fn free_port() -> anyhow::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).context("no port is free")?;
    Ok(listener.local_addr()?.port())
}
