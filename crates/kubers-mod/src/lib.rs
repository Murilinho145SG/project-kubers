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

pub use game::{SetBlockError, log, say};

/// A mod: what it remembers, and what it does.
///
/// All that it remembers is gone when the game closes, or after a panic.
pub trait Mod {
    /// Makes the mod, when the game opens. There is no world yet.
    fn start() -> Self;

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
/// `Program.java` in `kubers-krs`.
#[doc(hidden)]
pub const REVISION: i32 = 1;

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
