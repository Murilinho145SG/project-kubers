//! The vocabulary kubers' features share: mods, the game they run in and
//! what is wrong with them. No I/O and no logic of any one feature.

mod crash;
mod diagnosis;
mod environment;
mod krs;
mod language;
mod mods;
mod player;
mod search;

pub use crash::{ClassHolders, Crash, Culprit, Finding, Holder};
pub use diagnosis::{Demand, Diagnosis, ModRef, Platform, Problem, Remedy, Warning};
pub use environment::{Environment, Guest, Help, Loader, Side, Site, Waiver};
pub use krs::{
    KrsBlock, KrsBlow, KrsCommand, KrsEnergy, KrsFluid, KrsItem, KrsMob, KrsMod, KrsQuestion,
    KrsScreen, KrsSlots, KrsStorage, KrsTank, KrsUse,
};
pub use language::Language;
pub use mods::{
    Dependency, DependencyKind, ForeignJar, Mod, ModFolder, ModId, Source, UnreadableJar,
};
pub use player::{is_player_name, offline_uuid};
pub use search::{Kind, Order, Query, Topic};
