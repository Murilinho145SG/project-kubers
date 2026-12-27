//! Starting a mod: a folder with all that one needs, which builds as it is.

use std::path::{Path, PathBuf};
use std::{fs, io};

use thiserror::Error;

use crate::manifest;

/// The files that all new mods have. Those that are texts have `{id}`, `{name}`,
/// `{about}` and `{sdk}` where the mod's own go.
const FILES: [(&str, &[u8]); 3] = [
    (".gitignore", b"/target\n"),
    ("Cargo.toml", include_bytes!("../templates/Cargo.toml")),
    ("README.md", include_bytes!("../templates/README.md")),
];

/// A mod that is done and works, to make another one out of.
#[derive(Debug)]
pub struct Starter {
    name: &'static str,
    about: &'static str,
    files: &'static [(&'static str, &'static [u8])],
}

macro_rules! starter {
    ($name:literal, $about:literal, blocks: [$($block:literal),*], items: [$($item:literal),*]
     $(, others: [$($other:literal),*])? $(, bodies: [$($body:literal),*])?) => {
        Starter {
            name: $name,
            about: $about,
            files: &[
                ("src/lib.rs", include_bytes!(concat!("../templates/", $name, "/lib.rs"))),
                $((
                    concat!("assets/{id}/textures/block/", $block, ".png"),
                    include_bytes!(concat!("../templates/", $name, "/", $block, ".png")),
                ),)*
                $((
                    concat!("assets/{id}/textures/item/", $item, ".png"),
                    include_bytes!(concat!("../templates/", $name, "/", $item, ".png")),
                ),)*
                $($((
                    concat!("assets/{id}/textures/entity/", $other, ".png"),
                    include_bytes!(concat!("../templates/", $name, "/", $other, ".png")),
                ),)*)?
                $($((
                    concat!("assets/{id}/bodies/", $body, ".json"),
                    include_bytes!(concat!("../templates/", $name, "/", $body, ".json")),
                ),)*)?
            ],
        }
    };
}

impl Starter {
    /// All that there are, the simplest first.
    pub const ALL: &'static [Self] = &[
        starter!(
            "lamp",
            "a block with two looks, and an item that works from afar",
            blocks: ["lamp", "lamp_lit"],
            items: ["remote"]
        ),
        starter!(
            "machine",
            "machines with slots, energy and a screen, for the pipes of all mods",
            blocks: [
                "crusher", "crusher_front", "crusher_top", "crusher_working_front",
                "generator", "generator_burning_front", "generator_front", "generator_top"
            ],
            items: ["iron_dust", "gold_dust"]
        ),
        starter!(
            "gear",
            "an ore to find, with tools and armor that can do more",
            blocks: ["ruby_ore", "ruby_lamp"],
            items: [
                "ruby", "ruby_sword", "ruby_hammer", "ruby_axe", "ruby_helmet",
                "ruby_chestplate", "ruby_leggings", "ruby_boots"
            ],
            others: ["equipment/humanoid/ruby", "equipment/humanoid_leggings/ruby"]
        ),
        starter!(
            "creature",
            "a monster that calls for help, and animals, one with a body of its own",
            blocks: [],
            items: [],
            others: ["imp", "piggy_bank", "snail"],
            bodies: ["snail.geo", "snail.animation"]
        ),
        starter!(
            "press",
            "a machine with tanks, and a fluid that players can pour out",
            blocks: ["press", "press_front", "press_top", "juice"],
            items: ["juice_bucket"]
        ),
        starter!(
            "rules",
            "changes to Minecraft itself: its items, creatures, rules and methods",
            blocks: [],
            items: []
        ),
        starter!(
            "wand",
            "an item that mines whole veins, and food that heals",
            blocks: [],
            items: ["wand", "pie"]
        ),
        starter!(
            "lucky",
            "a block full of surprises, and monsters that drop something new",
            blocks: ["lucky"],
            items: ["clover"]
        ),
        starter!(
            "homes",
            "commands for a server: /sethome and /home",
            blocks: [],
            items: []
        ),
        starter!(
            "shop",
            "a screen with buttons that trade emeralds for things",
            blocks: [],
            items: []
        ),
    ];

    /// What it goes by.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// What it shows how to do.
    #[must_use]
    pub fn about(&self) -> &'static str {
        self.about
    }
}

/// Where a mod gets `kubers-mod` from, the library that it is written with.
#[derive(Debug, Clone, Copy)]
pub enum Sdk<'a> {
    /// The repository of kubers.
    Repository(&'a str),
    /// A folder on this computer, for those who work on kubers itself.
    Folder(&'a Path),
}

/// A mod could not be started.
#[derive(Debug, Error)]
pub enum CreateError {
    /// Its folder is called something that a mod cannot be.
    #[error(
        "\"{0}\" cannot be a mod's id: it takes small letters, digits and _, \
         starting with a letter, and must not be the game's own"
    )]
    Id(String),
    /// There is something in the folder.
    #[error("{} is there already", .0.display())]
    Exists(PathBuf),
    /// A file could not be written.
    #[error("cannot write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// What went wrong.
        source: io::Error,
    },
}

/// Makes the folder of a new mod, whose name becomes the mod's id.
///
/// # Errors
///
/// Fails when no mod can be called that, the folder is there already, or a file
/// cannot be written.
pub fn create(folder: &Path, starter: &Starter, sdk: Sdk<'_>) -> Result<(), CreateError> {
    let id = folder.file_name().unwrap_or_default().to_string_lossy();
    if !manifest::is_mod_id(&id) {
        return Err(CreateError::Id(id.into_owned()));
    }
    if folder.exists() {
        return Err(CreateError::Exists(folder.to_owned()));
    }
    let sdk = match sdk {
        Sdk::Repository(url) => format!("git = {url:?}"),
        Sdk::Folder(path) => format!("path = {:?}", path.to_string_lossy()),
    };
    let fill = |text: &str| {
        text.replace("{id}", &id)
            .replace("{name}", &title(&id))
            .replace("{about}", starter.about)
            .replace("{sdk}", &sdk)
    };
    for (name, content) in FILES.iter().chain(starter.files) {
        let path = folder.join(fill(name));
        let content = match str::from_utf8(content) {
            Ok(text) => fill(text).into_bytes(),
            Err(_) => content.to_vec(),
        };
        let parent = path.parent().unwrap_or(folder);
        fs::create_dir_all(parent)
            .and_then(|()| fs::write(&path, content))
            .map_err(|source| CreateError::Write {
                path: path.clone(),
                source,
            })?;
    }
    Ok(())
}

/// What players could call it: `big_lamps` is Big Lamps.
fn title(id: &str) -> String {
    let words = id.split('_').filter(|word| !word.is_empty()).map(|word| {
        let (first, rest) = word.split_at(1);
        first.to_ascii_uppercase() + rest
    });
    words.collect::<Vec<_>>().join(" ")
}
