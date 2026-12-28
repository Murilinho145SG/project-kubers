//! What players look like, which Mojang tells anyone who knows their name.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use kubers_net::NetError;
use serde::Deserialize;

use crate::{Minecraft, MinecraftError};

const NAMES: &str = "https://api.minecraftservices.com/minecraft/profile/lookup/name";
const PROFILES: &str = "https://sessionserver.mojang.com/session/minecraft/profile";

/// What a player wears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skin {
    /// The player's name, as they write it.
    pub player: String,
    /// The picture.
    pub png: Vec<u8>,
    /// Whether the arms are three pixels wide, not four.
    pub is_slim: bool,
}

#[derive(Deserialize)]
struct Named {
    id: String,
}

#[derive(Deserialize)]
struct Profile {
    name: String,
    properties: Vec<Property>,
}

#[derive(Deserialize)]
struct Property {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Told {
    textures: Textures,
}

#[derive(Deserialize)]
struct Textures {
    #[serde(rename = "SKIN")]
    skin: Option<Texture>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Texture {
    url: String,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Debug, Default, PartialEq, Deserialize)]
struct Metadata {
    #[serde(default)]
    model: String,
}

impl Minecraft {
    /// Gets the skin that the player of a name wears now, if there is such a
    /// player and they chose one. The name has to be one that the game takes.
    ///
    /// # Errors
    ///
    /// Fails when Mojang cannot be asked.
    pub fn skin_of(&self, name: &str) -> Result<Option<Skin>, MinecraftError> {
        let named: Named = match self.net.json(&format!("{NAMES}/{name}"), &[]) {
            Err(error) if NetError::is_missing(&error) => return Ok(None),
            named => named?,
        };
        let profile: Profile = self.net.json(&format!("{PROFILES}/{}", named.id), &[])?;
        let Some(texture) = worn(&profile) else {
            return Ok(None);
        };
        Ok(Some(Skin {
            png: self.net.bytes(&texture.url, &[])?,
            is_slim: texture.metadata.model == "slim",
            player: profile.name,
        }))
    }
}

fn worn(profile: &Profile) -> Option<Texture> {
    let mut properties = profile.properties.iter();
    let textures = properties.find(|property| property.name == "textures")?;
    let told = BASE64_STANDARD.decode(&textures.value).ok()?;
    let mut skin = serde_json::from_slice::<Told>(&told).ok()?.textures.skin?;
    // Mojang still writes addresses that give away what is asked for.
    if let Some(address) = skin.url.strip_prefix("http://") {
        skin.url = format!("https://{address}");
    }
    Some(skin)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wearing(textures: &str) -> Option<Texture> {
        worn(&Profile {
            name: "Someone".into(),
            properties: vec![Property {
                name: "textures".into(),
                value: BASE64_STANDARD.encode(textures),
            }],
        })
    }

    #[test]
    fn skins_are_read_from_what_mojang_tells() {
        let slim = r#"{"timestamp":1,"textures":{"SKIN":{"url":"http://t.example/1",
            "metadata":{"model":"slim"}},"CAPE":{"url":"http://t.example/2"}}}"#;
        let slim = wearing(slim).unwrap();
        assert_eq!(slim.url, "https://t.example/1");
        assert_eq!(slim.metadata.model, "slim");
        let wide = wearing(r#"{"textures":{"SKIN":{"url":"https://t.example/1"}}}"#);
        assert_eq!(wide.unwrap().metadata, Metadata::default());
        assert_eq!(wearing(r#"{"textures":{}}"#), None);
    }
}
