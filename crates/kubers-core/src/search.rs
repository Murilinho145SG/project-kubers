/// What is offered on a site.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A mod, to add to an instance.
    #[default]
    Mod,
    /// A modpack, which is an instance of its own.
    Pack,
}

/// What a mod or a modpack is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    /// A faster game.
    Performance,
    /// Small modpacks, for any computer.
    Light,
    /// Machines and energy.
    Technology,
    /// Magic.
    Magic,
    /// Adventure and roleplay.
    Adventure,
    /// Quests to follow.
    Quests,
    /// Fighting.
    Combat,
    /// Playing with others.
    Multiplayer,
    /// Modpacks with a bit of everything.
    Large,
    /// What the world is made of.
    World,
    /// Creatures.
    Mobs,
    /// Keeping things.
    Storage,
    /// Making things look good.
    Decoration,
    /// Tools, weapons and armor.
    Gear,
    /// Food and farming.
    Food,
    /// Small helpers.
    Utility,
}

impl Kind {
    /// The topics that both sites sort these by.
    #[must_use]
    pub fn topics(self) -> &'static [Topic] {
        match self {
            Self::Mod => &[
                Topic::Performance,
                Topic::Technology,
                Topic::Magic,
                Topic::Adventure,
                Topic::World,
                Topic::Mobs,
                Topic::Storage,
                Topic::Decoration,
                Topic::Gear,
                Topic::Food,
                Topic::Utility,
            ],
            Self::Pack => &[
                Topic::Light,
                Topic::Technology,
                Topic::Magic,
                Topic::Adventure,
                Topic::Quests,
                Topic::Combat,
                Topic::Multiplayer,
                Topic::Large,
            ],
        }
    }
}

/// What comes first in what a search finds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Order {
    /// What fits best, and without a text what is liked most.
    #[default]
    Best,
    /// What was downloaded most often.
    Downloads,
    /// What was updated last.
    Updated,
    /// What is new on the site.
    Newest,
}

impl Order {
    /// All of them, the usual one first.
    pub const ALL: [Self; 4] = [Self::Best, Self::Downloads, Self::Updated, Self::Newest];
}

/// What a player looks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    /// Words from its name; all is found without any.
    pub text: String,
    /// What it has to be about.
    pub topic: Option<Topic>,
    /// What to show first.
    pub order: Order,
}
