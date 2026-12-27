//! Animations, the way Blockbench writes them down for Bedrock Edition.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::{Value as Json, json};

use super::called;

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    animations: BTreeMap<String, Animation>,
}

#[derive(Deserialize)]
struct Animation {
    /// `true`, or that it stays as it ends. Both count as ongoing or not alone.
    #[serde(default, rename = "loop")]
    loops: Json,
    #[serde(rename = "animation_length")]
    length: Option<f32>,
    #[serde(default)]
    bones: BTreeMap<String, BTreeMap<String, Json>>,
}

/// A moment of an animation. What it comes to may not be what it goes on from.
struct Frame {
    time: f32,
    before: [f32; 3],
    after: [f32; 3],
    smooth: bool,
}

/// `animation.duck.walk` is `walk`.
fn short(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// All by their short names, in order.
fn by_name(file: File) -> BTreeMap<String, Animation> {
    let animations = file.animations.into_iter();
    animations
        .map(|(name, animation)| (short(&name).to_owned(), animation))
        .collect()
}

pub(super) fn names(bytes: &[u8]) -> Vec<String> {
    let file = serde_json::from_slice::<File>(bytes);
    file.map_or_else(|_| Vec::new(), |file| by_name(file).into_keys().collect())
}

/// Gives all animations for kubers' part in the game, in the order of [`names`].
pub(super) fn read(path: &str, bytes: &[u8], bones: &BTreeSet<&str>) -> Result<Json, String> {
    let file: File = super::read(path, bytes)?;
    let many = file.animations.len();
    let animations = by_name(file);
    if animations.len() != many {
        return Err(format!("{path}: two animations have the same name"));
    }
    if many > 100 {
        return Err(format!("{path}: there are more than 100 animations"));
    }
    animations
        .into_iter()
        .map(|(name, animation)| {
            animation
                .json(&name, bones)
                .map_err(|error| format!("{path}: the animation \"{name}\": {error}"))
        })
        .collect()
}

impl Animation {
    fn json(self, name: &str, bones: &BTreeSet<&str>) -> Result<Json, String> {
        let mut channels = Vec::new();
        let mut last = 0.0_f32;
        for (bone, moved) in self.bones {
            if !bones.contains(bone.as_str()) {
                return Err(format!("the body has no bone \"{bone}\""));
            }
            for (what, value) in moved {
                if !["rotation", "position", "scale"].contains(&what.as_str()) {
                    continue;
                }
                let frames = frames(&value).map_err(|error| format!("\"{bone}\": {error}"))?;
                last = frames.iter().map(|frame| frame.time).fold(last, f32::max);
                let frames = frames.iter().map(|frame| {
                    json!({
                        "time": frame.time,
                        "before": frame.before,
                        "after": frame.after,
                        "smooth": frame.smooth,
                    })
                });
                channels.push(json!({
                    "part": called(&bone),
                    "what": what,
                    "frames": frames.collect::<Vec<_>>(),
                }));
            }
        }
        // The game cannot tell where it is in one that takes no time.
        let length = self.length.unwrap_or(last).max(0.05);
        Ok(json!({
            "name": name,
            "length": length,
            "loops": self.loops == Json::Bool(true),
            "channels": channels,
        }))
    }
}

/// A value that stays, or several by their times.
fn frames(value: &Json) -> Result<Vec<Frame>, String> {
    let Some(times) = value
        .as_object()
        .filter(|value| !value.contains_key("vector"))
    else {
        let value = vector(value)?;
        return Ok(vec![Frame {
            time: 0.0,
            before: value,
            after: value,
            smooth: false,
        }]);
    };
    let mut frames = Vec::new();
    for (time, value) in times {
        let time: f32 = time.parse().map_err(|_| format!("\"{time}\" is no time"))?;
        let after = value.get("post").unwrap_or(value);
        let before = value.get("pre").unwrap_or(after);
        frames.push(Frame {
            time,
            before: vector(before)?,
            after: vector(after)?,
            smooth: value
                .get("lerp_mode")
                .is_some_and(|mode| mode == "catmullrom"),
        });
    }
    if frames.is_empty() {
        return Err("nothing happens to it".to_owned());
    }
    // By their numbers: as texts, "10.0" comes before "2.0".
    frames.sort_by(|one, other| one.time.total_cmp(&other.time));
    Ok(frames)
}

fn vector(value: &Json) -> Result<[f32; 3], String> {
    let value = value.get("vector").unwrap_or(value);
    match value.as_array().map(Vec::as_slice) {
        Some([x, y, z]) => Ok([number(x)?, number(y)?, number(z)?]),
        Some(_) => Err(format!("{value} are not three numbers")),
        None => number(value).map(|all| [all; 3]),
    }
}

fn number(value: &Json) -> Result<f32, String> {
    let number = match value {
        Json::String(text) => text.trim().parse().ok(),
        value => serde_json::from_value(value.clone()).ok(),
    };
    number.ok_or_else(|| {
        format!("{value} is no number; formulas do not work here, so put in keyframes instead")
    })
}
