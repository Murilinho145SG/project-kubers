//! The mod as the program that the game runs. The other half is `Running.java`
//! in `kubers-krs`.

use std::cell::RefCell;

use crate::{Mod, event, host};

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
        extern "C" fn kubers_tell(kind: i32) -> i32 {
            KUBERS_MOD.with_borrow_mut(|made| {
                made.as_mut()
                    .is_some_and(|made| $crate::tell(made, kind))
                    .into()
            })
        }
    };
}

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
///
/// # Panics
///
/// Panics when they are more than any mod can have in memory.
#[must_use]
pub fn fill_buffer(bytes: Vec<u8>) -> i32 {
    let length = i32::try_from(bytes.len()).expect("more to save than fits in memory");
    BUFFER.set(bytes);
    length
}

/// Takes the bytes that the game left.
#[must_use]
pub fn take_buffer() -> Vec<u8> {
    BUFFER.take()
}

/// Has the mod know what happened, which the game left in the buffer.
pub fn tell(made: &mut impl Mod, kind: i32) -> bool {
    event::tell(made, kind, &take_buffer())
}

/// Has the game know why the mod panics, and where.
pub fn report_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let reason = panic.payload_as_str().unwrap_or("panic");
        let text = match panic.location() {
            Some(place) => format!("{reason} ({}:{})", place.file(), place.line()),
            None => reason.to_owned(),
        };
        host::panicked(&text);
    }));
}
