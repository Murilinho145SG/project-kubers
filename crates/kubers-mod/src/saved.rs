//! Keeping what a mod remembers.
//!
//! Places and players are kept as texts, so that they can be the keys of a map.

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::player::PlayerId;
use crate::{Place, Player};

/// Makes what [`Mod::save`](crate::Mod::save) gives out of a value.
///
/// # Panics
///
/// Panics when the value cannot be written as JSON: it has a map whose keys are
/// something else than texts, numbers, places, players, blocks or items.
#[must_use]
pub fn remember<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("this cannot be remembered")
}

/// Gives back the value that [`remember`] took. With `#[serde(default)]` on its
/// type, what an older version of the mod did not have yet gets its default.
///
/// # Panics
///
/// Panics when it is something else, as [`Mod::load`](crate::Mod::load) is to.
#[must_use]
pub fn recall<T: DeserializeOwned>(saved: &[u8]) -> T {
    serde_json::from_slice(saved).expect("what was saved is not what this version saves")
}

impl Serialize for Place {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(&format_args!("{} {} {}", self.x, self.y, self.z))
    }
}

impl<'de> Deserialize<'de> for Place {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        let mut numbers = text.split(' ').map(str::parse);
        match (numbers.next(), numbers.next(), numbers.next()) {
            (Some(Ok(x)), Some(Ok(y)), Some(Ok(z))) => Ok(Self { x, y, z }),
            _ => Err(D::Error::custom(format!("\"{text}\" is no place"))),
        }
    }
}

impl Serialize for Player {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let id = u128::from_be_bytes(self.id.0);
        to.collect_str(&format_args!("{id:032x} {}", self.name()))
    }
}

impl<'de> Deserialize<'de> for Player {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let text = String::deserialize(from)?;
        text.split_once(' ')
            .and_then(|(id, name)| {
                let id = u128::from_str_radix(id, 16).ok()?;
                Some(Self::new(PlayerId(id.to_be_bytes()), name.to_owned()))
            })
            .ok_or_else(|| D::Error::custom(format!("\"{text}\" is no player")))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Serialize};

    use super::{recall, remember};
    use crate::player::PlayerId;
    use crate::{Block, Item, Place, Player};

    #[test]
    fn what_mods_deal_with_can_be_kept_and_looked_up_by() {
        let place = Place { x: -1, y: 64, z: 7 };
        let player = Player::new(PlayerId([9; 16]), "Zoë B".to_owned());
        let value = (
            BTreeMap::from([(place, Block::named("a:b"))]),
            BTreeMap::from([(player.clone(), Some(place))]),
            BTreeMap::from([(Item::named("a:c"), 3)]),
        );
        let back = recall(&remember(&value));
        assert_eq!(value, back);
        let (_, players, _) = back;
        assert_eq!(players.keys().next().map(Player::name), Some(player.name()));
    }

    #[test]
    fn a_newer_version_reads_what_an_older_one_saved() {
        #[derive(Serialize)]
        struct Old {
            clicks: u32,
            gone: bool,
        }
        #[derive(Debug, Default, Deserialize, PartialEq)]
        #[serde(default)]
        struct New {
            clicks: u32,
            names: Vec<String>,
        }
        let saved = remember(&Old {
            clicks: 3,
            gone: true,
        });
        let names = Vec::new();
        assert_eq!(recall::<New>(&saved), New { clicks: 3, names });
    }
}
