//! What the small world asks the mod before something happens.

use super::{AIR, Game, at, player, world};
use crate::{
    Being, Block, Breaking, Cause, Chat, HookCall, Hurt, MobKind, Place, Placing, Spawning, Using,
    Value, dispatch,
};

fn is_own(block: &Block) -> bool {
    !block.id().starts_with("minecraft:")
}

/// Questions.
impl Game {
    /// The player goes about breaking the block that is there, of the mod or not.
    /// Gives whether the mod let them.
    pub fn try_break(&mut self, place: Place) -> bool {
        let block = at(place);
        let mut e = Breaking {
            block: block.clone(),
            place,
            player: player(),
            is_cancelled: false,
        };
        dispatch::handlers().raise(&mut e);
        if !e.is_cancelled && is_own(&block) {
            self.break_block(place);
        } else if !e.is_cancelled {
            world(|world| world.put(place, &AIR));
        }
        !e.is_cancelled
    }

    /// The player goes about placing a block, of the mod or not. Gives whether the
    /// mod let them.
    pub fn try_place(&mut self, place: Place, block: impl Into<Block>) -> bool {
        let block = block.into();
        let mut e = Placing {
            block: block.clone(),
            place,
            player: player(),
            is_cancelled: false,
        };
        dispatch::handlers().raise(&mut e);
        if !e.is_cancelled && is_own(&block) {
            self.place_block(place, block);
        } else if !e.is_cancelled {
            world(|world| world.put(place, &block));
        }
        !e.is_cancelled
    }

    /// The player goes about using the block that is there, of the mod or not.
    /// Gives whether the mod let them.
    pub fn try_use(&mut self, place: Place) -> bool {
        let block = at(place);
        let mut e = Using {
            block: block.clone(),
            place,
            player: player(),
            is_cancelled: false,
        };
        dispatch::handlers().raise(&mut e);
        if !e.is_cancelled && is_own(&block) {
            self.use_block(place);
        }
        !e.is_cancelled
    }

    /// The game goes about bringing a creature by itself. Gives whether the mod
    /// let it.
    pub fn try_spawn(&mut self, kind: MobKind, place: Place) -> bool {
        let mut e = Spawning {
            kind,
            place,
            is_cancelled: false,
        };
        dispatch::handlers().raise(&mut e);
        !e.is_cancelled
    }

    /// Something is about to hurt someone, who may be the [`player`](Self::player).
    /// Gives how many half hearts the mod makes of it. Nobody loses them here.
    pub fn harm(&mut self, whom: Being, half_hearts: f32, cause: Cause, by: Option<Being>) -> f32 {
        let place = match &whom {
            Being::Player(player) => player.place(),
            Being::Mob(mob) => mob.place(),
        };
        let mut e = Hurt {
            whom,
            place: place.unwrap_or(Place { x: 0, y: 64, z: 0 }),
            half_hearts,
            cause,
            by,
        };
        dispatch::handlers().raise(&mut e);
        e.half_hearts
    }

    /// The player says something. Gives what all get to read.
    pub fn chat(&mut self, text: &str) -> Option<String> {
        let mut e = Chat {
            text: text.to_owned(),
            player: player(),
            is_cancelled: false,
        };
        dispatch::handlers().raise(&mut e);
        (!e.is_cancelled).then_some(e.text)
    }

    /// The game calls a method that the mod has a hook in, by the function that was
    /// given to [`Registry::hook`](crate::Registry::hook). It belongs to `this` and
    /// takes these. A hook at its end gets what it `gives` as well. Gives the call,
    /// and what the method gives because of the hook, if it is up to that.
    pub fn call_hook(
        &mut self,
        ask: impl Fn(&mut HookCall),
        this: Value,
        takes: Vec<Value>,
        gives: Option<Value>,
    ) -> (HookCall, Option<Value>) {
        let mut call = HookCall {
            this,
            takes,
            gives,
            answer: None,
        };
        ask(&mut call);
        let answer = call.answer.clone();
        (call, answer)
    }
}
