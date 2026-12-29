//! Both sides, over real connections.

#![expect(clippy::unwrap_used, reason = "a test fails by panicking")]

use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::thread;

use kubers_protocol::{
    About, Connection, FileName, Files, ModFile, Origin, ProtocolError, answer, is_kubers,
};

const LAMPS: &[u8] = b"lamps";
const LAMPS_SHA1: &str = "8549c4ffd7a131587247b996bf4390439e83ebec";

struct Offered {
    sent: &'static [u8],
}

fn lamps() -> ModFile {
    ModFile {
        name: FileName::new("lamps.krs").unwrap(),
        sha1: LAMPS_SHA1.into(),
        size: LAMPS.len() as u64,
        origin: Origin::Server,
    }
}

fn about() -> About {
    About {
        name: "Ana's".into(),
        minecraft: "26.1.2".into(),
        mods: vec![lamps()],
    }
}

impl Files for Offered {
    fn about(&self) -> About {
        about()
    }

    fn open(&self, sha1: &str) -> io::Result<Option<(u64, Box<dyn Read + '_>)>> {
        let file: Box<dyn Read> = Box::new(self.sent);
        Ok((sha1 == LAMPS_SHA1).then_some((LAMPS.len() as u64, file)))
    }
}

/// Lets one caller in and gives what became of it.
fn serve<T: Send + 'static>(
    with: impl FnOnce(TcpStream) -> T + Send + 'static,
) -> (SocketAddr, thread::JoinHandle<T>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let served = thread::spawn(move || with(listener.accept().unwrap().0));
    (address, served)
}

fn serve_files(sent: &'static [u8]) -> (SocketAddr, thread::JoinHandle<()>) {
    serve(move |stream| {
        assert!(is_kubers(&stream).unwrap());
        answer(stream, &Offered { sent }).unwrap();
    })
}

#[test]
fn players_learn_what_a_server_runs_and_get_its_files() {
    let (address, served) = serve_files(LAMPS);
    let mut connection = Connection::open(address).unwrap();
    assert_eq!(connection.about().unwrap(), about());

    let mut file = Vec::new();
    connection.file(&lamps(), &mut file).unwrap();
    assert_eq!(file, LAMPS);

    let other = ModFile {
        sha1: "../secret".into(),
        ..lamps()
    };
    let missing = connection.file(&other, &mut Vec::new());
    assert!(matches!(missing, Err(ProtocolError::Missing)));
    // A file that is not there is no reason to start over.
    assert_eq!(connection.about().unwrap(), about());
    drop(connection);
    served.join().unwrap();
}

#[test]
fn a_file_that_was_changed_is_refused() {
    let (address, _served) = serve_files(b"lambs");
    let mut connection = Connection::open(address).unwrap();
    let changed = connection.file(&lamps(), &mut Vec::new());
    assert!(matches!(changed, Err(ProtocolError::Damaged)));
}

#[test]
fn a_game_is_told_apart_and_loses_nothing() {
    // The start of a handshake whose length is the letter K.
    let handshake = b"K\0\xff\x05";
    let (address, served) = serve(|mut stream| {
        assert!(!is_kubers(&stream).unwrap());
        let mut all = Vec::new();
        stream.read_to_end(&mut all).unwrap();
        all
    });
    let mut game = TcpStream::connect(address).unwrap();
    game.write_all(&handshake[..1]).unwrap();
    game.write_all(&handshake[1..]).unwrap();
    drop(game);
    assert_eq!(served.join().unwrap(), handshake);
}

#[test]
fn a_server_without_kubers_is_named_as_such() {
    let (address, _served) = serve(|mut stream| {
        // Read before hanging up, as Minecraft does.
        let _ = stream.read(&mut [0; 8]);
    });
    let opened = Connection::open(address);
    assert!(matches!(opened, Err(ProtocolError::NotKubers)));
}

#[test]
fn another_revision_is_told_on_both_sides() {
    let (address, _served) = serve(|mut stream| stream.write_all(b"KUBERS\0\x09").unwrap());
    let opened = Connection::open(address);
    assert!(matches!(opened, Err(ProtocolError::Revision(9))));

    let (address, _served) = serve_files(LAMPS);
    let mut newer = TcpStream::connect(address).unwrap();
    newer.write_all(b"KUBERS\0\x09").unwrap();
    let mut greeting = [0; 8];
    newer.read_exact(&mut greeting).unwrap();
    assert_eq!(&greeting, b"KUBERS\0\x01");
}

#[test]
fn newer_questions_are_answered_and_endless_ones_are_not() {
    let (address, served) = serve(|stream| answer(stream, &Offered { sent: LAMPS }));
    let mut newer = TcpStream::connect(address).unwrap();
    newer.write_all(b"KUBERS\0\x01").unwrap();
    let question = br#"{"ask":"weather","where":"here"}"#;
    newer.write_all(&[0, 0, 0, 32]).unwrap();
    newer.write_all(question).unwrap();
    let mut answered = [0; 8 + 4 + 20];
    newer.read_exact(&mut answered).unwrap();
    assert_eq!(&answered[12..], br#"{"answer":"unknown"}"#);

    newer.write_all(&u32::MAX.to_be_bytes()).unwrap();
    let ended = served.join().unwrap();
    assert!(matches!(ended, Err(ProtocolError::TooLarge)));
}
