//! Running a server without Java, and hearing what its owner says to it.

use std::io::{self, BufRead};
use std::net::{Ipv4Addr, SocketAddr};
use std::process::ExitCode;
use std::sync::mpsc;
use std::{fs, thread};

use anyhow::Context;
use kubers_engine::{Catalog, Engine, Settings, Sources};
use kubers_minecraft::GameData;
use kubers_server::{Door, Server};

use crate::server::note;

const MOST_PLAYERS: usize = 500;
const VIEW_DISTANCE: i32 = 10;

/// Runs a server until its owner stops it.
pub(crate) fn run(server: &Server, data: GameData) -> anyhow::Result<ExitCode> {
    let folder = server.mods();
    let mods = kubers_krs::find(&folder).context("cannot read the mods")?;
    let mods = kubers_krs::for_engine(&mods)?;
    let others = fs::read_dir(&folder).context("cannot read the mods")?;
    for other in others {
        let other = other.context("cannot read the mods")?.path();
        if other
            .extension()
            .is_some_and(|kind| kind.eq_ignore_ascii_case("jar"))
        {
            // Without it, what is its own would be missing from the world.
            anyhow::bail!(
                "{} is a mod in Java, which the engine in Rust cannot run; for it, make a server \
                 with --engine java",
                other.file_name().unwrap_or_default().display()
            );
        }
    }
    let GameData { reports, jar } = data;
    let catalog = Catalog::read(&Sources { reports, jar }, &mods)?;
    let settings = Settings {
        name: server.settings.name.clone(),
        // The door stands in front of it.
        address: SocketAddr::from((Ipv4Addr::LOCALHOST, 0)),
        world: server.world(),
        operators: server.operators(),
        operator_level: server.operator_level()?,
        mods,
        most_players: MOST_PLAYERS,
        view_distance: VIEW_DISTANCE,
        note,
    };
    let engine = Engine::open(catalog, settings)?;
    let door = Door::open(server, engine.address())?;
    note(&format!("players come in at {}", door.address()));
    note(
        "this engine is new: anyone can come in under any name. To let friends in, change the \
         address in kubers.json",
    );
    let (say, said) = mpsc::channel();
    let end = say.clone();
    engine
        .when_asked_to_end(move || drop(end.send("stop".to_owned())))
        .context("cannot tell when to end")?;
    // Where nobody can type, as when a service runs it, only the system ends it.
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if say.send(line).is_err() {
                break;
            }
        }
    });
    for line in said {
        match line.trim() {
            "stop" => break,
            "save" => match engine.save() {
                Ok(()) => note("the world is saved"),
                Err(error) => note(&error.to_string()),
            },
            "list" => {
                let players = engine.players();
                note(&format!("{} play: {}", players.len(), players.join(", ")));
            }
            "load" => {
                let load = engine.load();
                note(&format!(
                    "{} players, {} columns, the slowest tick was {:.1} ms late",
                    load.players,
                    load.columns,
                    load.slowest_tick.as_secs_f64() * 1000.0
                ));
            }
            "" => {}
            "help" => note(
                "there is stop, save, list and load, and commands of the game such as op, give, tp \
                 and time",
            ),
            line => engine.command(line),
        }
    }
    engine.close()?;
    note("the world is saved");
    Ok(ExitCode::SUCCESS)
}
