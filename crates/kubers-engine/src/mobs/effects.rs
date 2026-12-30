//! Effects on creatures, such as poison. The engine knows what comes of a few of
//! them. The others are kept, for the game's own server to go on with.

use crate::nbt::{Compound, Tag};

/// Where files have them.
const EFFECTS: &str = "active_effects";
/// How many ticks one has that never ends.
const FOR_GOOD: i32 = -1;

#[derive(Debug, Clone, PartialEq)]
struct Effect {
    name: String,
    /// From 0 on.
    level: i32,
    ticks: i32,
}

/// What effects do to a creature in one tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Does {
    Heals(f32),
    /// Never the last half heart.
    Poisons,
    Withers,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Effects(Vec<Effect>);

/// Whether it is time again for something that comes every so many ticks, and
/// twice as often with each level.
fn is_time(ticks: i32, pause: i32, level: i32) -> bool {
    let pause = pause >> level.clamp(0, 31);
    pause == 0 || ticks % pause == 0
}

impl Effects {
    pub(super) fn read(file: &Compound) -> Self {
        let all = file.get(EFFECTS).and_then(Tag::as_list);
        let effects = all.unwrap_or_default().iter().filter_map(|it| {
            let it = it.as_compound()?;
            let number = |name| it.get(name).and_then(Tag::as_int);
            Some(Effect {
                name: it.get("id")?.as_text()?.to_owned(),
                level: number("amplifier").unwrap_or_default(),
                ticks: number("duration")?,
            })
        });
        Self(effects.collect())
    }

    pub(super) fn write(&self, file: &mut Compound) {
        if self.0.is_empty() {
            file.remove(EFFECTS);
            return;
        }
        let effects = self.0.iter().map(|it| {
            let mut effect = Compound::default();
            effect.set("id", Tag::name(&it.name));
            effect.set("amplifier", Tag::int(it.level));
            effect.set("duration", Tag::int(it.ticks));
            effect
        });
        file.set(EFFECTS, Tag::compounds(effects.collect()));
    }

    /// Adds one, unless there is a stronger one of its kind.
    pub(super) fn add(&mut self, name: String, level: i32, ticks: i32) {
        if self.level(&name).is_some_and(|there| there > level) {
            return;
        }
        self.0.retain(|it| it.name != name);
        self.0.push(Effect { name, level, ticks });
    }

    /// Ends one, or all, and gives whether there was any of these.
    pub(super) fn end(&mut self, name: Option<&str>) -> bool {
        let before = self.0.len();
        self.0.retain(|it| name.is_some_and(|name| it.name != name));
        self.0.len() < before
    }

    fn level(&self, name: &str) -> Option<i32> {
        let it = self.0.iter().find(|it| it.name == name)?;
        Some(it.level)
    }

    /// How strong one of the game's own is, or 0 without it.
    fn strength(&self, name: &str) -> f64 {
        let level = self.level(&format!("minecraft:{name}"));
        level.map_or(0.0, |level| f64::from(level) + 1.0)
    }

    /// How fast a creature is with them, beside how fast it is without.
    pub(super) fn speed(&self) -> f64 {
        if self.0.is_empty() {
            return 1.0;
        }
        let faster = 1.0 + 0.2 * self.strength("speed");
        faster * (1.0 - 0.15 * self.strength("slowness")).max(0.0)
    }

    /// What they add to the damage of its blows.
    pub(super) fn damage(&self) -> f64 {
        3.0 * self.strength("strength") - 4.0 * self.strength("weakness")
    }

    /// How games are told of what can be seen of them, by the bits for that.
    pub(super) fn flags(&self) -> u8 {
        const INVISIBLE: u8 = 1 << 5;
        const GLOWS: u8 = 1 << 6;
        let flag = |name, flag| if self.strength(name) > 0.0 { flag } else { 0 };
        flag("invisibility", INVISIBLE) | flag("glowing", GLOWS)
    }

    /// Goes on by a tick.
    pub(super) fn tick(&mut self) -> Vec<Does> {
        let does = self.0.iter().filter_map(|it| {
            let is_time = |pause| is_time(it.ticks, pause, it.level);
            match it.name.strip_prefix("minecraft:")? {
                "regeneration" if is_time(50) => Some(Does::Heals(1.0)),
                "poison" if is_time(25) => Some(Does::Poisons),
                "wither" if is_time(40) => Some(Does::Withers),
                _ => None,
            }
        });
        let does = does.collect();
        for it in &mut self.0 {
            it.ticks = if it.ticks == FOR_GOOD {
                FOR_GOOD
            } else {
                it.ticks - 1
            };
        }
        self.0.retain(|it| it.ticks != 0);
        does
    }
}

#[cfg(test)]
mod tests {
    use super::{Does, Effects};
    use crate::nbt::Compound;

    #[test]
    fn they_wear_off_and_do_what_they_do_meanwhile() {
        let mut effects = Effects::default();
        effects.add("minecraft:poison".to_owned(), 0, 100);
        effects.add("minecraft:slowness".to_owned(), 1, 10);
        effects.add("minecraft:slowness".to_owned(), 0, 500);
        assert!((effects.speed() - 0.7).abs() < 1e-9);
        let mut file = Compound::default();
        effects.write(&mut file);
        let mut effects = Effects::read(&file);
        let does: Vec<_> = (0..200).flat_map(|_| effects.tick()).collect();
        assert_eq!(does, [Does::Poisons; 4]);
        assert_eq!(effects, Effects::default());
    }
}
