//! What mods for kubers are written with.
//!
//! ```
//! use kubers_mod::{BlockUse, Mod, register, say};
//!
//! struct Counter {
//!     clicks: u32,
//! }
//!
//! impl Mod for Counter {
//!     fn start() -> Self {
//!         Self { clicks: 0 }
//!     }
//!
//!     fn block_used(&mut self, _: BlockUse) -> bool {
//!         self.clicks += 1;
//!         say(&format!("{} clicks", self.clicks));
//!         true
//!     }
//! }
//!
//! register!(Counter);
//! ```
//!
//! Which blocks there are is told in the mod's `mod.toml`. `kubers build`
//! makes the mod.

mod game;

use std::cell::RefCell;

pub use game::{SetBlockError, log, say};

/// A mod: what it remembers, and what it does.
///
/// There is one for each world that is opened, and another whenever a new
/// version takes over or the last one panicked. What goes from one to the next
/// is only what [`save`](Mod::save) gives.
pub trait Mod {
    /// Makes the mod. There is no world yet.
    fn start() -> Self;

    /// Gives what is to be kept: with the world, and for a new version of the
    /// mod. Nothing, unless the mod says otherwise.
    fn save(&self) -> Vec<u8> {
        Vec::new()
    }

    /// Takes back what [`save`](Mod::save) gave, maybe that of an older version.
    /// Comes right after [`start`](Mod::start), if there is anything.
    ///
    /// A panic here keeps what was saved from being written over.
    fn load(&mut self, saved: &[u8]) {
        let _ = saved;
    }

    /// A player used one of the mod's blocks, with a right click. Gives
    /// whether that did anything; if not, the player uses what they hold.
    fn block_used(&mut self, used: BlockUse) -> bool {
        let _ = used;
        false
    }
}

/// A player using a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockUse {
    /// Where the block is.
    pub place: Place,
}

/// A place in the world that the player is in, a block in size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    /// How far east.
    pub x: i32,
    /// How high.
    pub y: i32,
    /// How far south.
    pub z: i32,
}

impl Place {
    /// The place so many blocks further east, up and south.
    #[must_use]
    pub fn offset(self, x: i32, y: i32, z: i32) -> Self {
        Self {
            x: self.x.wrapping_add(x),
            y: self.y.wrapping_add(y),
            z: self.z.wrapping_add(z),
        }
    }

    /// The name of the block here, such as `minecraft:stone`, or `None` when
    /// the place is not in the world or not loaded.
    #[must_use]
    pub fn block(self) -> Option<String> {
        game::block_at(self)
    }

    /// Puts a block here, in place of what there is.
    ///
    /// # Errors
    ///
    /// Fails when there is no such block, or the place is out of reach.
    pub fn set_block(self, block: &str) -> Result<(), SetBlockError> {
        game::set_block(self, block)
    }
}

/// Makes a type the mod that the game runs. Goes in the crate's root, once.
#[macro_export]
macro_rules! register {
    ($mod:ty) => {
        ::std::thread_local! {
            static KUBERS_MOD: ::std::cell::RefCell<::std::option::Option<$mod>> =
                const { ::std::cell::RefCell::new(::std::option::Option::None) };
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_revision() -> i32 {
            $crate::REVISION
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_start() {
            $crate::report_panics();
            let made = <$mod as $crate::Mod>::start();
            KUBERS_MOD.set(::std::option::Option::Some(made));
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_buffer(length: i32) -> *mut u8 {
            $crate::buffer(length)
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_save() -> i32 {
            KUBERS_MOD.with_borrow(|made| {
                $crate::fill_buffer(made.as_ref().map($crate::Mod::save).unwrap_or_default())
            })
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_load() {
            KUBERS_MOD.with_borrow_mut(|made| {
                if let ::std::option::Option::Some(made) = made {
                    $crate::Mod::load(made, &$crate::take_buffer());
                }
            });
        }

        #[unsafe(no_mangle)]
        extern "C" fn kubers_use_block(x: i32, y: i32, z: i32) -> i32 {
            let used = $crate::BlockUse {
                place: $crate::Place { x, y, z },
            };
            KUBERS_MOD.with_borrow_mut(|made| {
                made.as_mut()
                    .is_some_and(|made| $crate::Mod::block_used(made, used))
                    .into()
            })
        }
    };
}

/// Which form the calls between a mod and the game have. The other half is
/// `Running.java` in `kubers-krs`.
#[doc(hidden)]
pub const REVISION: i32 = 2;

thread_local! {
    /// Where the game and the mod hand each other bytes.
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Makes the buffer so long, and gives where it is.
#[doc(hidden)]
#[must_use]
pub fn buffer(length: i32) -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| {
        buffer.resize(usize::try_from(length).unwrap_or_default(), 0);
        buffer.as_mut_ptr()
    })
}

/// Leaves bytes for the game, giving how many.
///
/// # Panics
///
/// Panics when they are more than any mod can have in memory.
#[doc(hidden)]
#[must_use]
pub fn fill_buffer(bytes: Vec<u8>) -> i32 {
    let length = i32::try_from(bytes.len()).expect("more to save than fits in memory");
    BUFFER.set(bytes);
    length
}

/// Takes the bytes that the game left.
#[doc(hidden)]
#[must_use]
pub fn take_buffer() -> Vec<u8> {
    BUFFER.take()
}

/// Has the game know why the mod panics, and where.
#[doc(hidden)]
pub fn report_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let reason = panic.payload_as_str().unwrap_or("panic");
        let text = match panic.location() {
            Some(place) => format!("{reason} ({}:{})", place.file(), place.line()),
            None => reason.to_owned(),
        };
        game::panicked(&text);
    }));
}
