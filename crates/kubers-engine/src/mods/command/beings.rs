//! Commands that do something to players, creatures and what lies around.

use std::sync::Arc;

use super::whom::{One, Takes, Whom};
use super::words::{Position, Words};
use super::{Fault, Source};
use crate::catalog::{Catalog, with_origin};
use crate::mobs::Cause;
use crate::mods::reach::{DONE, MOST_STACKS, Reach};
use crate::players::Player;
use crate::show;
use crate::stack::Stack;

/// A command of this kind, by what there is to do.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ToBeing {
    Give {
        item: i32,
        count: i32,
    },
    /// Takes no more than `most` of what `item` is the name of, or all there is.
    Clear {
        item: Option<String>,
        most: Option<i32>,
    },
    Teleport(To),
    Effect {
        name: String,
        level: i32,
        ticks: i32,
    },
    /// Ends one effect, or all.
    Calm(Option<String>),
    Damage {
        amount: f32,
        cause: Cause,
    },
    Kill,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum To {
    There(Position, Option<[Angle; 2]>),
    Whom(Whom),
}

/// An angle, which may be told from the one that there is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Angle {
    is_from_there: bool,
    angle: f32,
}

/// Whom it is done to, which is whoever runs it when nobody is named.
pub(super) type Target = Option<Whom>;

fn item(words: &mut Words<'_>, catalog: &Catalog) -> Result<i32, Fault> {
    words.next()?;
    let start = words.at();
    let name = words.name()?;
    let says = || format!("Unknown item '{name}'");
    let item = catalog.known("item", &name);
    let item = item.ok_or_else(|| words.fault_at(start, says()))?;
    is_plain(words)?;
    Ok(item)
}

/// What is special about an item cannot be told yet.
fn is_plain(words: &Words<'_>) -> Result<(), Fault> {
    if words.rest().starts_with(['[', '{']) {
        return Err(Fault::missing("items with something special about them"));
    }
    Ok(())
}

/// The next word, which has to be the name of something in one of the game's lists.
fn known(words: &mut Words<'_>, registry: &str, catalog: &Catalog) -> Result<String, Fault> {
    words.next()?;
    let name = words.name()?;
    if catalog.known(registry, &name).is_none() {
        let says = format!("Can't find element '{name}' of type 'minecraft:{registry}'");
        return Err(words.fault(says));
    }
    Ok(name)
}

pub(super) fn give(words: &mut Words<'_>, catalog: &Catalog) -> Result<(Target, ToBeing), Fault> {
    let whom = Whom::read(words, Takes::Players, catalog)?;
    let item = item(words, catalog)?;
    let count = if words.has_more() {
        words.whole_in([1, i32::MAX])?
    } else {
        1
    };
    Ok((Some(whom), ToBeing::Give { item, count }))
}

pub(super) fn clear(words: &mut Words<'_>, catalog: &Catalog) -> Result<(Target, ToBeing), Fault> {
    let mut whom = None;
    let (mut item, mut most) = (None, None);
    if words.has_more() {
        whom = Some(Whom::read(words, Takes::Players, catalog)?);
    }
    if words.has_more() {
        words.next()?;
        let start = words.at();
        // All items there are.
        if !words.skip('*') {
            let is_group = words.skip('#');
            let name = words.name()?;
            if !is_group && catalog.known("item", &name).is_none() {
                return Err(words.fault_at(start, format!("Unknown item '{name}'")));
            }
            item = Some(format!("{}{name}", if is_group { "#" } else { "" }));
        }
        is_plain(words)?;
    }
    if words.has_more() {
        most = Some(words.whole_in([0, i32::MAX])?);
    }
    Ok((whom, ToBeing::Clear { item, most }))
}

fn angle(words: &mut Words<'_>) -> Result<Angle, Fault> {
    words.next()?;
    let is_from_there = words.skip('~');
    let is_alone = is_from_there && (!words.has_more() || words.rest().starts_with(' '));
    #[expect(clippy::cast_possible_truncation, reason = "it is an angle")]
    let angle = if is_alone {
        0.0
    } else {
        words.decimal()? as f32
    };
    Ok(Angle {
        is_from_there,
        angle,
    })
}

pub(super) fn teleport(
    words: &mut Words<'_>,
    catalog: &Catalog,
) -> Result<(Target, ToBeing), Fault> {
    if words.is_position() {
        let to = To::There(words.position()?, None);
        return Ok((None, ToBeing::Teleport(to)));
    }
    // Whether it goes there or is moved shows only by what comes next.
    let mut ahead = words.clone();
    let first = Whom::read(&mut ahead, Takes::All, catalog)?;
    if !ahead.has_more() {
        let to = To::Whom(Whom::read(words, Takes::One, catalog)?);
        return Ok((None, ToBeing::Teleport(to)));
    }
    *words = ahead;
    let to = if words.is_position() {
        let position = words.position()?;
        if words.skip_word("facing") {
            return Err(Fault::missing("teleport with facing"));
        }
        let look = words.has_more();
        let look = look
            .then(|| Ok([angle(words)?, angle(words)?]))
            .transpose()?;
        To::There(position, look)
    } else {
        To::Whom(Whom::read(words, Takes::One, catalog)?)
    };
    Ok((Some(first), ToBeing::Teleport(to)))
}

pub(super) fn effect(words: &mut Words<'_>, catalog: &Catalog) -> Result<(Target, ToBeing), Fault> {
    const LONGEST: i32 = 1_000_000;
    const FOR_GOOD: i32 = -1;
    let gives = words.one_of(&[("give", true), ("clear", false)])?;
    if !gives {
        let mut whom = None;
        if words.has_more() {
            whom = Some(Whom::read(words, Takes::All, catalog)?);
        }
        let name = words.has_more();
        let name = name.then(|| known(words, "mob_effect", catalog));
        return Ok((whom, ToBeing::Calm(name.transpose()?)));
    }
    let whom = Whom::read(words, Takes::All, catalog)?;
    let name = known(words, "mob_effect", catalog)?;
    let ticks = if words.skip_word("infinite") {
        FOR_GOOD
    } else if words.has_more() {
        words.whole_in([1, LONGEST])? * 20
    } else {
        30 * 20
    };
    let mut level = 0;
    if words.has_more() {
        level = words.whole_in([0, 255])?;
    }
    if words.has_more() {
        // Whether its particles are hidden, which is not much to see anyway.
        words.one_of(&[("true", ()), ("false", ())])?;
    }
    Ok((Some(whom), ToBeing::Effect { name, level, ticks }))
}

pub(super) fn damage(words: &mut Words<'_>, catalog: &Catalog) -> Result<(Target, ToBeing), Fault> {
    let whom = Whom::read(words, Takes::One, catalog)?;
    let amount = words.float_in([0.0, f32::MAX])?;
    let mut cause = Cause::Generic;
    if words.has_more() {
        let name = known(words, "damage_type", catalog)?;
        let missing = || Fault::missing(&format!("damage by {name}"));
        cause = Cause::named(&name).ok_or_else(missing)?;
    }
    if words.has_more() {
        return Err(Fault::missing("damage that comes from somebody"));
    }
    Ok((Some(whom), ToBeing::Damage { amount, cause }))
}

pub(super) fn kill(words: &mut Words<'_>, catalog: &Catalog) -> Result<(Target, ToBeing), Fault> {
    let whom = words.has_more();
    let whom = whom.then(|| Whom::read(words, Takes::All, catalog));
    Ok((whom.transpose()?, ToBeing::Kill))
}

impl Reach {
    pub(super) fn run_to_being(
        &self,
        whom: &Target,
        does: &ToBeing,
        source: &Source,
    ) -> Result<(), Fault> {
        match does {
            ToBeing::Give { item, count } => {
                self.give_all(&self.players_of(whom, source)?, *item, *count)
            }
            ToBeing::Clear { item, most } => {
                self.clear_all(&self.players_of(whom, source)?, item.as_deref(), *most)
            }
            ToBeing::Teleport(to) => {
                let all = self.beings_of(whom, source)?;
                self.teleport_all(all, to, source)
            }
            ToBeing::Effect { name, level, ticks } => {
                let all = self.beings_of(whom, source)?;
                let give = |one: &One| match one {
                    One::Player(player) => self.affect_player(player, name, *level, *ticks),
                    One::Mob(mob) => self.affect_mob_for(mob.uuid, name, *level, *ticks) == DONE,
                    One::Item(..) => false,
                };
                // All of them, not only the first.
                let is_done = all.iter().filter(|it| give(it)).count() > 0;
                let fault = || {
                    Fault::new(
                        "Unable to apply this effect (target is either immune to effects, or \
                         has something stronger)",
                    )
                };
                is_done.then_some(()).ok_or_else(fault)
            }
            ToBeing::Calm(name) => self.calm_all(&self.beings_of(whom, source)?, name.as_deref()),
            ToBeing::Damage { amount, cause } => {
                let all = self.beings_of(whom, source)?;
                let hurt = |one: &One| match one {
                    One::Mob(mob) => self.hurt_mob_by(mob.uuid, *amount, *cause) == DONE,
                    // Who builds freely cannot be hurt.
                    One::Player(_) | One::Item(..) => false,
                };
                let is_done = all.iter().any(hurt);
                let fault = || Fault::new("Target is invulnerable to the given damage type");
                is_done.then_some(()).ok_or_else(fault)
            }
            ToBeing::Kill => self.kill_all(&self.beings_of(whom, source)?),
        }
    }

    fn players_of(&self, whom: &Target, source: &Source) -> Result<Vec<Arc<Player>>, Fault> {
        match (whom, &source.who) {
            (Some(whom), _) => whom.players(self, source),
            (None, Some(One::Player(player))) => Ok(vec![Arc::clone(player)]),
            (None, _) => Err(Fault::new("A player is required to run this command here")),
        }
    }

    fn beings_of(&self, whom: &Target, source: &Source) -> Result<Vec<One>, Fault> {
        match (whom, &source.who) {
            (Some(whom), _) => whom.some(self, source),
            (None, Some(who)) => Ok(vec![who.clone()]),
            (None, None) => Err(Fault::new("An entity is required to run this command here")),
        }
    }

    fn give_all(&self, players: &[Arc<Player>], item: i32, count: i32) -> Result<(), Fault> {
        let catalog = &self.shared.catalog;
        let stack = catalog.stack(item);
        let most = stack * MOST_STACKS;
        if count > most {
            let name = catalog.item(item).unwrap_or_default();
            return Err(Fault::new(format!("Can't give more than {most} of {name}")));
        }
        for player in players {
            let left = player.with_items(&catalog.numbers, |items| {
                items.give_some(&Stack::plain(item, count), stack)
            });
            // There is no room for these.
            for stack in catalog.in_stacks(item, left) {
                self.shared
                    .ground
                    .spill(&stack, player.spot().place(), None);
            }
        }
        Ok(())
    }

    fn clear_all(
        &self,
        players: &[Arc<Player>],
        name: Option<&str>,
        most: Option<i32>,
    ) -> Result<(), Fault> {
        let catalog = &self.shared.catalog;
        let is_it = |item| name.is_none_or(|name| catalog.is_called("item", item, name));
        let mut count = 0_i32;
        for player in players {
            let cleared = player.with_items(&catalog.numbers, |items| match most {
                // Only counts them.
                Some(0) => items.count_all(is_it),
                _ => items.take_some(is_it, most.unwrap_or(i32::MAX)),
            });
            count = count.saturating_add(cleared);
        }
        if count > 0 {
            return Ok(());
        }
        Err(Fault::new(match players {
            [player] => format!("No items were found on player {}", player.name),
            _ => format!("No items were found on {} players", players.len()),
        }))
    }

    fn teleport_all(&self, all: Vec<One>, to: &To, source: &Source) -> Result<(), Fault> {
        let (at, look) = match to {
            To::There(at, look) => (at.from(source.at), *look),
            To::Whom(whom) => {
                let found = whom.some(self, source)?;
                (found[0].at(), None)
            }
        };
        let mut is_done = true;
        for one in all {
            is_done &= match one {
                One::Player(player) => {
                    let spot = player.spot();
                    let look = look.map_or([spot.yaw, spot.pitch], |[yaw, pitch]| {
                        let turned = |to: Angle, from: f32| {
                            to.angle + if to.is_from_there { from } else { 0.0 }
                        };
                        [
                            turned(yaw, spot.yaw),
                            turned(pitch, spot.pitch).clamp(-90.0, 90.0),
                        ]
                    });
                    self.put_player(&player, at, look)
                }
                One::Mob(mob) => self.put_mob(mob.uuid, at),
                One::Item(..) => return Err(Fault::missing("teleport for items")),
            };
        }
        let fault = || Fault::new("Invalid position for teleport");
        is_done.then_some(()).ok_or_else(fault)
    }

    fn calm_all(&self, all: &[One], name: Option<&str>) -> Result<(), Fault> {
        let catalog = &self.shared.catalog;
        let numbers = &catalog.numbers;
        let effects: Vec<i32> = match name {
            Some(name) => catalog.known("mob_effect", name).into_iter().collect(),
            None => catalog.all("mob_effect").iter().map(|it| it.0).collect(),
        };
        let mut is_done = false;
        for one in all {
            is_done |= match one {
                One::Mob(mob) => self.shared.mobs.end_effects(mob.uuid, name),
                // Only their game knows which ones they have.
                One::Player(player) => {
                    player.outbox.send(show::effects_over(&effects, numbers));
                    true
                }
                One::Item(..) => false,
            };
        }
        let fault = || {
            Fault::new(match name {
                Some(_) => "Target doesn't have the requested effect",
                None => "Target has no effects to remove",
            })
        };
        is_done.then_some(()).ok_or_else(fault)
    }

    fn kill_all(&self, all: &[One]) -> Result<(), Fault> {
        let mut items = Vec::new();
        let mut is_player_there = false;
        for one in all {
            match one {
                One::Player(_) => is_player_there = true,
                One::Mob(mob) => {
                    self.hurt_mob_by(mob.uuid, f32::MAX, Cause::Kill);
                }
                One::Item(id, _) => items.push(*id),
            }
        }
        self.shared.ground.remove(&items);
        if is_player_there {
            return Err(Fault::missing("players who die"));
        }
        Ok(())
    }

    pub(super) fn run_summon(
        &self,
        name: &str,
        at: Position,
        source: &Source,
    ) -> Result<(), Fault> {
        let (shared, at) = (&self.shared, at.from(source.at));
        let kind = shared.catalog.kind(&with_origin(name));
        let missing = || Fault::missing("the game's own creatures and things");
        let kind = kind.ok_or_else(missing)?;
        if self.is_reached(at) {
            shared.mobs.bring(kind, at, false);
            return Ok(());
        }
        Err(Fault::new("Invalid position for summon"))
    }
}
