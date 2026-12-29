//! A mod made for kubers, as whoever runs its program has to know it.

use std::collections::BTreeMap;

/// What a mod adds, and the program that says what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsMod {
    /// What its names begin with.
    pub id: String,
    /// What players call it.
    pub name: String,
    /// Its blocks, in the order of their names.
    pub blocks: Vec<KrsBlock>,
    /// Its items besides those of its blocks, in the order of their names.
    pub items: Vec<KrsItem>,
    /// What players can write after a slash.
    pub commands: Vec<KrsCommand>,
    /// What blocks leave when they break, for each its table as the game has them.
    /// Those of others are there too, if the mod changes them.
    pub loot: BTreeMap<String, String>,
    /// What it wants to be asked before it happens.
    pub asks: Vec<KrsQuestion>,
    /// The program, in WebAssembly.
    pub program: Vec<u8>,
}

/// Something that a mod may have a say in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KrsQuestion {
    /// Whether a player may break a block.
    Break,
    /// Whether a player may place one.
    Place,
    /// Whether a player may use one.
    Use,
    /// How much something hurts.
    Hurt,
    /// Whether a creature may come by itself.
    Spawn,
    /// What becomes of what a player says.
    Chat,
}

/// A block of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsBlock {
    /// Its name, without that of the mod.
    pub id: String,
    /// Whether it has a front, which turns to who places it.
    pub has_front: bool,
    /// How else it can look, besides `plain`.
    pub looks: Vec<String>,
}

/// An item of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsItem {
    /// Its name, without that of the mod.
    pub id: String,
    /// How many fit in one slot.
    pub stack: u8,
    /// Whether the mod does something when a player uses it.
    pub is_usable: bool,
    /// Whether it can be eaten.
    pub is_food: bool,
}

/// A command of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsCommand {
    /// What comes after the slash.
    pub id: String,
    /// Whether only operators may use it.
    pub is_for_operators: bool,
}
