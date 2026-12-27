//! The bodies of creatures that authors make themselves, in Blockbench. It writes
//! them down the way of the game's Bedrock Edition, which is read here and handed
//! to kubers' part in the game in fewer words.
//!
//! Both count sideways, upwards and turned alike, but in Java Edition down is up:
//! a body hangs from 24 sixteenths of a block above the ground.

mod motion;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{Value as Json, json};

use crate::manifest::Manifest;

/// Where the root of a body is, over the ground.
const TOP: f32 = 24.0;

/// Everything there is in the file of a body.
#[derive(Deserialize)]
struct File {
    #[serde(rename = "minecraft:geometry")]
    bodies: Vec<Body>,
}

#[derive(Deserialize)]
struct Body {
    description: Description,
    #[serde(default)]
    bones: Vec<Bone>,
}

#[derive(Deserialize)]
struct Description {
    texture_width: f32,
    texture_height: f32,
}

/// What moves as one.
#[derive(Deserialize)]
struct Bone {
    name: String,
    parent: Option<String>,
    #[serde(default)]
    pivot: [f32; 3],
    #[serde(default)]
    rotation: [f32; 3],
    #[serde(default)]
    mirror: bool,
    #[serde(default)]
    inflate: f32,
    #[serde(default)]
    cubes: Vec<Cube>,
}

#[derive(Deserialize)]
struct Cube {
    origin: [f32; 3],
    size: [f32; 3],
    #[serde(default)]
    uv: Picture,
    /// Those that are turned have a point of their own to turn around.
    pivot: Option<[f32; 3]>,
    rotation: Option<[f32; 3]>,
    inflate: Option<f32>,
    mirror: Option<bool>,
}

/// Where in the picture a cube has its sides.
#[derive(Deserialize)]
#[serde(untagged)]
enum Picture {
    Unfolded([f32; 2]),
    BySide(serde::de::IgnoredAny),
}

impl Default for Picture {
    fn default() -> Self {
        Self::Unfolded([0.0; 2])
    }
}

fn geometry(mod_id: &str, mob: &str) -> String {
    format!("assets/{mod_id}/bodies/{mob}.geo.json")
}

fn animations(mod_id: &str, mob: &str) -> String {
    format!("assets/{mod_id}/bodies/{mob}.animation.json")
}

/// What a bone goes by in the game, which calls the whole body `root`.
fn called(bone: &str) -> String {
    if bone == "root" {
        "root bone".to_owned()
    } else {
        bone.to_owned()
    }
}

fn read<'a, T: Deserialize<'a>>(path: &str, bytes: &'a [u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(|error| format!("{path}: {error}"))
}

/// The files for kubers' part in the game, by their paths, of all creatures that
/// have a body of their own. `files` are those that the mod brings.
pub(crate) fn files(
    manifest: &Manifest,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<BTreeMap<String, Json>, String> {
    let id = &manifest.id;
    let own = manifest.mobs.iter().filter(|(_, mob)| mob.has_own_body());
    own.map(|(mob, about)| {
        let path = geometry(id, mob);
        let bytes = files.get(&path).ok_or_else(|| {
            format!("{path} is not there; Blockbench makes it by \"Export Bedrock Geometry\"")
        })?;
        let body = read::<File>(&path, bytes)?.bodies.into_iter().next();
        let body = body.ok_or_else(|| format!("{path}: there is no body in it"))?;
        let mut json = body.json().map_err(|error| format!("{path}: {error}"))?;
        if !about.has_box() {
            let [width, height] = body.measures();
            return Err(format!(
                "\"{mob}\" has a body of its own, so its #[mob] has to say how much room it \
                 takes up: box = [{width:.1}, {height:.1}] would be about right"
            ));
        }
        let path = animations(id, mob);
        let motion = files
            .get(&path)
            .map(|bytes| motion::read(&path, bytes, &body.names()))
            .transpose()?
            .unwrap_or_default();
        json["animations"] = motion;
        Ok((format!("assets/{id}/krs/bodies/{mob}.json"), json))
    })
    .collect()
}

/// What the animations of a creature are called, in a fixed order. `files` have been
/// found to be right.
pub(crate) fn animation_names(
    mod_id: &str,
    mob: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> Vec<String> {
    let bytes = files.get(&animations(mod_id, mob));
    bytes.map_or_else(Vec::new, |bytes| motion::names(bytes))
}

impl Body {
    fn names(&self) -> BTreeSet<&str> {
        self.bones.iter().map(|bone| bone.name.as_str()).collect()
    }

    /// How wide and how high it is, in blocks.
    fn measures(&self) -> [f32; 2] {
        let cubes = || self.bones.iter().flat_map(|bone| &bone.cubes);
        let extent = |axis: usize| {
            let low = cubes().map(|cube| cube.origin[axis]);
            let high = cubes().map(|cube| cube.origin[axis] + cube.size[axis]);
            high.fold(f32::MIN, f32::max) - low.fold(f32::MAX, f32::min)
        };
        let high = cubes().map(|cube| cube.origin[1] + cube.size[1]);
        // Long ones do not need room for all of their length.
        let width = extent(0).max(extent(2).min(extent(0) * 1.5));
        [width, high.fold(0.0, f32::max)].map(|side| (side / 16.0).max(0.1))
    }

    fn json(&self) -> Result<Json, String> {
        let names = self.names();
        if names.len() != self.bones.len() {
            return Err("two of its bones have the same name".to_owned());
        }
        if self.bones.iter().all(|bone| bone.cubes.is_empty()) {
            return Err("there are no cubes in it".to_owned());
        }
        let mut parts = Vec::new();
        for (bone, moves) in self.root_first()?.into_iter().zip(self.moves()?) {
            let parent = self.parent(bone);
            let over = parent.map_or([0.0, TOP, 0.0], |parent| parent.pivot);
            let mut cubes = Vec::new();
            let mut turned = Vec::new();
            for (number, cube) in bone.cubes.iter().enumerate() {
                match cube.rotation {
                    None => cubes.push(cube.json(bone, bone.pivot)?),
                    Some(turn) => {
                        let pivot = cube.pivot.unwrap_or(bone.pivot);
                        turned.push(json!({
                            "name": format!("{} cube {number}", bone.name),
                            "parent": called(&bone.name),
                            "at": from(pivot, bone.pivot),
                            "turn": turn,
                            "cubes": [cube.json(bone, pivot)?],
                            "moves": Moves::default().json(),
                        }));
                    }
                }
            }
            parts.push(json!({
                "name": called(&bone.name),
                "parent": parent.map(|parent| called(&parent.name)),
                "at": from(bone.pivot, over),
                "turn": bone.rotation,
                "cubes": cubes,
                "moves": moves.json(),
            }));
            parts.append(&mut turned);
        }
        Ok(json!({
            "width": self.description.texture_width,
            "height": self.description.texture_height,
            "parts": parts,
        }))
    }

    fn parent(&self, bone: &Bone) -> Option<&Bone> {
        let parent = bone.parent.as_ref()?;
        self.bones.iter().find(|bone| bone.name == *parent)
    }

    /// The bones, each after the one it hangs on.
    fn root_first(&self) -> Result<Vec<&Bone>, String> {
        let mut sorted: Vec<&Bone> = Vec::new();
        while sorted.len() < self.bones.len() {
            let before = sorted.len();
            for bone in &self.bones {
                let is_there = |name: &String| sorted.iter().any(|bone| bone.name == *name);
                if !is_there(&bone.name) && bone.parent.as_ref().is_none_or(is_there) {
                    sorted.push(bone);
                }
            }
            if sorted.len() == before {
                return Err("a bone hangs on one that is not there".to_owned());
            }
        }
        Ok(sorted)
    }

    /// How the bones move without an animation, by what they are called. In the
    /// order of [`root_first`](Self::root_first).
    fn moves(&self) -> Result<Vec<Moves>, String> {
        let mut legs = 0;
        let mut arms = 0;
        let bones = self.root_first()?;
        Ok(bones
            .into_iter()
            .map(|bone| {
                let name = bone.name.to_lowercase();
                // The lower half of a leg goes with the upper one.
                let mut above = std::iter::successors(self.parent(bone), |bone| self.parent(bone));
                let limb = |name: &str| {
                    ["leg", "arm", "wing"]
                        .iter()
                        .any(|limb| name.contains(limb))
                };
                if above.any(|bone| limb(&bone.name.to_lowercase())) {
                    return Moves::default();
                }
                if name == "head" {
                    return Moves {
                        looks: true,
                        ..Moves::default()
                    };
                }
                let is_left = name.contains("left") || name.ends_with("_l");
                let is_right = name.contains("right") || name.ends_with("_r");
                let is_behind = ["hind", "back", "rear"]
                    .iter()
                    .any(|word| name.contains(word));
                // As the game's own do: a leg goes with the one across.
                let side = |many: &mut u8| {
                    let number = *many % 4;
                    *many += 1;
                    let is_first = if is_left || is_right {
                        is_left != is_behind
                    } else {
                        number == 0 || number == 3
                    };
                    if is_first { 1.0 } else { -1.0 }
                };
                if name.contains("leg") {
                    Moves {
                        swings: 1.4 * side(&mut legs),
                        ..Moves::default()
                    }
                } else if name.contains("arm") && !name.contains("armor") {
                    Moves {
                        swings: -side(&mut arms),
                        ..Moves::default()
                    }
                } else if name.contains("wing") {
                    Moves {
                        // Left is where the numbers grow.
                        flaps: if bone.pivot[0] < 0.0 || is_right {
                            1.0
                        } else {
                            -1.0
                        },
                        ..Moves::default()
                    }
                } else {
                    Moves {
                        wags: name.contains("tail"),
                        ..Moves::default()
                    }
                }
            })
            .collect())
    }
}

/// What a bone does by itself.
#[derive(Default)]
struct Moves {
    /// Turns to where the creature looks.
    looks: bool,
    /// How far it swings while walking, to the front first or, below 0, to the
    /// back.
    swings: f32,
    /// To which side it flaps, or 0.
    flaps: f32,
    wags: bool,
}

impl Moves {
    fn json(&self) -> Json {
        json!({
            "looks": self.looks,
            "swings": self.swings,
            "flaps": self.flaps,
            "wags": self.wags,
        })
    }
}

/// Where a point is as seen from another, with down for up.
fn from(point: [f32; 3], other: [f32; 3]) -> [f32; 3] {
    [
        point[0] - other[0],
        other[1] - point[1],
        point[2] - other[2],
    ]
}

impl Cube {
    fn json(&self, bone: &Bone, pivot: [f32; 3]) -> Result<Json, String> {
        let Picture::Unfolded(uv) = self.uv else {
            return Err(format!(
                "a cube of \"{}\" has a place in the picture for each of its sides, which the \
                 game does not know; turn on \"Box UV\" in the project's settings in Blockbench",
                bone.name
            ));
        };
        // The corner where the numbers are lowest is at the top now.
        let [x, y, z] = self.origin;
        let corner = [x, y + self.size[1], z];
        Ok(json!({
            "at": from(corner, pivot),
            "size": self.size,
            "uv": uv,
            "grown": self.inflate.unwrap_or(bone.inflate),
            "mirrored": self.mirror.unwrap_or(bone.mirror),
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde_json::{Value as Json, json};

    use super::{animation_names, files};
    use crate::manifest;

    const DUCKS: &str = r#"
        id = "ducks"
        name = "Ducks"
        version = "1"
        [mobs.duck]
        name = "Duck"
        kind = "animal"
        body = "own"
        box = [0.5, 0.75]
    "#;

    fn duck() -> Json {
        json!({"minecraft:geometry": [{
            "description": {"texture_width": 32, "texture_height": 32},
            "bones": [
                {"name": "head", "parent": "root", "pivot": [0, 8, -4], "cubes": [
                    {"origin": [-2, 8, -6], "size": [4, 4, 4], "uv": [0, 0]},
                    {"origin": [-1, 9, -8], "size": [2, 1, 2], "uv": [0, 8],
                     "pivot": [0, 9, -6], "rotation": [10, 0, 0]},
                ]},
                {"name": "root", "pivot": [0, 0, 0]},
                {"name": "left_leg", "parent": "root", "pivot": [1, 3, 0], "cubes": [
                    {"origin": [0, 0, -1], "size": [2, 3, 2], "uv": [16, 0]},
                ]},
                {"name": "right_leg", "parent": "root", "pivot": [-1, 3, 0]},
            ],
        }]})
    }

    fn made(toml: &str, body: &Json, motion: Option<&Json>) -> Result<Json, String> {
        let manifest = manifest::parse_toml(toml).expect("it is right");
        let mut there = BTreeMap::from([(
            "assets/ducks/bodies/duck.geo.json".to_owned(),
            body.to_string().into_bytes(),
        )]);
        if let Some(motion) = motion {
            let path = "assets/ducks/bodies/duck.animation.json".to_owned();
            there.insert(path, motion.to_string().into_bytes());
            files(&manifest, &there)?;
            assert_eq!(animation_names("ducks", "duck", &there), ["quack", "walk"]);
        }
        let mut made = files(&manifest, &there)?;
        Ok(made
            .remove("assets/ducks/krs/bodies/duck.json")
            .expect("a body"))
    }

    #[test]
    fn a_body_is_turned_upside_down_for_the_game() {
        let body = made(DUCKS, &duck(), None).expect("it is right");
        let parts = body["parts"].as_array().expect("parts");
        let part = |name: &str| parts.iter().find(|part| part["name"] == name).expect(name);
        assert_eq!(parts[0]["name"], "root bone");
        assert_eq!(parts[0]["at"], json!([0.0, 24.0, 0.0]));
        assert_eq!(part("head")["at"], json!([0.0, -8.0, -4.0]));
        assert_eq!(part("head")["cubes"][0]["at"], json!([-2.0, -4.0, -2.0]));
        assert_eq!(part("head")["moves"]["looks"], true);
        let turned = part("head cube 1");
        assert_eq!(turned["at"], json!([0.0, -1.0, -2.0]));
        assert_eq!(turned["cubes"][0]["at"], json!([-1.0, -1.0, -2.0]));
        let swings = |name| part(name)["moves"]["swings"].as_f64().expect("a number");
        assert!(swings("left_leg") > 0.0 && swings("right_leg") < 0.0);
    }

    #[test]
    fn animations_are_taken_along() {
        let motion = json!({"animations": {
            "animation.duck.walk": {"loop": true, "animation_length": 0.5, "bones": {
                "left_leg": {"rotation": {
                    "0.0": [20, 0, 0],
                    "0.25": {"post": {"vector": ["-20", 0, 0]}, "lerp_mode": "catmullrom"},
                    "0.5": {"pre": [20, 0, 0], "post": [0, 0, 0]},
                }},
            }},
            "animation.duck.quack": {"bones": {"root": {"position": [0, 2, 0], "scale": 1.5}}},
        }});
        let body = made(DUCKS, &duck(), Some(&motion)).expect("it is right");
        let walk = &body["animations"][1];
        assert_eq!(
            (&walk["name"], &walk["loops"]),
            (&json!("walk"), &json!(true))
        );
        let frames = &walk["channels"][0]["frames"];
        assert_eq!(frames[1]["after"], json!([-20.0, 0.0, 0.0]));
        assert_eq!(frames[1]["smooth"], true);
        assert_eq!(frames[2]["before"], json!([20.0, 0.0, 0.0]));
        let quack = &body["animations"][0]["channels"];
        assert_eq!(quack[0]["part"], "root bone");
        assert_eq!(quack[1]["frames"][0]["after"], json!([1.5, 1.5, 1.5]));
    }

    #[test]
    fn what_is_wrong_with_a_body_is_said() {
        let no_box = DUCKS.replace("box = [0.5, 0.75]", "");
        let error = made(&no_box, &duck(), None).expect_err("no box");
        assert!(error.contains("box = [0.4, 0.8]"), "{error}");

        let mut by_side = duck();
        by_side["minecraft:geometry"][0]["bones"][2]["cubes"][0]["uv"] =
            json!({"north": {"uv": [0, 0], "uv_size": [2, 3]}});
        let error = made(DUCKS, &by_side, None).expect_err("not unfolded");
        assert!(error.contains("Box UV"), "{error}");

        let motion = |value: Json| {
            json!({"animations": {"animation.duck.walk": {"bones": {
                "left_leg": {"rotation": value},
            }}}})
        };
        let formula = motion(json!(["math.sin(query.anim_time)", 0, 0]));
        let error = made(DUCKS, &duck(), Some(&formula)).expect_err("a formula");
        assert!(error.contains("math.sin"), "{error}");
        let nobody = json!({"animations": {"walk": {"bones": {"beak": {"rotation": 1}}}}});
        let error = made(DUCKS, &duck(), Some(&nobody)).expect_err("no such bone");
        assert!(error.contains("\"beak\""), "{error}");
    }
}
