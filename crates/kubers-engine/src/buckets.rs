//! Buckets, which players fill and empty in the world and at the tanks of mods'
//! blocks.

use kubers_core::KrsUse;

use crate::bytes::Place;
use crate::fluids::{Liquid, WATER};
use crate::holder::Chest;
use crate::session::Session;
use crate::shapes::Shape;
use crate::show::{self, Of};
use crate::sight::{direction, target};
use crate::stack::Stack;

/// How much is in one.
const BUCKET: i32 = 1000;
const EMPTY: &str = "minecraft:bucket";

impl Session<'_> {
    /// Fills or empties a bucket at a block with tanks, and gives whether that
    /// went.
    pub(crate) fn use_bucket(&self, place: Place, is_other_hand: bool) -> bool {
        let shared = self.shared;
        let Some(held) = self.held_item(is_other_hand) else {
            return false;
        };
        let is_empty = held == EMPTY;
        let fluids = shared.catalog.states.fluids();
        if !is_empty && !fluids.iter().any(|it| it.bucket == held) {
            return false;
        }
        let Some(chest) = shared.world.chest(place) else {
            return false;
        };
        let done = if is_empty {
            self.fill_bucket(&chest)
        } else {
            self.empty_bucket(&chest, held)
        };
        let Some((new, sound)) = done else {
            return false;
        };
        shared.note_filled(&chest);
        self.get_bucket(new);
        self.tell_sound(place, sound);
        true
    }

    /// Those who build freely keep what they hold, and get the other once.
    fn get_bucket(&self, item: &str) {
        let catalog = &self.shared.catalog;
        if let Some(item) = catalog.known("item", item) {
            self.player.with_items(&catalog.numbers, |items| {
                if items.count(item) == 0 {
                    items.give(&Stack::plain(item, 1), catalog.stack(item));
                }
            });
        }
    }

    fn tell_sound(&self, place: Place, sound: &str) {
        const HEARD: f64 = 16.0;
        let catalog = &self.shared.catalog;
        if let Some(sound) = catalog.known("sound_event", sound) {
            let sound = show::sound(place, sound, Of::Blocks, &catalog.numbers);
            self.shared.players.tell_near(place, HEARD, &sound);
        }
    }

    /// Fills or empties a bucket where the player looks.
    pub(crate) fn use_bucket_in_world(&self, is_other_hand: bool, [yaw, pitch]: [f32; 2]) {
        /// How high eyes are, also of those who sneak, and how far they reach who
        /// build freely.
        const EYES: [f64; 2] = [1.62, 1.27];
        const REACH: f64 = 5.0;
        let (world, states) = (&self.shared.world, &self.shared.catalog.states);
        let Some(held) = self.held_item(is_other_hand) else {
            return;
        };
        let fluid = states.fluids().iter().position(|it| it.bucket == held);
        if fluid.is_none() && held != EMPTY {
            return;
        }
        let spot = self.player.spot();
        let eyes = EYES[usize::from(self.player.is_sneaking())];
        let shape = |place| {
            let state = world.get_seen(place)?;
            // Only an empty one gets hold of what flows from there.
            let is_there = |it: &Liquid| fluid.is_none() && it.is_alone && it.is_source;
            match states.liquid(state).filter(is_there) {
                Some(_) => Some(Shape::up_to(14)),
                None => states.shape(state),
            }
        };
        let eyes = [spot.x, spot.y + eyes, spot.z];
        let Some((place, side)) = target(eyes, direction(yaw, pitch), REACH, shape) else {
            return;
        };
        match fluid {
            Some(fluid) => self.pour(fluid, place, side),
            None => self.scoop(place),
        }
    }

    fn scoop(&self, place: Place) {
        let states = &self.shared.catalog.states;
        let mut fluid = None;
        let is_done = self.shared.change(place, 0, |old| {
            let there = states.liquid(old).filter(|it| it.is_source)?;
            fluid = Some(there.fluid);
            if there.is_alone {
                Some(0)
            } else {
                states.waterlogged(old, false)
            }
        });
        if let Some(fluid) = fluid.filter(|_| is_done) {
            let fluid = &states.fluids()[fluid];
            self.get_bucket(&fluid.bucket);
            self.tell_sound(place, fluid.sounds()[0]);
        }
    }

    /// Pours a fluid into a block that takes water, or beside it.
    fn pour(&self, fluid: usize, against: Place, side: usize) {
        let (shared, states) = (self.shared, &self.shared.catalog.states);
        let into = |old| states.waterlogged(old, true).filter(|_| fluid == WATER);
        let mut place = against;
        let mut is_done = !self.player.is_sneaking() && shared.change(place, 0, into);
        if !is_done {
            place = against.beside()[side];
            let mut washed = None;
            is_done = shared.change(place, 0, |old| {
                if !states.is_washed(old) {
                    return into(old);
                }
                washed = Some(old);
                Some(states.form_of(Some(Liquid::source(fluid))))
            });
            let washed = washed.filter(|old| is_done && states.liquid(*old).is_none());
            if let Some(old) = washed {
                shared.leave(place, old);
            }
        }
        if is_done {
            self.tell_sound(place, states.fluids()[fluid].sounds()[1]);
        }
    }

    /// Gives the item that comes of it, and how that sounds.
    fn fill_bucket(&self, chest: &Chest) -> Option<(&str, &'static str)> {
        let catalog = &self.shared.catalog;
        chest.with_works(|works| {
            works.tanks.iter_mut().find_map(|tank| {
                let mut fluids = catalog.states.fluids().iter();
                let of = fluids.find(|it| catalog.is_called("fluid", tank.fluid, &it.name))?;
                (tank.amount >= BUCKET).then(|| tank.drain(BUCKET))?;
                Some((&*of.bucket, of.sounds()[0]))
            })
        })?
    }

    fn empty_bucket(&self, chest: &Chest, held: &str) -> Option<(&'static str, &'static str)> {
        let catalog = &self.shared.catalog;
        let machine = chest.holder.as_machine()?;
        let mut fluids = catalog.states.fluids().iter();
        let of = fluids.find(|it| it.bucket == held)?;
        let what = (catalog.known("fluid", &of.name)?, BUCKET);
        chest.with_works(|works| {
            // All of it or nothing.
            let before = works.tanks.clone();
            let poured = works.pour_in(machine, what, catalog, KrsUse::lets_players_in);
            if poured < BUCKET {
                works.tanks = before;
                return None;
            }
            Some((EMPTY, of.sounds()[1]))
        })?
    }
}
