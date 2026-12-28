//! Having the game show a skin.
//!
//! The game knows of skins by an address and a checksum of it, and keeps
//! those it has downloaded. So the skin is put where it would keep it, and an
//! agent tells the game of an address that it never has to go to.

use std::ffi::OsString;
use std::fmt::Write;
use std::path::Path;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use kubers_files::write_whole;
use serde_json::json;
use sha1::{Digest, Sha1};

use crate::{SkinError, failed};

const AGENT: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/agent.jar"));
const EDITOR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/editor.jar"));
/// The game takes textures from nowhere else.
const ADDRESS: &str = "https://textures.minecraft.net/texture/";

/// Prepares it, and gives what Java is to be told.
pub(crate) fn dress(
    agent: &Path,
    assets: &Path,
    player: &str,
    skin: (&str, &[u8]),
    is_slim: bool,
) -> Result<Vec<OsString>, SkinError> {
    let (id, png) = skin;
    let kept = kept_name(id);
    let folder = assets.join("skins").join(&kept[..2]);
    let agent_jar = agent.join("agent.jar");
    for (path, bytes) in [
        (folder.join(&kept), png),
        (agent.join("editor.jar"), EDITOR),
        (agent_jar.clone(), AGENT),
    ] {
        write_whole(&path, bytes).map_err(failed(&path))?;
    }
    let mut skin = json!({ "url": format!("{ADDRESS}{id}") });
    if is_slim {
        skin["metadata"] = json!({ "model": "slim" });
    }
    let textures = json!({ "textures": { "SKIN": skin } }).to_string();
    let mut option = OsString::from("-javaagent:");
    option.push(agent_jar);
    let textures = BASE64_STANDARD.encode(textures);
    option.push(format!("={}:{textures}", dashed(player)));
    Ok(vec![option])
}

/// The name under which the game keeps a texture: a checksum of the end of its
/// address, taken over letters of two bytes.
fn kept_name(id: &str) -> String {
    let letters: Vec<u8> = id.encode_utf16().flat_map(u16::to_le_bytes).collect();
    format!("{:x}", Sha1::digest(letters))
}

/// A UUID the way that Java writes it.
fn dashed(uuid: &str) -> String {
    let mut dashed = String::new();
    for (at, letter) in uuid.chars().filter(|letter| *letter != '-').enumerate() {
        let dash = if matches!(at, 8 | 12 | 16 | 20) {
            "-"
        } else {
            ""
        };
        // Writing to a text cannot fail.
        let _ = write!(dashed, "{dash}{letter}");
    }
    dashed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_are_written_as_java_does() {
        let java = "b50ad385-829d-3141-a216-7e7d7539ba7f";
        assert_eq!(dashed("b50ad385829d3141a2167e7d7539ba7f"), java);
        assert_eq!(dashed(java), java);
    }

    #[test]
    fn textures_are_kept_where_the_game_looks() {
        // Guava's `Hashing.sha1().hashUnencodedChars("abc")`.
        assert_eq!(kept_name("abc"), "9f04f41a848514162050e3d68c1a7abb441dc2b5");
    }
}
