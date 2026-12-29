//! Comes in by the door of a server, as a kubers and as a game.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::thread;

use kubers_protocol::{Connection, Origin, ProtocolError};
use kubers_server::{Door, Engine, Server, ServerError};
use tempfile::TempDir;

fn server(folder: &TempDir) -> Server {
    let mut server = Server::create(folder.path(), "26.1.2", Engine::Java).unwrap();
    server.settings.address = SocketAddr::from(([127, 0, 0, 1], 0));
    server
}

fn nowhere() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap()
}

#[test]
fn a_kubers_learns_the_mods_and_gets_only_those_that_run_shut_in() {
    let folder = TempDir::new().unwrap();
    let server = server(&folder);
    fs::write(server.mods().join("lamps.krs"), "lamps").unwrap();
    fs::write(server.mods().join("big.jar"), "java").unwrap();
    fs::write(server.mods().join("off.jar.disabled"), "x").unwrap();
    // The game need not be there for that.
    let door = Door::open(&server, nowhere()).unwrap();

    let mut connection = Connection::open(door.address()).unwrap();
    let about = connection.about().unwrap();
    assert_eq!(about.minecraft, "26.1.2");
    let mods: Vec<_> = about
        .mods
        .iter()
        .map(|each| (each.name.as_str(), each.origin))
        .collect();
    assert_eq!(
        mods,
        [("big.jar", Origin::Site), ("lamps.krs", Origin::Server)]
    );
    let refused = connection.file(&about.mods[0], &mut Vec::new());
    assert!(matches!(refused, Err(ProtocolError::Missing)));
    let mut file = Vec::new();
    connection.file(&about.mods[1], &mut file).unwrap();
    assert_eq!(file, b"lamps");
}

#[test]
fn a_game_is_passed_on_until_either_side_leaves() {
    let folder = TempDir::new().unwrap();
    let game = TcpListener::bind("127.0.0.1:0").unwrap();
    let door = Door::open(&server(&folder), game.local_addr().unwrap()).unwrap();
    let heard = thread::spawn(move || {
        let (mut player, _) = game.accept().unwrap();
        let mut said = Vec::new();
        player.read_to_end(&mut said).unwrap();
        // After the player has said all, there is still something to answer.
        player.write_all(b"bye").unwrap();
        said
    });
    let mut player = TcpStream::connect(door.address()).unwrap();
    let said = vec![7; 300_000];
    player.write_all(&said).unwrap();
    player.shutdown(Shutdown::Write).unwrap();
    let mut answer = String::new();
    player.read_to_string(&mut answer).unwrap();
    assert_eq!(answer, "bye");
    assert_eq!(heard.join().unwrap(), said);
}

#[test]
fn servers_are_kept_in_their_folder() {
    let folder = TempDir::new().unwrap();
    let missing = Server::open(folder.path());
    assert!(matches!(missing, Err(ServerError::NoServer(_))));
    let made = Server::create(folder.path(), "26.1.2", Engine::Java).unwrap();
    let opened = Server::open(folder.path()).unwrap();
    assert_eq!(opened.settings, made.settings);
    let again = Server::create(folder.path(), "26.2", Engine::Java);
    assert!(matches!(again, Err(ServerError::Taken(_))));

    // Asking is not agreeing.
    assert!(!opened.is_agreed().unwrap());
    assert!(!opened.is_agreed().unwrap());
    fs::write(folder.path().join("eula.txt"), "#x\neula=TRUE\n").unwrap();
    assert!(opened.is_agreed().unwrap());

    assert!(opened.asks_mojang().unwrap());
    let properties = folder.path().join("server.properties");
    fs::write(&properties, "online-mode=false\nserver-ip=0.0.0.0\n").unwrap();
    opened.close_in().unwrap();
    assert!(!opened.asks_mojang().unwrap());
    let text = fs::read_to_string(properties).unwrap();
    assert_eq!(text, "online-mode=false\nserver-ip=127.0.0.1\n");
}
