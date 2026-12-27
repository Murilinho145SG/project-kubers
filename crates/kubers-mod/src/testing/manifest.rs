//! What the small world knows of all that the mod adds.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Registry;

/// All that the mod adds, by whole names.
#[derive(Default)]
pub(super) struct Manifest {
    pub(super) blocks: BTreeMap<String, About>,
    pub(super) screens: BTreeMap<String, ScreenAbout>,
    pub(super) mobs: BTreeMap<String, MobAbout>,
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
    pub(super) fn of(game: &Registry) -> Self {
        let about = &game.about.0;
        // Those that add nothing of it have no such part.
        let section = |part: &str| entries(about.get(part));
        let mut blocks = BTreeMap::new();
        for chest in ["minecraft:chest", "minecraft:barrel"] {
            blocks.insert(chest.to_owned(), About::chest());
        }
        for (id, about) in section("blocks") {
            blocks.insert(id.clone(), About::read(about));
        }
        Self {
            blocks,
            screens: section("screens")
                .map(|(screen, about)| (screen.clone(), ScreenAbout::read(about)))
                .collect(),
            mobs: section("mobs")
                .map(|(mob, about)| (mob.clone(), MobAbout::read(about)))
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
        let health = about.get("health").and_then(Value::as_f64);
        Self {
            #[expect(clippy::cast_possible_truncation, reason = "it was an f32")]
            health: health.map_or(Self::USUAL.health, |health| health as f32),
            thinks: about.get("thinks").and_then(Value::as_bool) == Some(true),
        }
    }
}

fn entries(section: Option<&Value>) -> impl Iterator<Item = (&String, &Value)> {
    section.and_then(Value::as_object).into_iter().flatten()
}

fn number(value: Option<&Value>) -> Option<u32> {
    value?.as_u64()?.try_into().ok()
}

impl About {
    fn read(about: &Value) -> Self {
        let slots: BTreeMap<_, _> = entries(about.get("slots"))
            .map(|(name, slots)| (name.clone(), SlotsAbout::read(slots)))
            .collect();
        let tanks: BTreeMap<_, _> = entries(about.get("tanks"))
            .map(|(name, tank)| (name.clone(), TankAbout::read(tank)))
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
    fn read(about: &Value) -> Self {
        let sizes = about.get("size").and_then(Value::as_array);
        let sizes = sizes.into_iter().flatten();
        let count: u32 = sizes.filter_map(|size| number(Some(size))).product();
        Self {
            count: usize::try_from(count).unwrap_or(1),
            rules: Rules::read(about),
        }
    }
}

impl TankAbout {
    fn read(about: &Value) -> Self {
        Self {
            holds: number(about.get("holds")).unwrap_or(0),
            rules: Rules::read(about),
        }
    }
}

impl Rules {
    fn read(about: &Value) -> Self {
        let takes = about.get("takes").and_then(Value::as_array).map(|takes| {
            let names = takes.iter().filter_map(Value::as_str);
            names.map(str::to_owned).collect()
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
