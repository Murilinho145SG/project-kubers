//! Fluids: the tanks that blocks have for them, and those that a mod adds.

use std::collections::BTreeMap;

use kubers_core::{KrsFluid, KrsItem, KrsTank};
use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::manifest::{Manifest, Name, check_languages, is_id, whole_name};
use crate::screen::{Area, Color, SlotKind, plain};

/// What a fluid goes in, in a block.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tank {
    /// Where it is on the screen.
    at: [u16; 2],
    #[serde(default = "tall")]
    size: [u16; 2],
    /// How much goes in, in thousandths of a bucket.
    holds: u32,
    #[serde(default)]
    kind: SlotKind,
    /// The fluids that go in, if not all.
    takes: Option<Vec<String>>,
}

fn tall() -> [u16; 2] {
    [18, 54]
}

/// A fluid that a mod adds. Its bucket and the block that it is in the world come
/// with it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fluid {
    pub(crate) name: Name,
    /// The light it gives, from 0 to 15.
    #[serde(default)]
    light: u8,
    /// Whether it flows like lava, and not like water.
    #[serde(default)]
    thick: bool,
    /// What its picture is colored with, if it is not to be as it is.
    color: Option<Color>,
}

/// What the item is called that has it.
pub(crate) fn bucket(fluid: &str) -> String {
    format!("{fluid}_bucket")
}

impl Manifest {
    /// The whole name of a fluid: one without a `:` is the mod's own.
    fn fluid_name(&self, name: &str) -> Result<String, String> {
        match name.strip_prefix('#') {
            Some(tag) => Ok(format!("#{}", whole_name(tag)?)),
            None => self.found(name, |name| self.fluids.contains_key(name)),
        }
    }
}

impl Tank {
    fn check(&self, manifest: &Manifest, name: &str) -> Result<(), String> {
        if !is_id(name) {
            return Err("that cannot be its name".to_owned());
        }
        if self.holds == 0 || i32::try_from(self.holds).is_err() {
            return Err("it holds nothing, or too much".to_owned());
        }
        if self.size.iter().any(|side| *side < 3) {
            return Err("it is too small to be seen".to_owned());
        }
        let mut takes = self.takes.iter().flatten();
        takes.try_for_each(|name| manifest.fluid_name(name).map(drop))
    }

    pub(crate) fn area(&self) -> Area {
        Area {
            at: self.at,
            size: self.size,
        }
    }

    /// The whole names of what goes in, or nothing if all does.
    fn takes(&self, manifest: &Manifest) -> Option<Vec<String>> {
        let names = self.takes.as_ref()?.iter();
        let names = names.filter_map(|name| manifest.fluid_name(name).ok());
        Some(names.collect())
    }

    /// For kubers' own engine.
    pub(crate) fn plain(&self, manifest: &Manifest, id: &str) -> KrsTank {
        KrsTank {
            id: id.to_owned(),
            holds: plain::number(self.holds),
            usage: self.kind.into(),
            takes: self.takes(manifest),
        }
    }

    /// For kubers' part in the game.
    pub(crate) fn json(&self, manifest: &Manifest, id: &str) -> Json {
        let takes = self.takes(manifest);
        json!({"id": id, "holds": self.holds, "kind": self.kind.name(), "takes": takes})
    }
}

impl Fluid {
    /// For kubers' own engine, with its bucket.
    pub(crate) fn plain(&self, id: &str) -> (KrsFluid, KrsItem) {
        let fluid = KrsFluid {
            id: id.to_owned(),
            bucket: bucket(id),
            is_thick: self.thick,
        };
        let bucket = KrsItem {
            id: bucket(id),
            stack: 1,
            is_usable: false,
            is_food: false,
            blow: None,
        };
        (fluid, bucket)
    }

    /// For kubers' part in the game. `has` tells whether the mod brings a file.
    pub(crate) fn json(&self, mod_id: &str, id: &str, has: impl Fn(&str) -> bool) -> Json {
        json!({
            "id": id,
            "light": self.light,
            "thick": self.thick,
            "color": self.color.unwrap_or(Color::WHITE).number(),
            "flows": has(&format!("assets/{mod_id}/textures/block/{id}_flow.png")),
        })
    }
}

/// Finds what is wrong with any of it.
pub(crate) fn check(manifest: &Manifest) -> Result<(), String> {
    for (id, block) in &manifest.blocks {
        for (name, tank) in &block.tanks {
            tank.check(manifest, name)
                .map_err(|error| format!("the tank \"{name}\" of \"{id}\": {error}"))?;
        }
    }
    for (id, fluid) in &manifest.fluids {
        if !is_id(id) || id.ends_with("_flowing") {
            return Err(format!("a fluid cannot be called \"{id}\""));
        }
        check_languages(Some(&fluid.name))?;
        if fluid.light > 15 {
            return Err(format!("the light of \"{id}\" is over 15"));
        }
        for taken in [id.clone(), bucket(id)] {
            if manifest.blocks.contains_key(&taken) || manifest.items.contains_key(&taken) {
                return Err(format!("\"{taken}\" comes with the fluid \"{id}\" already"));
            }
        }
    }
    Ok(())
}

/// The pictures that have to be there.
pub(crate) fn pictures(manifest: &Manifest) -> impl Iterator<Item = String> {
    let id = &manifest.id;
    manifest.fluids.keys().flat_map(move |fluid| {
        [
            format!("assets/{id}/textures/block/{fluid}.png"),
            format!("assets/{id}/textures/item/{}.png", bucket(fluid)),
        ]
    })
}

/// The files that the game wants, by their paths.
pub(crate) fn files(manifest: &Manifest) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    for fluid in manifest.fluids.keys() {
        let bucket = bucket(fluid);
        let block = format!("{id}:block/{fluid}");
        let item = format!("{id}:item/{bucket}");
        files.extend([
            // The game draws the fluid itself, and takes only the bits that fly
            // off from here.
            (
                format!("assets/{id}/models/block/{fluid}.json"),
                json!({"textures": {"particle": block}}),
            ),
            (
                format!("assets/{id}/blockstates/{fluid}.json"),
                json!({"variants": {"": {"model": block}}}),
            ),
            (
                format!("assets/{id}/models/item/{bucket}.json"),
                json!({"parent": "minecraft:item/generated", "textures": {"layer0": item}}),
            ),
            (
                format!("assets/{id}/items/{bucket}.json"),
                json!({"model": {"type": "minecraft:model", "model": item}}),
            ),
        ]);
    }
    files
}

#[cfg(test)]
mod tests {
    use crate::manifest;
    use crate::screen::storage;

    const OILS: &str = r##"
        id = "oils"
        name = "Oils"
        version = "1"
        [fluids.oil]
        name = "Oil"
        color = "#203040"
        [blocks.pump]
        name = "Pump"
        tanks.crude = { at = [8, 18], holds = 8000, kind = "input", takes = ["oil", "#c:water"] }
        [[recipes]]
        makes = "oil_bucket"
        from = ["minecraft:bucket", "minecraft:coal"]
    "##;

    #[test]
    fn tanks_and_fluids_get_to_the_game() {
        let manifest = manifest::parse_toml(OILS).expect("it is right");
        let tank = &storage(&manifest, &manifest.blocks["pump"])["tanks"][0];
        assert_eq!(tank["takes"], serde_json::json!(["oils:oil", "#c:water"]));
        assert_eq!(tank["kind"], "input");
        let oil = manifest.fluids["oil"].json("oils", "oil", |_| false);
        assert_eq!(oil["color"], 0xFF20_3040_u32.cast_signed());
    }

    #[test]
    fn what_no_fluid_can_be_is_said() {
        for (wrong, by, what) in [
            ("holds = 8000", "holds = 0", "nothing"),
            ("\"oil\", ", "\"tar\", ", "\"tar\""),
            ("[blocks.pump]", "[blocks.oil]", "comes with"),
            ("at = [8, 18]", "at = [170, 18]", "outside"),
        ] {
            let error = manifest::parse_toml(&OILS.replacen(wrong, by, 1)).expect_err(what);
            assert!(error.contains(what), "{error}");
        }
    }
}
