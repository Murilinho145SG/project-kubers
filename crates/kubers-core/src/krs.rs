//! A mod made for kubers, as whoever runs its program has to know it.

use std::collections::BTreeMap;

/// What a mod adds, and the program that says what it does.
#[derive(Debug, Clone, PartialEq)]
pub struct KrsMod {
    /// What its names begin with.
    pub id: String,
    /// What players call it.
    pub name: String,
    /// Its blocks, in the order of their names.
    pub blocks: Vec<KrsBlock>,
    /// Its fluids, in the order of their names.
    pub fluids: Vec<KrsFluid>,
    /// Its creatures, in the order of their names.
    pub mobs: Vec<KrsMob>,
    /// Its screens that belong to no block, in the order of their names.
    pub screens: Vec<KrsScreen>,
    /// Its items besides those of its blocks, in the order of their names, and
    /// after them the buckets of its fluids and the eggs of its creatures.
    pub items: Vec<KrsItem>,
    /// What players can write after a slash.
    pub commands: Vec<KrsCommand>,
    /// What blocks leave when they break, for each its table as the game has them.
    /// Those of others are there too, if the mod changes them.
    pub loot: BTreeMap<String, String>,
    /// How well blocks of others stand explosions, where the mod changes that.
    pub resistances: BTreeMap<String, f32>,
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
#[derive(Debug, Clone, PartialEq)]
pub struct KrsBlock {
    /// Its name, without that of the mod.
    pub id: String,
    /// Whether it has a front, which turns to who places it.
    pub has_front: bool,
    /// How else it can look, besides `plain`.
    pub looks: Vec<String>,
    /// How well it stands explosions. Stone has 6.
    pub resistance: f32,
    /// What it holds and shows, if it is more than a block.
    pub storage: Option<KrsStorage>,
}

/// A fluid of a mod. The block that it is in the world has its name too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsFluid {
    /// Its name, without that of the mod.
    pub id: String,
    /// The item that has it, which is one of those of the mod.
    pub bucket: String,
    /// Whether it flows like lava, and not like water.
    pub is_thick: bool,
}

/// A kind of creature of a mod.
#[derive(Debug, Clone, PartialEq)]
pub struct KrsMob {
    /// Its name, without that of the mod.
    pub id: String,
    /// The item that brings one, which is one of those of the mod.
    pub egg: String,
    /// Whether it goes for players, and is no animal.
    pub is_monster: bool,
    /// How wide and how high it is, in blocks.
    pub room: [f32; 2],
    /// In half hearts, as is the damage.
    pub health: f32,
    /// What its blows do. Without any it never fights.
    pub damage: f32,
    /// How fast it walks, as the game counts it.
    pub speed: f32,
    /// The item that it follows and has young from, or a group of them after a
    /// `#`.
    pub food: Option<String>,
    /// The creature that it sounds like, by its whole name.
    pub sounds: String,
    /// What the animations of its body are called, in the order that games number
    /// them in.
    pub animations: Vec<String>,
    /// Whether the mod is told of each one once a second.
    pub thinks: bool,
    /// The table of what it leaves, as the game has them.
    pub loot: String,
}

/// What a blow with an item does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KrsBlow {
    /// In half hearts.
    pub damage: f32,
    /// How many of them there can be in a second at full strength.
    pub pace: f32,
}

/// What a block of a mod holds, and what players see of that.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KrsStorage {
    /// Where items go in it, in the order that the game numbers them in.
    pub slots: Vec<KrsSlots>,
    /// Where fluids go in it, in their order too.
    pub tanks: Vec<KrsTank>,
    /// Its energy, if it has any.
    pub energy: Option<KrsEnergy>,
    /// What players see when they open it, if they can.
    pub screen: Option<KrsScreen>,
}

/// Who may put something in and take it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KrsUse {
    /// Players and pipes do both.
    Storage,
    /// Pipes only put in.
    Input,
    /// Players and pipes only take out.
    Output,
    /// Pipes stay out.
    Private,
}

impl KrsUse {
    /// Whether players may put something in.
    #[must_use]
    pub fn lets_players_in(self) -> bool {
        self != Self::Output
    }

    /// Whether pipes and other mods may put something in.
    #[must_use]
    pub fn lets_pipes_in(self) -> bool {
        matches!(self, Self::Storage | Self::Input)
    }

    /// Whether they may take something out.
    #[must_use]
    pub fn lets_pipes_out(self) -> bool {
        matches!(self, Self::Storage | Self::Output)
    }
}

/// Slots of a block that are for the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsSlots {
    /// What the mod calls them.
    pub id: String,
    /// How many there are.
    pub count: u8,
    /// Who may do what with them.
    pub usage: KrsUse,
    /// The items that go in, and groups of them after a `#`, by their whole
    /// names. Nothing if all do.
    pub takes: Option<Vec<String>>,
}

/// What a fluid goes in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsTank {
    /// What the mod calls it.
    pub id: String,
    /// How much goes in, in thousandths of a bucket.
    pub holds: i32,
    /// Who may do what with it.
    pub usage: KrsUse,
    /// The fluids that go in, written like the items of [`KrsSlots`].
    pub takes: Option<Vec<String>>,
}

/// The energy of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KrsEnergy {
    /// How much goes in.
    pub holds: i32,
    /// How much others may bring at once.
    pub takes: i32,
    /// How much it gives to all around it in a tick.
    pub gives: i32,
}

/// A screen of a mod, as far as the server has to know it. The players' games
/// have the rest from the mod's file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsScreen {
    /// That of its block, or its own.
    pub id: String,
    /// Whether it shows what the player carries.
    pub shows_inventory: bool,
    /// What fills up on it, in the order that games are told of them.
    pub bars: Vec<String>,
    /// What can be pressed, by the numbers that games have for it.
    pub buttons: Vec<String>,
    /// What the mod writes on it, in the order that games are told of them.
    pub texts: Vec<String>,
}

/// An item of a mod.
#[derive(Debug, Clone, PartialEq)]
pub struct KrsItem {
    /// Its name, without that of the mod.
    pub id: String,
    /// How many fit in one slot.
    pub stack: u8,
    /// Whether the mod does something when a player uses it.
    pub is_usable: bool,
    /// Whether it can be eaten.
    pub is_food: bool,
    /// What it does to creatures, if it is a tool.
    pub blow: Option<KrsBlow>,
}

/// A command of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrsCommand {
    /// What comes after the slash.
    pub id: String,
    /// Whether only operators may use it.
    pub is_for_operators: bool,
}
