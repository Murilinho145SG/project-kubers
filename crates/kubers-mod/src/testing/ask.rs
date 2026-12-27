//! What the small world asks the mod before something happens. `asks` in
//! `mod.toml` has to have the question for the mod to be asked, as in the game.

use super::{AIR, Game, at, player, world};
use crate::{
    Being, Block, BlockBreak, BlockPlace, BlockUse, ChatLine, Harm, Hook, HookAnswer, HookCall,
    MobKind, MobSpawn, Mod, Place, Value,
};

fn asks(what: &str) -> bool {
    world(|world| world.about.asks.iter().any(|asked| asked == what))
}

fn is_own(block: &Block) -> bool {
    !block.id().starts_with("minecraft:")
}

/// Questions.
impl<M: Mod> Game<M> {
    /// The player goes about breaking the block that is there, of the mod or not.
    /// Gives whether the mod let them.
    pub fn try_break(&mut self, place: Place) -> bool {
        let block = at(place);
        let may = !asks("break")
            || self.made.may_break(BlockBreak {
                block: block.clone(),
                place,
                player: player(),
            });
        if may && is_own(&block) {
            self.break_block(place);
        } else if may {
            world(|world| world.put(place, &AIR));
        }
        may
    }

    /// The player goes about placing a block, of the mod or not. Gives whether the
    /// mod let them.
    pub fn try_place(&mut self, place: Place, block: &Block) -> bool {
        let may = !asks("place")
            || self.made.may_place(BlockPlace {
                block: block.clone(),
                place,
                player: player(),
            });
        if may && is_own(block) {
            self.place_block(place, block);
        } else if may {
            world(|world| world.put(place, block));
        }
        may
    }

    /// The player goes about using the block that is there, of the mod or not.
    /// Gives whether the mod let them.
    pub fn try_use(&mut self, place: Place) -> bool {
        let block = at(place);
        let may = !asks("use")
            || self.made.may_use(BlockUse {
                block: block.clone(),
                place,
                player: player(),
            });
        if may && is_own(&block) {
            self.use_block(place);
        }
        may
    }

    /// The game goes about bringing a creature by itself. Gives whether the mod
    /// let it.
    pub fn try_spawn(&mut self, kind: &MobKind, place: Place) -> bool {
        let kind = kind.clone();
        !asks("spawn") || self.made.may_spawn(MobSpawn { kind, place })
    }

    /// Something is about to hurt someone, who may be the [`player`](Self::player).
    /// Gives how many half hearts the mod makes of it. Nobody loses them here.
    pub fn harm(&mut self, whom: Being, half_hearts: f32, cause: &str, by: Option<Being>) -> f32 {
        let place = match &whom {
            Being::Player(player) => player.place(),
            Being::Mob(mob) => mob.place(),
        };
        if !asks("hurt") {
            return half_hearts;
        }
        self.made.hurting(Harm {
            whom,
            place: place.unwrap_or(Place { x: 0, y: 64, z: 0 }),
            half_hearts,
            cause: cause.to_owned(),
            by,
        })
    }

    /// The player says something. Gives what all get to read.
    pub fn chat(&mut self, text: &str) -> Option<String> {
        let text = text.to_owned();
        if !asks("chat") {
            return Some(text);
        }
        let player = player();
        self.made.chat(ChatLine { text, player })
    }

    /// The game calls a method that the mod has a hook in, which belongs to `this`
    /// and takes these. A hook at its end gets what it `gives` as well.
    pub fn call_hook(
        &mut self,
        hook: &Hook,
        this: Value,
        takes: Vec<Value>,
        gives: Option<Value>,
    ) -> HookAnswer {
        self.made.hooked(HookCall {
            hook: hook.clone(),
            this,
            takes,
            gives,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Game;
    use crate::{Being, Block, BlockBreak, ChatLine, Harm, Mod, Place};

    struct Peace;

    impl Mod for Peace {
        fn start() -> Self {
            Self
        }

        fn may_break(&mut self, broken: BlockBreak) -> bool {
            broken.block.id() != "minecraft:bedrock"
        }

        fn hurting(&mut self, harm: Harm) -> f32 {
            harm.half_hearts / 2.0
        }

        fn chat(&mut self, line: ChatLine) -> Option<String> {
            (!line.text.is_empty()).then(|| line.text.to_uppercase())
        }
    }

    #[test]
    fn only_what_the_manifest_asks_is_asked() {
        let place = Place { x: 0, y: 64, z: 0 };
        for (asks, may) in [("[]", true), ("[\"break\", \"hurt\", \"chat\"]", false)] {
            let mut game = Game::<Peace>::with_manifest(&format!("id = \"peace\"\nasks = {asks}"));
            place
                .set_block(&Block::named("minecraft:bedrock"))
                .expect("it is within reach");
            assert_eq!(game.try_break(place), may);
            let whom = Being::Player(game.player());
            let left = game.harm(whom, 4.0, "minecraft:fall", None);
            assert!((left - if may { 4.0 } else { 2.0 }).abs() < f32::EPSILON);
            assert_eq!(
                game.chat("hi").as_deref(),
                Some(if may { "hi" } else { "HI" })
            );
        }
    }
}
