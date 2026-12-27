//! Other rules for the game: land where only operators in creative mode build,
//! falls that hurt half as much, fields that nobody can trample, and a calm chat.

use kubers_mod::kit::Paint;
use kubers_mod::prelude::*;
use serde::{Deserialize, Serialize};

/// Land that is safe, up to so many blocks around a place.
#[derive(Serialize, Deserialize)]
struct Land {
    middle: Place,
    around: i32,
}

/// Kept with the world.
static SAFE: Saved<Vec<Land>> = Saved::new("safe");

/// Whether a player may change something, and tells them when not.
fn may_build(player: &Player, place: Place) -> bool {
    let is_safe = SAFE.get().iter().any(|land| {
        let away = (place.x - land.middle.x, place.z - land.middle.z);
        away.0.abs() <= land.around && away.1.abs() <= land.around
    });
    let may = !is_safe || player.is_creative();
    if !may {
        player.show(&"This land is safe".red());
    }
    may
}

fn keep_blocks(e: &mut Breaking) {
    if !may_build(&e.player, e.place) {
        e.cancel();
    }
}

fn keep_free(e: &mut Placing) {
    if !may_build(&e.player, e.place) {
        e.cancel();
    }
}

/// `/protect 16`, where they stand. What a command gives is said to who used it, and
/// an `Err` in red.
fn protect(e: &mut Command) -> Result<String, String> {
    let around = e.words.trim().parse();
    let around = around.map_err(|_| "Write how far, such as /protect 16")?;
    let middle = e.player.place().ok_or("You are nowhere")?;
    SAFE.get().push(Land { middle, around });
    Ok("Nobody changes this land now".green())
}

fn soft_landing(e: &mut Hurt) {
    if e.cause == Cause::Fall && matches!(e.whom, Being::Player(_)) {
        e.half_hearts /= 2.0;
    }
}

/// Those who shout are heard as if they did not.
fn calm_down(e: &mut Chat) {
    if e.text.len() > 4 && e.text == e.text.to_uppercase() {
        e.text = e.text.to_lowercase();
    }
}

/// Asked before Minecraft turns a field back into dirt. It takes who did it, the
/// block, the world and the place. Nobody did it when the field is just dry.
fn keep_fields(call: &mut HookCall) {
    if !matches!(call.takes.first(), None | Some(Value::Nothing)) {
        call.cancel();
    }
}

/// Where the mod starts: says all that it changes about the game.
#[kubers_mod::main]
fn start(game: &mut Registry) {
    game.on(keep_blocks);
    game.on(keep_free);
    game.on(soft_landing);
    game.on(calm_down);
    game.command("protect", protect).operators_only();

    // Things that are there without this mod, of the game or of other mods.
    game.change(items::ENDER_PEARL).stack(64);
    game.change(items::ROTTEN_FLESH)
        .food(|it| it.hunger(6).saturation(4));
    game.change(blocks::OBSIDIAN).hardness(10).light(4); // it has 50 and none
    game.change(mobs::ZOMBIE)
        .health(30) // it has 20, in half hearts
        .drops([
            Loot::of(items::ROTTEN_FLESH).count(1..=2),
            Loot::of(items::EMERALD).chance(0.1),
        ]);
    game.remove_recipe("minecraft:tnt");

    // For all else there are hooks, in the methods of the game itself.
    game.hook(
        "net.minecraft.world.level.block.FarmlandBlock",
        "turnToDirt",
        keep_fields,
    );
}

#[cfg(test)]
mod tests {
    use kubers_mod::testing::Game;

    use super::*;

    #[test]
    fn nobody_changes_land_that_is_safe() {
        let mut game = Game::new(start);
        let middle = game.player().place().unwrap();
        game.use_command("/protect 16");
        assert!(!game.try_place(middle.offset(16, 5, 0), blocks::DIRT));
        assert!(game.try_place(middle.offset(17, 5, 0), blocks::DIRT));

        // It stays so when the world is opened again.
        middle.set_block(blocks::DIRT).unwrap();
        game.reopen();
        assert!(!game.try_break(middle));
        assert_eq!(middle.block(), Some(blocks::DIRT));
    }

    #[test]
    fn falls_hurt_half_as_much() {
        let mut game = Game::new(start);
        let player = Being::Player(game.player());
        assert_eq!(game.harm(player.clone(), 6.0, Cause::Fall, None), 3.0);
        assert_eq!(game.harm(player, 6.0, Cause::Lava, None), 6.0);
    }

    #[test]
    fn nobody_shouts() {
        let mut game = Game::new(start);
        assert_eq!(game.chat("HELLO THERE").unwrap(), "hello there");
        assert_eq!(game.chat("Hi Bob").unwrap(), "Hi Bob");
    }

    #[test]
    fn only_dry_fields_break() {
        let mut game = Game::new(start);
        let player = Value::Player(game.player());
        for (who, gives) in [(player, Some(Value::Nothing)), (Value::Nothing, None)] {
            let (_, answer) = game.call_hook(keep_fields, Value::Nothing, vec![who], None);
            assert_eq!(answer, gives);
        }
    }
}
