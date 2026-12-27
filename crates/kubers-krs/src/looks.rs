//! How blocks and items look. The game wants several files for each, which are
//! made here out of the pictures that a mod has.

use std::collections::BTreeMap;
use std::iter;

use serde_json::{Map, Value as Json, json};

use crate::manifest::{Block, Manifest};

const PLAIN: &str = "plain";

/// All the files, by their paths. `has` tells whether the mod brings a file.
pub(crate) fn files(manifest: &Manifest, has: impl Fn(&str) -> bool) -> BTreeMap<String, Json> {
    let id = &manifest.id;
    let mut files = BTreeMap::new();
    for (block, about) in &manifest.blocks {
        for look in looks(about) {
            let path = format!("assets/{id}/models/block/{}.json", model(block, look));
            files.insert(path, model_of(id, block, about, look, &has));
        }
        let path = format!("assets/{id}/blockstates/{block}.json");
        files.insert(path, json!({"variants": variants(id, block, about)}));
        files.insert(
            format!("assets/{id}/items/{block}.json"),
            item(&format!("{id}:block/{block}")),
        );
    }
    for (name, about) in &manifest.items {
        let picture = format!("{id}:item/{name}");
        files.insert(format!("assets/{id}/items/{name}.json"), item(&picture));
        // Held the way the game holds its own.
        let parent = if about.is_tool() {
            "minecraft:item/handheld"
        } else {
            "minecraft:item/generated"
        };
        files.insert(
            format!("assets/{id}/models/item/{name}.json"),
            json!({"parent": parent, "textures": {"layer0": picture}}),
        );
    }
    files
}

fn looks(block: &Block) -> impl Iterator<Item = &str> {
    iter::once(PLAIN).chain(block.looks.keys().map(String::as_str))
}

fn model(block: &str, look: &str) -> String {
    if look == PLAIN {
        block.to_owned()
    } else {
        format!("{block}_{look}")
    }
}

fn item(model: &str) -> Json {
    json!({"model": {"type": "minecraft:model", "model": model}})
}

/// The shape of the block, each side with the picture that fits it best: `lamp_lit_top` comes
/// before `lamp_top`, that before `lamp_lit`, and `lamp` is for all the rest.
fn model_of(id: &str, block: &str, about: &Block, look: &str, has: &impl Fn(&str) -> bool) -> Json {
    let this = model(block, look);
    let picture = |sides: &[&str]| {
        let by_side = sides
            .iter()
            .flat_map(|side| [format!("{this}_{side}"), format!("{block}_{side}")]);
        let name = by_side
            .chain([this.clone()])
            .find(|name| has(&format!("assets/{id}/textures/block/{name}.png")))
            .unwrap_or_else(|| block.to_owned());
        format!("{id}:block/{name}")
    };
    let mut model = json!({
        "parent": "minecraft:block/cube",
        "textures": {
            "up": picture(&["top"]),
            "down": picture(&["bottom", "top"]),
            "north": picture(&["front", "side"]),
            "south": picture(&["side"]),
            "east": picture(&["side"]),
            "west": picture(&["side"]),
            "particle": picture(&["side"]),
        },
    });
    if let Some(boxes) = &about.boxes {
        model["parent"] = "minecraft:block/block".into();
        model["elements"] = boxes.iter().map(element).collect();
    }
    model
}

/// A box of a model. The game takes the part of each picture that is where the
/// box is.
fn element(&[x, y, z, right, top, back]: &[f32; 6]) -> Json {
    let sides = [
        ("up", top >= 16.0),
        ("down", y <= 0.0),
        ("north", z <= 0.0),
        ("south", back >= 16.0),
        ("east", right >= 16.0),
        ("west", x <= 0.0),
    ];
    let faces: Map<_, _> = sides
        .into_iter()
        .map(|(side, at_edge)| {
            let mut face = json!({"texture": format!("#{side}")});
            if at_edge {
                // Not drawn where another block covers it.
                face["cullface"] = side.into();
            }
            (side.to_owned(), face)
        })
        .collect();
    json!({"from": [x, y, z], "to": [right, top, back], "faces": faces})
}

/// Which model goes with which state of the block. The names of those are in
/// `KrsBlock.java`.
fn variants(id: &str, block: &str, about: &Block) -> Map<String, Json> {
    let turns: &[_] = if about.front {
        &[
            ("facing=north", 0),
            ("facing=east", 90),
            ("facing=south", 180),
            ("facing=west", 270),
        ]
    } else {
        &[("", 0)]
    };
    let mut variants = Map::new();
    for look in looks(about) {
        let model = format!("{id}:block/{}", model(block, look));
        let look = if about.looks.is_empty() {
            String::new()
        } else {
            format!("look={look}")
        };
        for (turn, degrees) in turns {
            let state: Vec<_> = [*turn, &look]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect();
            variants.insert(state.join(","), json!({"model": model, "y": degrees}));
        }
    }
    variants
}
