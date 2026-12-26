use kubers_version::{Placement, VersionRange};

use crate::{ForeignJar, Loader, ModId, Source, UnreadableJar};

/// A mod, reduced to what it takes to point a player at it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModRef {
    /// Its identifier.
    pub id: ModId,
    /// The name players know it by.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Where it was found.
    pub source: Source,
}

/// A mod asking for certain versions of something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demand {
    /// The mod asking.
    pub by: ModRef,
    /// The versions it accepts.
    pub range: VersionRange,
}

/// The parts of the game itself a mod can depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    /// Minecraft.
    Minecraft,
    /// The mod loader.
    Loader(Loader),
}

/// How to settle a mod that is missing or in a version others refuse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Remedy {
    /// Installing one of these versions pleases every mod.
    Install(VersionRange),
    /// The mods ask for versions that exclude one another.
    NoneFits,
}

/// Something that keeps the game from starting. Each stands for one root
/// cause, however many mods it takes down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Mods need one that is not there.
    Missing {
        /// The one they need.
        id: ModId,
        /// The mods that need it, never empty.
        demands: Vec<Demand>,
        /// What to do about it.
        remedy: Remedy,
        /// How many further mods stop because those do.
        blocked: usize,
    },
    /// A mod is there, in a version others refuse.
    WrongVersion {
        /// The mod in question.
        installed: ModRef,
        /// Where its version sits relative to what is asked.
        placement: Placement,
        /// Every mod that refuses it, never empty; when no version fits,
        /// also the ones it would have to keep pleasing.
        demands: Vec<Demand>,
        /// What to do about it.
        remedy: Remedy,
        /// How many further mods stop because those do.
        blocked: usize,
    },
    /// Mods made for another version of the game or loader.
    WrongPlatform {
        /// The part of the game.
        platform: Platform,
        /// The version installed.
        installed: String,
        /// The mods that refuse it, never empty.
        demands: Vec<Demand>,
        /// How many further mods stop because those do.
        blocked: usize,
    },
    /// Two mods that cannot run together.
    Incompatible {
        /// The mod that says so.
        by: ModRef,
        /// The one it refuses.
        with: ModRef,
        /// Why, in its author's words.
        reason: Option<String>,
    },
    /// A jar for another loader.
    ForeignLoader {
        /// The jar.
        jar: ForeignJar,
        /// The loader installed.
        installed: Loader,
        /// The mods left without what the jar would have brought.
        needed_by: Vec<ModRef>,
        /// How many further mods stop because those do.
        blocked: usize,
    },
    /// A jar that is damaged.
    Unreadable(UnreadableJar),
}

/// Something worth knowing that does not keep the game from starting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// The same mod is in the folder more than once.
    Duplicate {
        /// The one that loads: the newest.
        used: ModRef,
        /// The files that do nothing.
        ignored: Vec<String>,
    },
    /// A mod advises against another one present.
    Discouraged {
        /// The mod that says so.
        by: ModRef,
        /// The one it advises against.
        with: ModRef,
    },
    /// A jar in the mods folder that is not a mod.
    NotAMod {
        /// The jar's file name.
        file: String,
    },
}

/// What checking a set of mods found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diagnosis {
    /// How many mods were checked, bundled ones included.
    pub checked: usize,
    /// What keeps the game from starting, the most damaging first.
    pub problems: Vec<Problem>,
    /// What is worth knowing besides.
    pub warnings: Vec<Warning>,
}
