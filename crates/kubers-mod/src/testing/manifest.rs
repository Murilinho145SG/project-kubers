//! What the small world knows of the mod's `mod.toml`.

use std::collections::BTreeMap;
use std::path::Path;
use std::{env, fs};

use toml::{Table, Value};

/// All that the mod adds, by whole names.
#[derive(Default)]
pub(super) struct Manifest {
    pub(super) blocks: BTreeMap<String, About>,
    pub(super) screens: BTreeMap<String, ScreenAbout>,
    pub(super) mobs: BTreeMap<String, MobAbout>,
    /// What the mod wants to be asked.
    pub(super) asks: Vec<String>,
}

/// A kind of creature.
#[derive(Clone, Copy)]
pub(super) struct MobAbout {
    pub(super) health: f32,
    pub(super) thinks: bool,
}

/// What a kind of block can hold, and what its screen has.
#[derive(Clone, Default)]
pub(super) struct About {
    pub(super) slots: BTreeMap<String, SlotsAbout>,
    pub(super) tanks: BTreeMap<String, TankAbout>,
    /// How much energy fits.
    pub(super) energy: Option<u32>,
    pub(super) screen: Option<ScreenAbout>,
}

#[derive(Clone)]
pub(super) struct SlotsAbout {
    pub(super) count: usize,
    pub(super) rules: Rules,
}

#[derive(Clone)]
pub(super) struct TankAbout {
    pub(super) holds: u32,
    pub(super) rules: Rules,
}

/// Who may do what with what holds items or a fluid.
#[derive(Clone)]
pub(super) struct Rules {
    kind: String,
    takes: Option<Vec<String>>,
}

#[derive(Clone, Default)]
pub(super) struct ScreenAbout {
    pub(super) bars: Vec<String>,
    pub(super) texts: Vec<String>,
}

impl Manifest {
    /// That of the mod that is being tested, which Cargo tells the folder of.
    pub(super) fn of_this_mod() -> Self {
        let folder = env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default();
        match fs::read_to_string(Path::new(&folder).join("mod.toml")) {
            Ok(manifest) => Self::described(&manifest),
            Err(_) => Self::described(""),
        }
    }

    /// # Panics
    ///
    /// Panics when the manifest is none.
    pub(super) fn described(manifest: &str) -> Self {
        let manifest: Table = manifest.parse().expect("mod.toml is wrong");
        let id = manifest.get("id").and_then(Value::as_str).unwrap_or("");
        let section = |name: &str| entries(manifest.get(name));
        let mut blocks: BTreeMap<_, _> = section("blocks")
            .map(|(block, about)| (format!("{id}:{block}"), About::read(id, about)))
            .collect();
        for chest in ["minecraft:chest", "minecraft:barrel"] {
            blocks.insert(chest.to_owned(), About::chest());
        }
        let asks = manifest.get("asks").and_then(Value::as_array);
        let asks = asks.into_iter().flatten().filter_map(Value::as_str);
        Self {
            asks: asks.map(str::to_owned).collect(),
            blocks,
            screens: section("screens")
                .map(|(screen, about)| (screen.clone(), ScreenAbout::read(about)))
                .collect(),
            mobs: section("mobs")
                .map(|(mob, about)| (format!("{id}:{mob}"), MobAbout::read(about)))
                .collect(),
        }
    }
}

impl MobAbout {
    /// Those of the game, and all that do not say it, have as much health as a
    /// zombie.
    pub(super) const USUAL: Self = Self {
        health: 20.0,
        thinks: false,
    };

    fn read(about: &Value) -> Self {
        let health = about.get("health").cloned();
        Self {
            health: health
                .and_then(|health| health.try_into().ok())
                .unwrap_or(Self::USUAL.health),
            thinks: about.get("thinks").and_then(Value::as_bool) == Some(true),
        }
    }
}

fn entries(section: Option<&Value>) -> impl Iterator<Item = (&String, &Value)> {
    section.and_then(Value::as_table).into_iter().flatten()
}

fn number(value: Option<&Value>) -> Option<u32> {
    value?.as_integer()?.try_into().ok()
}

impl About {
    fn read(id: &str, about: &Value) -> Self {
        let slots: BTreeMap<_, _> = entries(about.get("slots"))
            .map(|(name, slots)| (name.clone(), SlotsAbout::read(id, slots)))
            .collect();
        let tanks: BTreeMap<_, _> = entries(about.get("tanks"))
            .map(|(name, tank)| (name.clone(), TankAbout::read(id, tank)))
            .collect();
        let screen = about.get("screen").map(ScreenAbout::read);
        Self {
            screen: screen
                .or_else(|| (!slots.is_empty() || !tanks.is_empty()).then(ScreenAbout::default)),
            energy: about.get("energy").and_then(|of| number(of.get("holds"))),
            slots,
            tanks,
        }
    }

    fn chest() -> Self {
        let slots = SlotsAbout {
            count: 27,
            rules: Rules {
                kind: "storage".to_owned(),
                takes: None,
            },
        };
        Self {
            slots: BTreeMap::from([("all".to_owned(), slots)]),
            ..Self::default()
        }
    }
}

impl SlotsAbout {
    fn read(id: &str, about: &Value) -> Self {
        let sizes = about.get("size").and_then(Value::as_array);
        let sizes = sizes.into_iter().flatten();
        let count: u32 = sizes.filter_map(|size| number(Some(size))).product();
        Self {
            count: usize::try_from(count).unwrap_or(1),
            rules: Rules::read(id, about),
        }
    }
}

impl TankAbout {
    fn read(id: &str, about: &Value) -> Self {
        Self {
            holds: number(about.get("holds")).unwrap_or(0),
            rules: Rules::read(id, about),
        }
    }
}

impl Rules {
    fn read(id: &str, about: &Value) -> Self {
        let takes = about.get("takes").and_then(Value::as_array).map(|takes| {
            let names = takes.iter().filter_map(Value::as_str);
            let full = |name: &str| {
                if name.contains(':') {
                    name.to_owned()
                } else {
                    format!("{id}:{name}")
                }
            };
            names.map(full).collect()
        });
        Self {
            kind: about
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("storage")
                .to_owned(),
            takes,
        }
    }

    /// Nobody knows here what is in a tag, so those take everything.
    pub(super) fn is_for(&self, name: &str) -> bool {
        self.kind != "output"
            && self.takes.as_ref().is_none_or(|takes| {
                takes
                    .iter()
                    .any(|taken| taken.starts_with('#') || taken == name)
            })
    }

    pub(super) fn lets_pipes_in(&self, name: &str) -> bool {
        ["storage", "input"].contains(&self.kind.as_str()) && self.is_for(name)
    }

    pub(super) fn lets_pipes_out(&self) -> bool {
        ["storage", "output"].contains(&self.kind.as_str())
    }
}

impl ScreenAbout {
    fn read(about: &Value) -> Self {
        let names = |section| {
            entries(about.get(section))
                .map(|(name, _)| name.clone())
                .collect()
        };
        Self {
            bars: names("bars"),
            texts: names("texts"),
        }
    }
}
