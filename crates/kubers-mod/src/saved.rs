//! Keeping places, players and creatures.
//!
//! They are kept as texts, so that they can be the keys of a map.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::player::EntityId;
use crate::{Mob, Place, Player};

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
        write(self.id, self.name(), to)
    }
}

impl<'de> Deserialize<'de> for Player {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        read(from).map(|(id, name)| Self::new(id, name))
    }
}

impl Serialize for Mob {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        write(self.id, self.kind().id(), to)
    }
}

impl<'de> Deserialize<'de> for Mob {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        read(from).map(|(id, kind)| Self::new(id, kind.into()))
    }
}

fn write<S: Serializer>(id: EntityId, name: &str, to: S) -> Result<S::Ok, S::Error> {
    let id = u128::from_be_bytes(id.0);
    to.collect_str(&format_args!("{id:032x} {name}"))
}

fn read<'de, D: Deserializer<'de>>(from: D) -> Result<(EntityId, String), D::Error> {
    let text = String::deserialize(from)?;
    text.split_once(' ')
        .and_then(|(id, name)| {
            let id = u128::from_str_radix(id, 16).ok()?;
            Some((EntityId(id.to_be_bytes()), name.to_owned()))
        })
        .ok_or_else(|| D::Error::custom(format!("\"{text}\" is no player and no creature")))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::player::EntityId;
    use crate::{Block, Item, Mob, MobKind, Place, Player};

    #[test]
    fn what_mods_deal_with_can_be_kept_and_looked_up_by() {
        let place = Place { x: -1, y: 64, z: 7 };
        let player = Player::new(EntityId([9; 16]), "Zoë B".to_owned());
        let value = (
            BTreeMap::from([(place, Block::named("a:b"))]),
            BTreeMap::from([(player.clone(), Some(place))]),
            BTreeMap::from([(Item::named("a:c"), 3)]),
            BTreeMap::from([(Mob::new(EntityId([1; 16]), MobKind::named("a:d")), 5)]),
        );
        let back = serde_json::from_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(value, back);
        let (_, players, _, mobs) = back;
        assert_eq!(players.keys().next().map(Player::name), Some(player.name()));
        let kind = mobs.keys().next().map(|mob| mob.kind().id());
        assert_eq!(kind, Some("a:d"));
    }
}
