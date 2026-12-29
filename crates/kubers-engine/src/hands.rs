//! What players do with their hands: break blocks, place them and use them, and
//! use items. Mods have a say in all of that.

use kubers_core::KrsQuestion;

use crate::bytes::{Malformed, Place, Put, Take};
use crate::chunk::State;
use crate::frame::{frame, packet};
use crate::items::Items;
use crate::mods::{ByPlayer, Event};
use crate::session::Session;
use crate::show;
use crate::stack::Stack;
use crate::states::FACING;

/// How far away a block may be that a player reaches, with some to spare for a
/// slow connection.
const REACH: f64 = 7.0;
/// How many ticks it takes until throwing something is forgotten, and how many of
/// them there may be.
const THROW: u32 = 20;
const THROWS: u32 = 1480;
/// Ticks that it takes to eat something.
const MEAL: u64 = 32;

/// Something that a player is eating.
#[derive(Debug)]
pub(crate) struct Eating {
    item: String,
    is_other_hand: bool,
    /// The tick when they are done.
    until: u64,
}

impl Session<'_> {
    /// Does what a game calls an action: digging, and what the keys for items do.
    pub(crate) async fn act(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        /// What a game says when a player begins with a block, which is all that
        /// it takes here, gives up on it and is done with it.
        const BEGINS: i32 = 0;
        const DIGS: std::ops::RangeInclusive<i32> = 0..=2;
        const DROPS_ALL: i32 = 3;
        const DROPS_ONE: i32 = 4;
        const LETS_GO: i32 = 5;
        const SWAPS_HANDS: i32 = 6;
        let action = packet.var()?;
        let place = packet.place()?;
        packet.byte()?;
        let number = packet.var()?;
        match action {
            DROPS_ALL | DROPS_ONE => {
                let dropped = self.player.items().drop_held(action == DROPS_ALL);
                self.throw(dropped);
            }
            LETS_GO => self.eating = None,
            SWAPS_HANDS => {
                let numbers = &self.shared.catalog.numbers;
                self.player.with_items(numbers, Items::swap_hands);
                self.eating = None;
            }
            _ if DIGS.contains(&action) => {
                let is_done = action == BEGINS && self.reaches(place) && self.dig(place).await;
                self.answer(number, (!is_done).then_some(place));
            }
            _ => {}
        }
        Ok(())
    }

    /// Throws items away, for others to take up.
    pub(crate) fn throw(&mut self, stack: Option<Stack>) {
        let catalog = &self.shared.catalog;
        // A game may name what is not there.
        let is_known = |stack: &Stack| catalog.item(stack.item).is_some();
        let Some(stack) = stack.filter(is_known) else {
            return;
        };
        // As with the game's own server, too many too fast are just gone.
        if self.thrown >= THROWS {
            return;
        }
        self.thrown += THROW;
        let count = stack.count.min(catalog.stack(stack.item));
        let spot = self.player.spot();
        self.shared
            .ground
            .throw(stack.of(count), &spot, self.player.uuid);
    }

    async fn dig(&self, place: Place) -> bool {
        let (shared, player) = (self.shared, &self.player);
        let Some(old) = shared.world.get(place) else {
            return false;
        };
        let block = shared.catalog.states.block(old);
        let event = || Event::by(ByPlayer::MayBreak, block, place, player);
        if shared.mods.are_against(KrsQuestion::Break, event).await {
            return false;
        }
        if let Some(item) = self.held_item(false)
            && let Some(whom) = shared.mods.owner(item)
        {
            let event = Event::item_mined(item, block, place, player);
            shared.mods.tell(whom, event, player).await;
        }
        if let Some(whom) = shared.mods.owner(block) {
            let event = Event::by(ByPlayer::Broken, block, place, player);
            shared.mods.tell(whom, event, player).await;
        }
        // Not what a mod or somebody else has put there meanwhile.
        let is_same = |there| shared.catalog.states.block(there) == block;
        shared.change(place, 0, |there| is_same(there).then_some(0))
    }

    /// Uses a block, or what is in the hand on it.
    pub(crate) async fn use_on(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let is_other_hand = packet.var()? != 0;
        let against = packet.place()?;
        let side = usize::try_from(packet.var()?).map_err(|_| Malformed)?;
        let place = *against.beside().get(side).ok_or(Malformed)?;
        for _ in 0..3 {
            packet.float()?;
        }
        packet.flag()?;
        packet.flag()?;
        let number = packet.var()?;
        // Only what the player sees is there to do something with.
        let there = self.shared.world.get(against).filter(|it| *it != 0);
        let is_done = match there {
            Some(there) if self.reaches(against) => {
                self.use_block(there, against, is_other_hand).await
                    || self.build(place, is_other_hand).await
            }
            _ => false,
        };
        self.answer(number, (!is_done).then_some(place));
        Ok(())
    }

    /// Gives whether that is all that comes of it.
    async fn use_block(&self, there: State, place: Place, is_other_hand: bool) -> bool {
        let (shared, player) = (self.shared, &self.player);
        let block = shared.catalog.states.block(there);
        let event = || Event::by(ByPlayer::MayUse, block, place, player);
        if shared.mods.are_against(KrsQuestion::Use, event).await {
            return true;
        }
        // Those who sneak with something in their hands mean that.
        let means_item = player.is_sneaking() && {
            let items = player.items();
            items.held().is_some() || items.in_other_hand().is_some()
        };
        if !means_item
            && !is_other_hand
            && let Some(whom) = shared.mods.owner(block)
        {
            let event = Event::by(ByPlayer::Used, block, place, player);
            if shared.mods.tell(whom, event, player).await {
                return true;
            }
        }
        self.use_held(is_other_hand, Some(place)).await
    }

    /// Has a mod do what its item does, and gives whether it did anything.
    async fn use_held(&self, is_other_hand: bool, place: Option<Place>) -> bool {
        let (shared, player) = (self.shared, &self.player);
        let Some(item) = self.held_item(is_other_hand) else {
            return false;
        };
        let is_usable = shared.mods.item(item).is_some_and(|it| it.is_usable);
        let Some(whom) = shared.mods.owner(item).filter(|_| is_usable) else {
            return false;
        };
        let event = Event::item_used(item, player, place);
        shared.mods.tell(whom, event, player).await
    }

    async fn build(&self, place: Place, is_other_hand: bool) -> bool {
        let (shared, player) = (self.shared, &self.player);
        let states = &shared.catalog.states;
        let item = {
            let items = player.items();
            let stack = if is_other_hand {
                items.in_other_hand()
            } else {
                items.held()
            };
            stack.map(|stack| stack.item)
        };
        let Some(new) = item.and_then(|item| shared.catalog.placed_by(item)) else {
            return false;
        };
        let new = self.turned(new);
        let block = states.block(new);
        let event = || Event::by(ByPlayer::MayPlace, block, place, player);
        if shared.mods.are_against(KrsQuestion::Place, event).await {
            return false;
        }
        let is_free = |state| state == 0 || states.is_fluid(state);
        let is_done = shared.change(place, 0, |old| is_free(old).then_some(new));
        if is_done && let Some(whom) = shared.mods.owner(block) {
            let event = Event::by(ByPlayer::Placed, block, place, player);
            shared.mods.tell(whom, event, player).await;
        }
        is_done
    }

    /// Uses what is in the hand, on no block.
    pub(crate) async fn use_item(&mut self, packet: &mut Take<'_>) -> Result<(), Malformed> {
        let is_other_hand = packet.var()? != 0;
        let number = packet.var()?;
        if !self.use_held(is_other_hand, None).await
            && let Some(item) = self.held_item(is_other_hand)
            && self.shared.mods.item(item).is_some_and(|it| it.is_food)
        {
            self.eating = Some(Eating {
                item: item.to_owned(),
                is_other_hand,
                until: self.tick + MEAL,
            });
        }
        self.answer(number, None);
        Ok(())
    }

    /// Goes on eating, if the player is.
    pub(crate) async fn eat(&mut self) {
        let is_done = |eating: &mut Eating| eating.until <= self.tick;
        if let Some(eaten) = self.eating.take_if(is_done)
            // Not what was put away meanwhile.
            && let Some(item) = self.held_item(eaten.is_other_hand)
            && item == eaten.item
            && let Some(whom) = self.shared.mods.owner(item)
        {
            let numbers = &self.shared.catalog.numbers;
            self.player.outbox.send(show::eaten(numbers));
            let event = Event::item_eaten(item, &self.player);
            self.shared.mods.tell(whom, event, &self.player).await;
        }
    }

    /// The name of what is in a hand.
    fn held_item(&self, is_other_hand: bool) -> Option<&str> {
        let items = self.player.items();
        let stack = if is_other_hand {
            items.in_other_hand()
        } else {
            items.held()
        };
        self.shared.catalog.item(stack?.item)
    }

    /// The form that a block of a mod is placed in, with its front to the player.
    /// Those of the game have rules of their own, and stay as they usually are.
    fn turned(&self, block: State) -> State {
        let states = &self.shared.catalog.states;
        if !states.is_of_a_mod(block) {
            return block;
        }
        // From the south on, over the west.
        let front = match self.player.spot().yaw.rem_euclid(360.0) {
            45.0..135.0 => "east",
            135.0..225.0 => "south",
            225.0..315.0 => "west",
            _ => "north",
        };
        states.with(block, FACING, front).unwrap_or(block)
    }

    fn reaches(&self, place: Place) -> bool {
        const EYES: f64 = 1.62;
        let mut eyes = self.player.spot();
        eyes.y += EYES;
        eyes.distance(place) <= REACH
    }

    /// Tells the game that the server is done with what it did, and what is
    /// there really when that came to nothing.
    fn answer(&self, number: i32, undone: Option<Place>) {
        let world = &self.shared.world;
        if let Some((place, state)) = undone.and_then(|place| Some((place, world.get(place)?))) {
            self.player.outbox.send(world.tell_block(place, state));
        }
        let mut packet = packet(self.shared.catalog.numbers.play_to.block_changed_ack);
        packet.var(number);
        self.player.outbox.send(frame(&packet));
    }
}
