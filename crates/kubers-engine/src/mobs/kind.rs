//! The kinds of creatures that mods add.

use std::sync::Arc;

use kubers_core::{KrsMob, KrsMod};

use crate::solid::Size;
use crate::tags::Names;

#[derive(Debug)]
pub(crate) struct Kind {
    /// With the name of the mod before it.
    pub(crate) name: String,
    /// Its number among creatures and things.
    pub(crate) number: i32,
    /// That of the item that brings one.
    pub(crate) egg: Option<i32>,
    pub(crate) size: Size,
    pub(crate) about: KrsMob,
    /// The sound that it makes now and then.
    pub(crate) voice: Option<i32>,
}

impl Kind {
    /// `names` has what mods add already.
    pub(crate) fn all(mods: &[KrsMod], names: &Names) -> Vec<Arc<Self>> {
        let known = |registry: &str, name: &str| names.get(registry)?.get(name).copied();
        let all = mods
            .iter()
            .flat_map(|it| it.mobs.iter().map(move |mob| (it, mob)));
        let kinds = all.filter_map(|(it, mob)| {
            let name = format!("{}:{}", it.id, mob.id);
            let voice = mob.sounds.split_once(':');
            let voice = voice.map(|(of, it)| format!("{of}:entity.{it}.ambient"));
            let [wide, high] = mob.room.map(f64::from);
            Some(Arc::new(Self {
                number: known("entity_type", &name)?,
                egg: known("item", &format!("{}:{}", it.id, mob.egg)),
                name,
                size: Size { wide, high },
                about: mob.clone(),
                voice: voice.and_then(|voice| known("sound_event", &voice)),
            }))
        });
        kinds.collect()
    }

    pub(crate) fn is_animal(&self) -> bool {
        !self.about.is_monster
    }

    pub(crate) fn fights(&self) -> bool {
        self.about.damage > 0.0
    }
}
