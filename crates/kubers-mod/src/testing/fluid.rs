//! The fluids in blocks of the small world.

use super::manifest::TankAbout;
use super::store::Held;
use super::store::moved;
use super::{Game, world};
use crate::{Direction, Fluid, FluidAmount, Place, Tank, WorldError};

impl Held {
    /// How much of a fluid still goes in a tank.
    fn room(&self, name: &str, about: &TankAbout, fluid: &Fluid) -> u32 {
        match self.tanks.get(name) {
            Some(there) if there.fluid == *fluid => about.holds - there.amount,
            Some(_) => 0,
            None => about.holds,
        }
    }

    fn there(&self, name: &str, fluid: &Fluid) -> u32 {
        let there = self.tanks.get(name).filter(|there| there.fluid == *fluid);
        there.map_or(0, |there| there.amount)
    }

    fn set(&mut self, name: &str, fluid: &Fluid, amount: u32) {
        if amount == 0 {
            self.tanks.remove(name);
        } else {
            let fluid = fluid.clone();
            self.tanks
                .insert(name.to_owned(), FluidAmount { fluid, amount });
        }
    }

    /// Puts in as much as fits, and gives how much that was.
    fn pour(&mut self, name: &str, about: &TankAbout, fluid: &Fluid, amount: u32) -> u32 {
        let poured = amount.min(self.room(name, about, fluid));
        if poured > 0 {
            self.set(name, fluid, self.there(name, fluid) + poured);
        }
        poured
    }

    /// Takes out as much as there is, and gives how much that was.
    fn draw(&mut self, name: &str, fluid: &Fluid, amount: u32) -> u32 {
        let there = self.there(name, fluid);
        let drawn = amount.min(there);
        if drawn > 0 {
            self.set(name, fluid, there - drawn);
        }
        drawn
    }
}

fn known(fluid: &Fluid) -> Result<(), WorldError> {
    let is_known = fluid.id().contains(':');
    is_known.then_some(()).ok_or(WorldError::UnknownName)
}

pub(crate) fn fluid(place: Place, tank: &str) -> Option<FluidAmount> {
    world(|world| world.own(place).ok()?.1.tanks.get(tank).cloned())
}

pub(crate) fn add_fluid(
    place: Place,
    tank: &str,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    known(fluid)?;
    world(|world| {
        let (about, held) = world.own(place)?;
        let about = about.tanks.get(tank).ok_or(WorldError::NotYours)?;
        if held.room(tank, about, fluid) < amount {
            return Err(WorldError::NoRoom);
        }
        held.pour(tank, about, fluid, amount);
        Ok(())
    })
}

pub(crate) fn use_fluid(
    place: Place,
    tank: &str,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    known(fluid)?;
    world(|world| {
        let (about, held) = world.own(place)?;
        about.tanks.get(tank).ok_or(WorldError::NotYours)?;
        if held.there(tank, fluid) < amount {
            return Err(WorldError::NotEnough);
        }
        held.draw(tank, fluid, amount);
        Ok(())
    })
}

/// Has all tanks of a block do their part, and gives how much was moved.
fn through_pipes(
    place: Place,
    amount: u32,
    does: impl Fn(&mut Held, &str, &TankAbout, u32) -> u32,
) -> u32 {
    world(|world| {
        let Some((about, held)) = world.held(place) else {
            return 0;
        };
        about.tanks.iter().fold(0, |moved, (name, about)| {
            moved + does(held, name, about, amount - moved)
        })
    })
}

pub(crate) fn offer_fluid(
    place: Place,
    _: Direction,
    fluid: &Fluid,
    amount: u32,
) -> Result<u32, WorldError> {
    known(fluid)?;
    Ok(through_pipes(place, amount, |held, name, about, left| {
        if about.rules.lets_pipes_in(fluid.id()) {
            held.pour(name, about, fluid, left)
        } else {
            0
        }
    }))
}

pub(crate) fn request_fluid(
    place: Place,
    _: Direction,
    fluid: &Fluid,
    amount: u32,
) -> Result<u32, WorldError> {
    known(fluid)?;
    Ok(through_pipes(place, amount, |held, name, about, left| {
        if about.rules.lets_pipes_out() {
            held.draw(name, fluid, left)
        } else {
            0
        }
    }))
}

/// Fluids.
impl Game {
    /// The player with buckets, or a pipe, puts a fluid in a tank of one of the
    /// mod's blocks, as much as fits and may go there. Gives how much that was,
    /// in thousandths of a [`BUCKET`](crate::BUCKET).
    pub fn pour(&mut self, tank: &Tank, fluid: impl Into<Fluid>, amount: u32) -> u32 {
        let fluid = fluid.into();
        move_fluid(tank, |held, about| {
            if about.rules.is_for(fluid.id()) {
                held.pour(tank.name, about, &fluid, amount)
            } else {
                0
            }
        })
    }

    /// The player with buckets, or a pipe, takes a fluid out of a tank of one of
    /// the mod's blocks. Gives how much that was.
    pub fn draw(&mut self, tank: &Tank, fluid: impl Into<Fluid>, amount: u32) -> u32 {
        let fluid = fluid.into();
        move_fluid(tank, |held, _| held.draw(tank.name, &fluid, amount))
    }
}

/// Does something with one of the tanks there are, by hand or by pipe.
fn move_fluid(tank: &Tank, does: impl FnOnce(&mut Held, &TankAbout) -> u32) -> u32 {
    let Some(place) = tank.place else {
        return 0;
    };
    let much = world(|world| {
        let (about, held) = world.own(place).ok()?;
        Some(does(held, about.tanks.get(tank.name)?))
    });
    moved(place, much.unwrap_or(0))
}
