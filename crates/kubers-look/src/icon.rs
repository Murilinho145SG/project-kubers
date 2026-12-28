//! The small pictures beside words. They are drawn in white, and take the color
//! that they are shown in.

use eframe::egui::{Color32, Image, ImageSource, Vec2, include_image};

/// What an icon stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// The instances.
    Library,
    /// Finding mods.
    Discover,
    /// The accounts.
    Accounts,
    /// One account.
    Account,
    /// Making an account.
    AddAccount,
    /// Playing.
    Play,
    /// Ending what goes on.
    Stop,
    /// Being done with something.
    Close,
    /// Making something new.
    Add,
    /// A folder of the computer.
    Folder,
    /// Removing for good.
    Remove,
    /// What can be set.
    Settings,
    /// Mods.
    Mods,
    /// What loads mods.
    Loader,
    /// Something to look into.
    Problem,
    /// All is well.
    Good,
    /// Searching.
    Search,
    /// Getting from the internet.
    Download,
    /// A page in the browser.
    Page,
    /// Copying text.
    Copy,
    /// The screen before.
    Back,
    /// How long.
    Time,
    /// The game itself.
    Game,
    /// Bringing from elsewhere.
    Bring,
    /// It is done.
    Done,
    /// A report to read.
    Report,
    /// Once more.
    Again,
    /// Going further into something.
    Manage,
    /// Memory.
    Memory,
    /// What others like.
    Popular,
    /// The screen that the player came back from.
    Forward,
    /// What works with the keyboard.
    Keys,
    /// What is kept from being changed.
    Locked,
    /// What may be changed again.
    Unlocked,
    /// What a player looks like.
    Skin,
    /// Giving another name.
    Rename,
    /// Making another one just like it.
    Duplicate,
    /// Taking a file of the player's.
    AddFile,
}

impl Icon {
    /// The icon to show, as wide and high as `size`.
    pub fn image(self, size: f32, color: Color32) -> Image<'static> {
        Image::new(self.source())
            .fit_to_exact_size(Vec2::splat(size))
            .tint(color)
    }

    fn source(self) -> ImageSource<'static> {
        match self {
            Self::Library => include_image!("../icons/layout-grid.svg"),
            Self::Discover => include_image!("../icons/compass.svg"),
            Self::Accounts => include_image!("../icons/users.svg"),
            Self::Account => include_image!("../icons/user-round.svg"),
            Self::AddAccount => include_image!("../icons/user-plus.svg"),
            Self::Play => include_image!("../icons/play.svg"),
            Self::Stop => include_image!("../icons/square.svg"),
            Self::Close => include_image!("../icons/x.svg"),
            Self::Add => include_image!("../icons/plus.svg"),
            Self::Folder => include_image!("../icons/folder-open.svg"),
            Self::Remove => include_image!("../icons/trash-2.svg"),
            Self::Settings => include_image!("../icons/sliders-horizontal.svg"),
            Self::Mods => include_image!("../icons/blocks.svg"),
            Self::Loader => include_image!("../icons/puzzle.svg"),
            Self::Problem => include_image!("../icons/triangle-alert.svg"),
            Self::Good => include_image!("../icons/circle-check.svg"),
            Self::Search => include_image!("../icons/search.svg"),
            Self::Download => include_image!("../icons/download.svg"),
            Self::Page => include_image!("../icons/external-link.svg"),
            Self::Copy => include_image!("../icons/copy.svg"),
            Self::Back => include_image!("../icons/arrow-left.svg"),
            Self::Time => include_image!("../icons/clock.svg"),
            Self::Game => include_image!("../icons/box.svg"),
            Self::Bring => include_image!("../icons/folder-input.svg"),
            Self::Done => include_image!("../icons/check.svg"),
            Self::Report => include_image!("../icons/file-text.svg"),
            Self::Again => include_image!("../icons/rotate-ccw.svg"),
            Self::Manage => include_image!("../icons/chevron-right.svg"),
            Self::Memory => include_image!("../icons/memory-stick.svg"),
            Self::Popular => include_image!("../icons/sparkles.svg"),
            Self::Forward => include_image!("../icons/arrow-right.svg"),
            Self::Keys => include_image!("../icons/keyboard.svg"),
            Self::Locked => include_image!("../icons/lock.svg"),
            Self::Unlocked => include_image!("../icons/lock-open.svg"),
            Self::Skin => include_image!("../icons/shirt.svg"),
            Self::Rename => include_image!("../icons/pencil.svg"),
            Self::Duplicate => include_image!("../icons/copy-plus.svg"),
            Self::AddFile => include_image!("../icons/file-plus.svg"),
        }
    }
}
