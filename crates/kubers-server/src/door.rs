use std::io;
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::mods::Offer;
use crate::{Server, ServerError};

/// How many may be inside at once, so that nobody uses up the computer by
/// calling over and over.
const MOST: usize = 1024;

/// Where players come in. It stays open until kubers ends.
#[derive(Debug)]
pub struct Door {
    address: SocketAddr,
}

impl Door {
    /// Opens the door of a server whose game listens at `game`. Until the game
    /// does, its players are turned away.
    ///
    /// # Errors
    ///
    /// Fails when the mods cannot be read, or something else has the address.
    pub fn open(server: &Server, game: SocketAddr) -> Result<Self, ServerError> {
        let offer = Arc::new(Offer::of(server)?);
        let address = server.settings.address;
        let failed = |source| ServerError::Listen { address, source };
        let listener = TcpListener::bind(address).map_err(failed)?;
        let address = listener.local_addr().map_err(failed)?;
        thread::spawn(move || {
            loop {
                match listener.accept() {
                    // Each one inside has the offer too.
                    Ok((caller, _)) if Arc::strong_count(&offer) <= MOST => {
                        let offer = Arc::clone(&offer);
                        // What goes wrong with one caller is of no concern to
                        // others, and anyone can make it go wrong.
                        thread::spawn(move || drop(let_in(caller, game, &offer)));
                    }
                    Ok(_) => {}
                    // Such as when too many files are open.
                    Err(_) => thread::sleep(Duration::from_millis(100)),
                }
            }
        });
        Ok(Self { address })
    }

    /// Where players come in.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

fn let_in(caller: TcpStream, game: SocketAddr, offer: &Offer) -> io::Result<()> {
    if kubers_protocol::is_kubers(&caller)? {
        return kubers_protocol::answer(caller, offer).map_err(io::Error::other);
    }
    let game = TcpStream::connect(game)?;
    // The game sends many small packets, none of which may wait for the next.
    caller.set_nodelay(true)?;
    game.set_nodelay(true)?;
    let (from_caller, to_game) = (caller.try_clone()?, game.try_clone()?);
    thread::scope(|both| {
        both.spawn(|| pass_on(&from_caller, &to_game));
        pass_on(&game, &caller);
    });
    Ok(())
}

fn pass_on(mut from: &TcpStream, mut to: &TcpStream) {
    let passed = io::copy(&mut from, &mut to);
    // The last words of one that hangs up still arrive.
    let _ = to.shutdown(Shutdown::Write);
    if passed.is_err() {
        let _ = from.shutdown(Shutdown::Both);
        let _ = to.shutdown(Shutdown::Both);
    }
}
