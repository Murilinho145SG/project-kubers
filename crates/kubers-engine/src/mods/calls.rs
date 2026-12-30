//! What programs can call, by name. The other half is `host.rs` in `kubers-mod`,
//! which writes the same down in the same order.

use std::collections::BTreeMap;

use super::program::Host;
use super::reach::{self, Reach};
use super::stores::Moved;
use super::wire::{Reader, Writer, Wrong};

/// Takes what a program wrote down, for a number.
pub(super) type Call = fn(&mut Host, &mut Reader<'_>) -> Result<i32, Wrong>;

/// Says that there is none.
const NONE: i32 = -1;

impl Host {
    fn reach(&self) -> Result<&Reach, Wrong> {
        const EARLY: Wrong = Wrong("there is no world yet while mods start");
        self.reach.as_ref().ok_or(EARLY)
    }

    /// Keeps bytes for the program to fetch, and gives how many they are.
    fn answer(&mut self, bytes: Vec<u8>) -> i32 {
        self.reply = bytes;
        i32::try_from(self.reply.len()).unwrap_or(NONE)
    }

    fn answer_text(&mut self, text: Option<String>) -> i32 {
        text.map_or(NONE, |text| self.answer(text.into_bytes()))
    }
}

/// Finds a call. One that is not there keeps a program from starting.
pub(super) fn find(name: &str) -> Option<Call> {
    own(name)
        .or_else(|| of_world(name))
        .or_else(|| of_stores(name))
        .or_else(|| of_players(name))
        .or_else(|| of_mobs(name))
        .or_else(|| of_what_is_missing(name))
}

/// Those that need no world.
fn own(name: &str) -> Option<Call> {
    Some(match name {
        "answer_" => |host, request| {
            host.answered = request.0.to_vec();
            Ok(reach::DONE)
        },
        "log_" => |host, request| {
            host.log.push(request.text()?.to_owned());
            Ok(reach::DONE)
        },
        "panicked_" => |host, request| {
            host.panic = Some(request.text()?.to_owned());
            Ok(reach::DONE)
        },
        "random_" => |_, _| Ok(reach::random()),
        _ => return None,
    })
}

fn of_world(name: &str) -> Option<Call> {
    Some(match name {
        "announce_" => |host, request| {
            host.reach()?.announce(request.text()?);
            Ok(reach::DONE)
        },
        "now_" => |host, _| {
            let now = host.reach()?.now();
            Ok(host.answer(now.to_le_bytes().to_vec()))
        },
        "dimension_" => |host, _| Ok(host.answer(b"minecraft:overworld".to_vec())),
        "is_day_" => |host, _| Ok(host.reach()?.is_day().into()),
        // The sky is always clear.
        "is_raining_" => |_, _| Ok(0),
        "players_" => |host, _| {
            let players = host.reach()?.players();
            let all = players.iter().fold(Writer::default(), |all, player| {
                all.who(player.uuid, &player.name)
            });
            Ok(host.answer(all.0))
        },
        "block_at_" => |host, request| {
            let block = host.reach()?.block_at(request.place()?);
            Ok(host.answer_text(block))
        },
        "set_block_" => {
            |host, request| Ok(host.reach()?.set_block(request.place()?, request.text()?))
        }
        "wake_after_" => |host, request| {
            Ok(host
                .reach()?
                .wake_after(request.place()?, request.number()?))
        },
        "play_sound_" => {
            |host, request| Ok(host.reach()?.play_sound(request.place()?, request.text()?))
        }
        "look_at_" => |host, request| {
            let look = host.reach()?.look_at(request.place()?);
            Ok(host.answer_text(look))
        },
        "set_look_" => {
            |host, request| Ok(host.reach()?.set_look(request.place()?, request.text()?))
        }
        "front_" => |host, request| Ok(host.reach()?.front(request.place()?).unwrap_or(NONE)),
        "is_powered_" => |host, request| Ok(host.reach()?.is_powered(request.place()?).into()),
        "light_" => |host, request| Ok(host.reach()?.light(request.place()?)),
        "break_block_" => |host, request| {
            let place = request.place()?;
            Ok(host.reach()?.break_block(place, request.number()? != 0))
        },
        "drop_item_" => |host, request| {
            let (place, item) = (request.place()?, request.text()?);
            Ok(host.reach()?.drop_item(place, item, request.number()?))
        },
        "particles_" => |host, request| {
            let (place, kind) = (request.place()?, request.text()?);
            Ok(host.reach()?.particles(place, kind, request.number()?))
        },
        _ => return None,
    })
}

/// What blocks hold, and the screens that show it. All sides of what the engine
/// has are alike.
fn of_stores(name: &str) -> Option<Call> {
    Some(match name {
        "contents_" => |host, request| {
            let contents = host.reach()?.contents(request.place()?, request.text()?);
            Ok(contents.map_or(NONE, |contents| host.answer(contents)))
        },
        "insert_" => |host, request| change_slots(host, request, true),
        "extract_" => |host, request| change_slots(host, request, false),
        "offer_item_" => |host, request| {
            let (place, _side) = (request.place()?, request.number()?);
            Ok(host.reach()?.move_items(place, moved(request, true)?))
        },
        "request_item_" => |host, request| {
            let (place, _side) = (request.place()?, request.number()?);
            Ok(host.reach()?.move_items(place, moved(request, false)?))
        },
        "energy_" => |host, request| Ok(host.reach()?.energy(request.place()?).unwrap_or(NONE)),
        "add_energy_" => |host, request| {
            Ok(host
                .reach()?
                .add_energy(request.place()?, request.number()?))
        },
        "use_energy_" => |host, request| {
            Ok(host
                .reach()?
                .use_energy(request.place()?, request.number()?))
        },
        "offer_energy_" => |host, request| {
            let (place, _side) = (request.place()?, request.number()?);
            Ok(host.reach()?.offer_energy(place, request.number()?))
        },
        "in_tank_" => |host, request| {
            let there = host.reach()?.in_tank(request.place()?, request.text()?);
            Ok(there.map_or(NONE, |there| host.answer(there)))
        },
        "fill_tank_" => |host, request| change_tank(host, request, true),
        "drain_tank_" => |host, request| change_tank(host, request, false),
        "offer_fluid_" => |host, request| {
            let (place, _side) = (request.place()?, request.number()?);
            Ok(host.reach()?.move_fluid(place, moved(request, true)?))
        },
        "request_fluid_" => |host, request| {
            let (place, _side) = (request.place()?, request.number()?);
            Ok(host.reach()?.move_fluid(place, moved(request, false)?))
        },
        "set_bar_" => |host, request| {
            let (place, bar) = (request.place()?, request.text()?);
            Ok(host.reach()?.set_bar(place, bar, request.number()?))
        },
        "set_text_" => |host, request| {
            let (place, text) = (request.place()?, request.text()?);
            Ok(host.reach()?.set_text(place, text, request.text()?))
        },
        "open_block_" => |host, request| {
            let (player, place) = (request.id()?, request.place()?);
            Ok(host.reach()?.open_block(player, place))
        },
        "open_screen_" => |host, request| {
            let (player, screen) = (request.id()?, request.text()?);
            let mut texts = BTreeMap::new();
            for _ in 0..request.number()? {
                texts.insert(request.text()?.to_owned(), request.text()?.to_owned());
            }
            Ok(host.reach()?.open_screen(player, screen, texts))
        },
        _ => return None,
    })
}

/// Reads what is to be moved, and how much of it.
fn moved<'a>(request: &mut Reader<'a>, is_put_in: bool) -> Result<Moved<'a>, Wrong> {
    Ok(Moved {
        name: request.text()?,
        // Below zero it would do the opposite.
        count: request.number()?.max(0),
        is_put_in,
    })
}

fn change_slots(host: &Host, request: &mut Reader<'_>, is_put_in: bool) -> Result<i32, Wrong> {
    let (place, slots) = (request.place()?, request.text()?);
    let moved = moved(request, is_put_in)?;
    Ok(host.reach()?.change_slots(place, slots, moved))
}

fn change_tank(host: &Host, request: &mut Reader<'_>, is_put_in: bool) -> Result<i32, Wrong> {
    let (place, tank) = (request.place()?, request.text()?);
    let moved = moved(request, is_put_in)?;
    Ok(host.reach()?.change_tank(place, tank, moved))
}

fn of_players(name: &str) -> Option<Call> {
    Some(match name {
        "say_" => |host, request| {
            host.reach()?.say(request.id()?, request.text()?);
            Ok(reach::DONE)
        },
        "show_" => |host, request| {
            host.reach()?.show(request.id()?, request.text()?);
            Ok(reach::DONE)
        },
        "title_" => |host, request| {
            host.reach()?
                .title(request.id()?, request.text()?, request.text()?);
            Ok(reach::DONE)
        },
        "player_place_" => |host, request| {
            let place = host.reach()?.place_of(request.id()?);
            Ok(place.map_or(NONE, |place| host.answer(Writer::default().place(place).0)))
        },
        "teleport_" => |host, request| Ok(host.reach()?.teleport(request.id()?, request.place()?)),
        "is_sneaking_" => |host, request| Ok(host.reach()?.is_sneaking(request.id()?).into()),
        // Everyone builds freely, and so cannot be hurt, has no need of
        // experience, and wears nothing out.
        "is_creative_" => |host, request| Ok(host.reach()?.is_there(request.id()?).into()),
        "health_" => |host, request| {
            const WHOLE: f32 = 20.0;
            let is_there = host.reach()?.is_there(request.id()?);
            Ok(if is_there { WHOLE } else { 0.0 }.to_bits().cast_signed())
        },
        "heal_" | "hurt_" | "experience_" | "wear_held_" => |_, _| Ok(reach::DONE),
        "effect_" => |host, request| {
            let (player, effect) = (request.id()?, request.text()?);
            let (seconds, strength) = (request.number()?, request.number()?);
            Ok(host.reach()?.effect(player, effect, seconds, strength))
        },
        "held_" => |host, request| {
            let held = host.reach()?.held(request.id()?);
            Ok(host.answer_text(held))
        },
        "count_" => |host, request| Ok(host.reach()?.count(request.id()?, request.text()?)),
        "give_" => |host, request| {
            let (player, item) = (request.id()?, request.text()?);
            Ok(host.reach()?.give(player, item, request.number()?))
        },
        "take_" => |host, request| {
            let (player, item) = (request.id()?, request.text()?);
            Ok(host.reach()?.take(player, item, request.number()?))
        },
        "wears_" => |host, request| {
            let (player, item) = (request.id()?, request.text()?);
            Ok(host.reach()?.wears(player, item).into())
        },
        _ => return None,
    })
}

/// Creatures. Those of the game itself are not there yet.
fn of_mobs(name: &str) -> Option<Call> {
    Some(match name {
        "mobs_near_" => |host, request| {
            let (place, within) = (request.place()?, request.decimal()?);
            let near = host.reach()?.mobs_near(place, within, request.text()?);
            Ok(host.answer(near))
        },
        "summon_" => |host, request| {
            let summoned = host.reach()?.summon(request.place()?, request.text()?);
            Ok(summoned.map_or_else(|why| -why, |mob| host.answer(mob)))
        },
        "mob_place_" => |host, request| {
            let place = host.reach()?.mob_place(request.id()?);
            Ok(place.map_or(NONE, |place| host.answer(place)))
        },
        "mob_health_" => |host, request| {
            let health = host.reach()?.mob_health(request.id()?);
            Ok(health.to_bits().cast_signed())
        },
        "heal_mob_" => {
            |host, request| Ok(host.reach()?.heal_mob(request.id()?, request.decimal()?))
        }
        "hurt_mob_" => {
            |host, request| Ok(host.reach()?.hurt_mob(request.id()?, request.decimal()?))
        }
        "mob_effect_" => |host, request| {
            let (mob, effect) = (request.id()?, request.text()?);
            let (seconds, strength) = (request.number()?, request.number()?);
            Ok(host.reach()?.affect_mob(mob, effect, seconds, strength))
        },
        "walk_mob_" => |host, request| {
            let (mob, place) = (request.id()?, request.place()?);
            Ok(host.reach()?.walk_mob(mob, place, request.decimal()?))
        },
        "move_mob_" => |host, request| Ok(host.reach()?.move_mob(request.id()?, request.place()?)),
        "mob_attack_" => {
            |host, request| Ok(host.reach()?.attack_with_mob(request.id()?, request.id()?))
        }
        "calm_mob_" => |host, request| Ok(host.reach()?.calm_mob(request.id()?)),
        "name_mob_" => |host, request| Ok(host.reach()?.name_mob(request.id()?, request.text()?)),
        "play_mob_" => |host, request| Ok(host.reach()?.play_mob(request.id()?, request.text()?)),
        "remove_mob_" => |host, request| Ok(host.reach()?.remove_mob(request.id()?)),
        _ => return None,
    })
}

/// What the engine does not have yet. Each says so in the way that the game does
/// when there is nothing to be had, and the owner is told once.
fn of_what_is_missing(name: &str) -> Option<Call> {
    Some(match name {
        "command_" => |host, _| {
            host.reach()?.lacks("the game's commands");
            let why = "this server does not have the game's commands yet";
            Ok(host.answer(why.into()))
        },
        "explode_" => |host, _| {
            host.reach()?.lacks("explosions");
            Ok(reach::OUT_OF_REACH)
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::find;

    /// Read from where mods have them from, so that none is ever forgotten.
    #[test]
    fn all_that_mods_can_call_is_there() {
        let host = include_str!("../../../kubers-mod/src/host.rs");
        let (_, calls) = host.split_once("    calls! {").unwrap();
        let (calls, _) = calls.split_once('}').unwrap();
        let fluids = include_str!("../../../kubers-mod/src/host/game/fluid.rs");
        let (_, fluids) = fluids.split_once("calls! {").unwrap();
        let (fluids, _) = fluids.split_once('}').unwrap();
        let all: Vec<_> = calls
            .split_whitespace()
            .chain(fluids.split_whitespace())
            .collect();
        assert!(all.len() > 70, "{all:?}");
        for name in all {
            assert!(find(name).is_some(), "{name}");
        }
    }
}
