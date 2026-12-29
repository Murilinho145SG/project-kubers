use std::collections::HashMap;
use std::path::PathBuf;

use crate::{ModId, ModRef, Platform, Source};

/// The mod that holds a class, or that should.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    /// The mod.
    pub holder: ModRef,
    /// Whether the class itself is there, rather than only its neighbours:
    /// then the mod is there in a version without the class.
    pub has_class: bool,
}

/// Who holds each class a crash names, by the class's name with dots.
/// Classes no mod knows anything about are absent.
pub type ClassHolders = HashMap<String, Holder>;

/// A mod a crash points at. Less may be known of it than of a [`ModRef`]:
/// it may be gone from the folder by the time the crash is looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Culprit {
    /// Its identifier.
    pub id: ModId,
    /// The name players know it by.
    pub name: String,
    /// Where it is, when it still is.
    pub source: Option<Source>,
}

impl From<&ModRef> for Culprit {
    fn from(found: &ModRef) -> Self {
        Self {
            id: found.id.clone(),
            name: found.name.clone(),
            source: Some(found.source.clone()),
        }
    }
}

/// One reason the game stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// The launcher did not download all of the game's own files.
    IncompleteGame {
        /// The files that are not there, never empty.
        missing: Vec<PathBuf>,
    },
    /// Mods use a library that is not installed, without declaring it.
    MissingLibrary {
        /// The library's name when it is a well-known one, otherwise the
        /// package its classes are in.
        library: String,
        /// Whether the name is one to search for.
        is_known: bool,
        /// The mods that use it, never empty.
        used_by: Vec<Culprit>,
    },
    /// Mods made for another version of the game or loader.
    OtherPlatformVersion {
        /// The part of the game that is not as they expect.
        platform: Platform,
        /// The mods, never empty.
        mods: Vec<Culprit>,
    },
    /// Mods use what only a player's game has, on a server.
    ClientOnly {
        /// The mods, never empty.
        mods: Vec<Culprit>,
    },
    /// Mods made for another version of a mod that is installed.
    OtherModVersion {
        /// The mod that is not as they expect.
        with: Culprit,
        /// The mods, never empty.
        mods: Vec<Culprit>,
    },
    /// A mod needs a newer version of something, or it is not there.
    TooOldOrMissing {
        /// What it needs.
        id: ModId,
        /// The oldest version that will do.
        at_least: String,
        /// The version installed, if it is.
        installed: Option<String>,
        /// The mod that needs it.
        needed_by: Culprit,
    },
    /// The loader says a mod could not load.
    FailedToLoad {
        /// The mod.
        by: Culprit,
        /// What the loader says about it.
        message: String,
    },
    /// A mod could not change the game's code the way it wanted.
    FailedMixin {
        /// The mod.
        by: Culprit,
    },
    /// The error happened while mods' code was running.
    Suspect {
        /// The mod most likely at fault.
        main: Culprit,
        /// Where the error surfaced, when that is another mod, which the
        /// suspect was using.
        surfaced_in: Option<Culprit>,
    },
    /// The error happened in the game's code, which mods had changed.
    ChangedGameCode {
        /// The mods that changed it, never empty.
        by: Vec<Culprit>,
    },
    /// Something of a mod's in the world broke the game.
    BrokenThing {
        /// The mod's name for it, such as `create:deployer`.
        thing: String,
        /// The mod it comes from.
        by: Culprit,
    },
    /// The memory given to the game ran out.
    OutOfMemory {
        /// How much it was given, in mebibytes.
        limit: Option<u64>,
    },
    /// Something needs a newer Java.
    OldJava {
        /// The Java version needed.
        needed: u32,
    },
    /// The game crashed outside Java.
    Native {
        /// The system library at fault.
        library: String,
        /// Whether it belongs to the graphics driver.
        is_graphics: bool,
    },
    /// The computer had no memory left to give the game.
    NoSystemMemory,
    /// Something outside the game ended it by force.
    Killed,
}

/// Why the game stopped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Crash {
    /// What was found, empty when the cause could not be told.
    pub findings: Vec<Finding>,
    /// The error in the game's own words, for those who can use it.
    pub technical: Option<String>,
}
