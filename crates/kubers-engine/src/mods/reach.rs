//! What programs reach of the world and its players. What changes something
//! answers with one of the numbers here, which `kubers-mod` knows too.

use std::sync::Arc;

use crate::bytes::Place;
use crate::catalog::with_origin;
use crate::chance::Chance;
use crate::chunk::State;
use crate::mobs::middle;
use crate::players::{Player, Spot, whole};
use crate::server::Shared;
use crate::show::{self, Cloud, Of};
use crate::stack::Stack;
use crate::states::{FACING, LOOK};
use crate::waits::Waiter;

pub(super) const DONE: i32 = 0;
/// The game has nothing of that name.
pub(super) const UNKNOWN_NAME: i32 = 1;
/// Nobody sees the place, or the player has left.
pub(super) const OUT_OF_REACH: i32 = 2;
/// The block is not one of the mod's, or has no such look.
pub(super) const NOT_YOURS: i32 = 3;
/// The player does not have that many.
pub(super) const NOT_ENOUGH: i32 = 4;
/// It is more than the game gives at once.
const TOO_MANY: i32 = 5;
/// As many stacks as the game's own command gives.
pub(super) const MOST_STACKS: i32 = 100;
pub(super) const NO_ROOM: i32 = 6;

/// How far a sound is heard, and the pieces of a broken block are seen.
pub(super) const HEARD: f64 = 16.0;
pub(super) const SEEN: f64 = 64.0;
/// How far from its middle the world goes.
const EDGE: f64 = 30_000_000.0;

/// The world, for one of the mods.
#[derive(Debug)]
pub(super) struct Reach {
    pub(super) shared: Arc<Shared>,
    /// Which one it is.
    pub(super) me: usize,
    /// How many doings of mods led to what it is being told. What it does comes
    /// one after that.
    pub(super) chain: u32,
}

/// Any number at all.
pub(super) fn random() -> i32 {
    // Java's are no secret either.
    let [a, b, c, d, ..] = Chance::new().number().to_be_bytes();
    i32::from_be_bytes([a, b, c, d])
}

impl Reach {
    pub(super) fn state(&self, place: Place) -> Option<State> {
        self.shared.world.get_seen(place)
    }

    fn change(&self, place: Place, new: State) {
        self.shared.change(place, self.chain + 1, |_| Some(new));
    }

    pub(super) fn player(&self, id: u128) -> Option<Arc<Player>> {
        self.shared.players.find(id)
    }

    pub(super) fn is_mine(&self, state: State) -> bool {
        self.shared
            .mods
            .owner(self.shared.catalog.states.block(state))
            == Some(self.me)
    }

    /// Tells the owner once that the mod wants something that is missing.
    pub(super) fn lacks(&self, what: &'static str) {
        self.shared
            .mods
            .lacks(self.me, what, self.shared.settings.note);
    }

    pub(super) fn announce(&self, text: &str) {
        self.shared.players.tell_all(&self.shared.say(text));
    }

    pub(super) fn now(&self) -> u64 {
        self.shared.world.now()
    }

    pub(super) fn is_day(&self) -> bool {
        /// When it is too dark outside for creatures that shun the light.
        const NIGHT: std::ops::RangeInclusive<i32> = 12_542..=23_459;
        !NIGHT.contains(&(self.shared.world.clock.time_of_day() % 24_000))
    }

    pub(super) fn players(&self) -> Vec<Arc<Player>> {
        self.shared.players.all()
    }

    pub(super) fn block_at(&self, place: Place) -> Option<String> {
        let state = self.state(place)?;
        Some(self.shared.catalog.states.block(state).to_owned())
    }

    pub(super) fn set_block(&self, place: Place, name: &str) -> i32 {
        let states = &self.shared.catalog.states;
        let Some(new) = states.usual(&with_origin(name)) else {
            return UNKNOWN_NAME;
        };
        if self.state(place).is_none() {
            return OUT_OF_REACH;
        }
        self.change(place, new);
        DONE
    }

    pub(super) fn wake_after(&self, place: Place, ticks: i32) -> i32 {
        match self.state(place) {
            None => OUT_OF_REACH,
            Some(state) if !self.is_mine(state) => NOT_YOURS,
            Some(state) => {
                let block = self.shared.catalog.states.block(state);
                let ticks = u64::try_from(ticks).unwrap_or_default().max(1);
                let block = Waiter::Block(block.to_owned());
                self.shared.world.wait(place, block, ticks);
                DONE
            }
        }
    }

    pub(super) fn play_sound(&self, place: Place, name: &str) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(sound) = catalog.known("sound_event", name) else {
            return UNKNOWN_NAME;
        };
        if self.state(place).is_none() {
            return OUT_OF_REACH;
        }
        let sound = show::sound(place, sound, Of::Blocks, &catalog.numbers);
        self.shared.players.tell_near(place, HEARD, &sound);
        DONE
    }

    pub(super) fn look_at(&self, place: Place) -> Option<String> {
        let states = &self.shared.catalog.states;
        let state = self.state(place).filter(|it| states.is_of_a_mod(*it))?;
        states.name(state)?.properties.get(LOOK).cloned()
    }

    pub(super) fn set_look(&self, place: Place, look: &str) -> i32 {
        let Some(old) = self.state(place) else {
            return OUT_OF_REACH;
        };
        let states = &self.shared.catalog.states;
        let new = states.with(old, LOOK, look).filter(|_| self.is_mine(old));
        let Some(new) = new else {
            return NOT_YOURS;
        };
        // Whatever else is there by now stays.
        self.shared
            .change(place, self.chain + 1, |there| (there == old).then_some(new));
        DONE
    }

    /// By the game's order of the six ways.
    pub(super) fn front(&self, place: Place) -> Option<i32> {
        let states = &self.shared.catalog.states;
        let state = self.state(place)?;
        // Those that can face up and down too do not count.
        if states.with(state, FACING, "up").is_some() {
            return None;
        }
        match states.name(state)?.properties.get(FACING)?.as_str() {
            "north" => Some(2),
            "south" => Some(3),
            "west" => Some(4),
            "east" => Some(5),
            _ => None,
        }
    }

    /// Whether something right beside it gives power to all sides. Redstone does
    /// not carry any yet.
    pub(super) fn is_powered(&self, place: Place) -> bool {
        let gives = |state| {
            let Some(named) = self.shared.catalog.states.name(state) else {
                return false;
            };
            let block = named.block.as_str();
            block == "minecraft:redstone_block"
                || named
                    .properties
                    .get("powered")
                    .is_some_and(|is| is == "true")
                    && (block == "minecraft:lever"
                        || block.ends_with("_button")
                        || block.ends_with("_pressure_plate"))
        };
        let mut beside = place.beside().into_iter();
        beside.any(|place| self.state(place).is_some_and(gives))
    }

    /// Under the open sky it is as light as the day, and elsewhere dark: the
    /// engine does not work out how light spreads.
    pub(super) fn light(&self, place: Place) -> i32 {
        if self.state(place).is_none() || place.y < self.shared.world.top(place) {
            0
        } else if self.is_day() {
            15
        } else {
            4
        }
    }

    pub(super) fn break_block(&self, place: Place, drops: bool) -> i32 {
        let Some(old) = self.state(place) else {
            return OUT_OF_REACH;
        };
        if old != 0 {
            self.change(place, 0);
            if drops {
                self.shared.leave(place, old);
            }
            let broken = show::broken(place, old, &self.shared.catalog.numbers);
            self.shared.players.tell_near(place, SEEN, &broken);
        }
        DONE
    }

    pub(super) fn explode(&self, place: Place, power: f32) -> i32 {
        /// What mods are told that more is taken for.
        const MOST: f32 = 16.0;
        if self.state(place).is_none() {
            return OUT_OF_REACH;
        }
        let power = if power.is_nan() { 0.0 } else { power };
        let power = power.clamp(0.0, MOST);
        self.shared.explode(place, power, self.chain + 1);
        DONE
    }

    pub(super) fn drop_item(&self, place: Place, name: &str, count: i32) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(item) = catalog.known("item", name) else {
            return UNKNOWN_NAME;
        };
        if self.state(place).is_none() {
            return OUT_OF_REACH;
        }
        if count > catalog.stack(item) * MOST_STACKS {
            return TOO_MANY;
        }
        for stack in catalog.in_stacks(item, count) {
            self.shared.ground.spill(&stack, place, None);
        }
        DONE
    }

    /// The number of particles that need nothing but a place.
    pub(super) fn plain_particle(&self, name: &str) -> Option<i32> {
        /// These need to be told more, such as a color.
        const OTHERS: [&str; 18] = [
            "block",
            "block_crumble",
            "block_marker",
            "dragon_breath",
            "dust",
            "dust_color_transition",
            "dust_pillar",
            "effect",
            "entity_effect",
            "falling_dust",
            "flash",
            "instant_effect",
            "item",
            "sculk_charge",
            "shriek",
            "tinted_leaves",
            "trail",
            "vibration",
        ];
        let plain = name.strip_prefix("minecraft:").unwrap_or(name);
        let kind = self.shared.catalog.known("particle_type", name);
        kind.filter(|_| !OTHERS.contains(&plain))
    }

    pub(super) fn particles(&self, place: Place, name: &str, count: i32) -> i32 {
        const MOST: i32 = 1000;
        let catalog = &self.shared.catalog;
        let Some(kind) = self.plain_particle(name) else {
            return UNKNOWN_NAME;
        };
        if self.state(place).is_none() {
            return OUT_OF_REACH;
        }
        // For the game, none at all means something else.
        if count > 0 {
            let cloud = Cloud {
                at: [place.x, place.y, place.z].map(|at| f64::from(at) + 0.5),
                around: [0.35; 3],
                speed: 0.02,
                count: count.min(MOST),
                kind,
                is_forced: false,
            };
            let cloud = show::cloud(&cloud, &catalog.numbers);
            self.shared.players.tell_near(place, SEEN / 2.0, &cloud);
        }
        DONE
    }

    pub(super) fn say(&self, player: u128, text: &str) {
        if let Some(player) = self.player(player) {
            player.outbox.send(self.shared.say(text));
        }
    }

    pub(super) fn show(&self, player: u128, text: &str) {
        if let Some(player) = self.player(player) {
            let shown = show::above_hand(text, &self.shared.catalog.numbers);
            player.outbox.send(shown);
        }
    }

    pub(super) fn title(&self, player: u128, text: &str, below: &str) {
        if let Some(player) = self.player(player) {
            let title = show::title(text, below, &self.shared.catalog.numbers);
            player.outbox.send(title);
        }
    }

    pub(super) fn is_there(&self, player: u128) -> bool {
        self.player(player).is_some()
    }

    pub(super) fn place_of(&self, player: u128) -> Option<Place> {
        Some(self.player(player)?.spot().place())
    }

    pub(super) fn teleport(&self, player: u128, place: Place) -> i32 {
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        let spot = player.spot();
        if self.put_player(&player, middle(place), [spot.yaw, spot.pitch]) {
            DONE
        } else {
            OUT_OF_REACH
        }
    }

    /// Whether that is in the world.
    fn is_inside([x, y, z]: [f64; 3]) -> bool {
        let is_inside = |at: f64| (-EDGE..EDGE).contains(&at);
        let feet = [x, y, z].map(whole);
        let feet = Place {
            x: feet[0],
            y: feet[1],
            z: feet[2],
        };
        is_inside(x) && is_inside(z) && feet.is_in_height()
    }

    /// Whether somebody sees that spot.
    pub(super) fn is_reached(&self, at: [f64; 3]) -> bool {
        let [x, y, z] = at.map(whole);
        Self::is_inside(at) && self.state(Place { x, y, z }).is_some()
    }

    /// Gives whether that is in the world.
    pub(super) fn put_player(&self, player: &Player, at: [f64; 3], [yaw, pitch]: [f32; 2]) -> bool {
        let is_inside = Self::is_inside(at);
        if is_inside {
            let [x, y, z] = at;
            let spot = Spot {
                x,
                y,
                z,
                yaw,
                pitch,
                ..player.spot()
            };
            player.put(spot, &self.shared.catalog.numbers);
        }
        is_inside
    }

    pub(super) fn is_sneaking(&self, player: u128) -> bool {
        self.player(player).is_some_and(|it| it.is_sneaking())
    }

    pub(super) fn effect(&self, player: u128, name: &str, seconds: i32, strength: i32) -> i32 {
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        // The game counts from 0 on.
        let level = (strength - 1).max(0);
        if self.affect_player(&player, name, level, seconds.saturating_mul(20)) {
            DONE
        } else {
            UNKNOWN_NAME
        }
    }

    /// Gives whether there is such an effect.
    pub(super) fn affect_player(
        &self,
        player: &Player,
        name: &str,
        level: i32,
        ticks: i32,
    ) -> bool {
        let catalog = &self.shared.catalog;
        let effect = catalog.known("mob_effect", name);
        if let Some(effect) = effect {
            let given = show::effect(effect, level, ticks, &catalog.numbers);
            player.outbox.send(given);
        }
        effect.is_some()
    }

    pub(super) fn held(&self, player: u128) -> Option<String> {
        let item = self.player(player)?.items().held()?.item;
        self.shared.catalog.item(item).map(str::to_owned)
    }

    pub(super) fn count(&self, player: u128, name: &str) -> i32 {
        let item = self.shared.catalog.known("item", name);
        let count = |item| Some(self.player(player)?.items().count(item));
        item.and_then(count).unwrap_or(0)
    }

    pub(super) fn give(&self, player: u128, name: &str, count: i32) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(item) = catalog.known("item", name) else {
            return UNKNOWN_NAME;
        };
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        let stack = catalog.stack(item);
        if count > stack * MOST_STACKS {
            return TOO_MANY;
        }
        let is_given = player.with_items(&catalog.numbers, |items| {
            items.give(&Stack::plain(item, count), stack)
        });
        if is_given { DONE } else { NO_ROOM }
    }

    pub(super) fn take(&self, player: u128, name: &str, count: i32) -> i32 {
        let catalog = &self.shared.catalog;
        let Some(item) = catalog.known("item", name) else {
            return UNKNOWN_NAME;
        };
        let Some(player) = self.player(player) else {
            return OUT_OF_REACH;
        };
        let is_taken = player.with_items(&catalog.numbers, |items| items.take(item, count));
        if is_taken { DONE } else { NOT_ENOUGH }
    }

    /// `name` is that of an item, or of a group of them after a `#`.
    pub(super) fn wears(&self, player: u128, name: &str) -> bool {
        let catalog = &self.shared.catalog;
        let is_it = |item| catalog.is_called("item", item, name);
        self.player(player)
            .is_some_and(|player| player.items().worn().any(is_it))
    }
}
