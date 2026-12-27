//! The mod as the program that the game runs, and that `kubers build` asks what
//! there is in it. The other half is `Running.java` in `kubers-krs`.

use std::cell::RefCell;

use crate::{ModSettings, Registry, dispatch, host, state};

/// Which form the calls between a mod and the game have. It stays when things
/// are only added: mods pass over what happens that they do not know of.
pub const REVISION: i32 = 3;

thread_local! {
    /// Where the game and the mod hand each other bytes.
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes the buffer so long, and gives where it is.
#[must_use]
pub fn buffer(length: i32) -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| {
        buffer.resize(usize::try_from(length).unwrap_or_default(), 0);
        buffer.as_mut_ptr()
    })
}

/// Leaves bytes for the game, giving how many.
fn fill_buffer(bytes: Vec<u8>) -> i32 {
    let length = i32::try_from(bytes.len()).expect("more to save than fits in memory");
    BUFFER.set(bytes);
    length
}

/// Leaves what the mod adds, as JSON.
#[must_use]
pub fn describe(about: ModSettings, start: fn(&mut Registry)) -> i32 {
    report_panics();
    let game = dispatch::register(start);
    fill_buffer(game.describe(about).to_string().into_bytes())
}

/// Has the mod be ready, with nothing remembered.
pub fn start(start: fn(&mut Registry)) {
    report_panics();
    state::clear();
    dispatch::register(start);
}

/// Leaves what is to be kept.
#[must_use]
pub fn save() -> i32 {
    fill_buffer(state::save())
}

/// Takes back what [`save`] left, maybe that of an older version of the mod.
pub fn load() {
    state::load(&BUFFER.take());
}

/// Has the mod know what happened, which the game left in the buffer.
#[must_use]
pub fn tell(kind: i32) -> i32 {
    dispatch::tell(kind, &BUFFER.take()).into()
}

/// Has the game know why the mod panics, and where.
fn report_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let reason = panic.payload_as_str().unwrap_or("panic");
        let text = match panic.location() {
            Some(place) => format!("{reason} ({}:{})", place.file(), place.line()),
            None => reason.to_owned(),
        };
        host::panicked(&text);
    }));
}
