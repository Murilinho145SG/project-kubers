use std::fmt;

use kubers_version::Scheme;

use crate::ModId;

/// The mod loaders whose jars kubers can tell apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loader {
    /// Fabric Loader.
    Fabric,
    /// Forge, from before NeoForge split off or after.
    Forge,
    /// NeoForge, from Minecraft 1.20.5 on, when its mods got their own format.
    NeoForge,
    /// Quilt Loader.
    Quilt,
}

impl Loader {
    /// The version rules mods of this loader are written against.
    #[must_use]
    pub fn scheme(self) -> Scheme {
        match self {
            Self::Fabric | Self::Quilt => Scheme::Fabric,
            Self::Forge | Self::NeoForge => Scheme::Maven,
        }
    }
}

impl fmt::Display for Loader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Fabric => "Fabric",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
            Self::Quilt => "Quilt",
        })
    }
}

/// Which half of the game runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The game a player opens, which includes a server for single player.
    Client,
    /// A dedicated server.
    Server,
}

/// A dependency that does not count, whatever the mod declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    /// The mod declaring it.
    pub of: ModId,
    /// What it declares it on.
    pub on: ModId,
}

/// A loader whose mods load too, though another one is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    /// The loader they are made for.
    pub loader: Loader,
    /// The version it passes for to them.
    pub version: String,
}

/// The game the mods are meant to run in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// The Minecraft version, such as `1.21.1`.
    pub minecraft: String,
    /// The loader installed.
    pub loader: Loader,
    /// The loader's version, such as `21.1.224`.
    pub loader_version: String,
    /// The other loader whose mods load along with the installed one's.
    pub guest: Option<Guest>,
    /// The side being started.
    pub side: Side,
    /// The dependencies the player told the loader to disregard.
    pub waivers: Vec<Waiver>,
}

impl Environment {
    /// The loaders whose mods load, in the order that a jar made for
    /// several goes by.
    #[must_use]
    pub fn loaders(&self) -> Vec<Loader> {
        let guest = self.guest.iter().map(|guest| guest.loader);
        [self.loader].into_iter().chain(guest).collect()
    }

    /// The version of a loader, if mods for it load.
    #[must_use]
    pub fn version_of(&self, loader: Loader) -> Option<&str> {
        if loader == self.loader {
            return Some(&self.loader_version);
        }
        let guest = self.guest.as_ref()?;
        (loader == guest.loader).then_some(&guest.version)
    }
}

/// What kubers does for a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Help {
    /// Loads Fabric's mods.
    LoadsFabric,
    /// Loads Fabric's mods or `NeoForge`'s.
    LoadsEither,
    /// Loads the mods of both and its own, all in one game.
    LoadsAll,
    /// Checks the mods and explains crashes; the loader is there already.
    Assists(Loader),
    /// Nothing, for there is no loader and kubers has none for it.
    Nothing,
}

/// A place where mods are offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Site {
    /// modrinth.com
    Modrinth,
    /// curseforge.com
    CurseForge,
}
