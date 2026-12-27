//! Other rules for the game: land where only operators in creative mode build,
//! falls that hurt half as much, fields that nobody can trample, and a calm chat.

use kubers_mod::kit::Paint;
use kubers_mod::{
    Being, BlockBreak, BlockPlace, ChatLine, CommandUse, Harm, HookAnswer, HookCall, Mod, Place,
    Player, Value, names, recall, register, remember,
};
use serde::{Deserialize, Serialize};

// Gives hooks::FIELD_BREAKS and all else that mod.toml has.
names!();

/// The land that is safe, up to so many blocks around a place.
#[derive(Serialize, Deserialize)]
struct Land {
    middle: Place,
    around: i32,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Rules {
    safe: Vec<Land>,
}

impl Rules {
    /// Whether a player may change something, and tells them when not.
    fn may_build(&self, player: &Player, place: Place) -> bool {
        let is_safe = self.safe.iter().any(|land| {
            let away = (place.x - land.middle.x, place.z - land.middle.z);
            away.0.abs() <= land.around && away.1.abs() <= land.around
        });
        let may = !is_safe || player.is_creative();
        if !may {
            player.show(&"This land is safe".red());
        }
        may
    }
}

impl Mod for Rules {
    fn start() -> Self {
        Self::default()
    }

    fn save(&self) -> Vec<u8> {
        remember(self)
    }

    fn load(&mut self, saved: &[u8]) {
        *self = recall(saved);
    }

    fn command_used(&mut self, used: CommandUse) {
        let (Some(middle), Ok(around)) = (used.player.place(), used.words.trim().parse()) else {
            used.player.say("Write how far, such as /protect 16");
            return;
        };
        self.safe.push(Land { middle, around });
        used.player.say(&"Nobody changes this land now".green());
    }

    fn may_break(&mut self, broken: BlockBreak) -> bool {
        self.may_build(&broken.player, broken.place)
    }

    fn may_place(&mut self, placed: BlockPlace) -> bool {
        self.may_build(&placed.player, placed.place)
    }

    fn hurting(&mut self, harm: Harm) -> f32 {
        let is_fall = harm.cause == "minecraft:fall";
        match harm.whom {
            Being::Player(_) if is_fall => harm.half_hearts / 2.0,
            _ => harm.half_hearts,
        }
    }

    /// Those who shout are heard as if they did not.
    fn chat(&mut self, line: ChatLine) -> Option<String> {
        let is_loud = line.text.len() > 4 && line.text == line.text.to_uppercase();
        Some(if is_loud {
            line.text.to_lowercase()
        } else {
            line.text
        })
    }

    fn hooked(&mut self, call: HookCall) -> HookAnswer {
        // It takes who did it, the block, the world and the place. Nobody did
        // it when the field is just dry.
        let is_trampled = !matches!(call.takes.first(), None | Some(Value::Nothing));
        if call.hook == hooks::FIELD_BREAKS && is_trampled {
            return HookAnswer::Give(Value::Nothing);
        }
        HookAnswer::GoOn
    }
}

register!(Rules);

#[cfg(test)]
mod tests {
    use kubers_mod::Block;
    use kubers_mod::testing::Game;

    use super::*;

    const DIRT: Block = Block::named("minecraft:dirt");

    #[test]
    fn nobody_changes_land_that_is_safe() {
        let mut game = Game::<Rules>::new();
        let middle = game.player().place().unwrap();
        game.use_command("/protect 16");
        assert!(!game.try_place(middle.offset(16, 5, 0), &DIRT));
        assert!(game.try_place(middle.offset(17, 5, 0), &DIRT));

        // It stays so when the world is opened again.
        middle.set_block(&DIRT).unwrap();
        game.reopen();
        assert!(!game.try_break(middle));
        assert_eq!(middle.block(), Some(DIRT));
    }

    #[test]
    fn falls_hurt_half_as_much() {
        let mut game = Game::<Rules>::new();
        let player = Being::Player(game.player());
        let fall = game.harm(player.clone(), 6.0, "minecraft:fall", None);
        let lava = game.harm(player, 6.0, "minecraft:lava", None);
        assert!(fall < 3.1 && lava > 5.9);
    }

    #[test]
    fn nobody_shouts() {
        let mut game = Game::<Rules>::new();
        assert_eq!(game.chat("HELLO THERE").unwrap(), "hello there");
        assert_eq!(game.chat("Hi Bob").unwrap(), "Hi Bob");
    }

    #[test]
    fn only_dry_fields_break() {
        let mut game = Game::<Rules>::new();
        let player = Value::Player(game.player());
        for (who, answer) in [
            (player, HookAnswer::Give(Value::Nothing)),
            (Value::Nothing, HookAnswer::GoOn),
        ] {
            let hook = hooks::FIELD_BREAKS;
            assert_eq!(game.call_hook(&hook, Value::Nothing, vec![who], None), answer);
        }
    }
}
