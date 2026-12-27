//! The fluids in blocks of the small world.

use super::manifest::TankAbout;
use super::store::Held;
use super::{Game, world};
use crate::{Direction, Fluid, FluidAmount, Mod, Place, Tank, WorldError};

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

pub(crate) fn fluid(place: Place, tank: &Tank) -> Option<FluidAmount> {
    world(|world| world.own(place).ok()?.1.tanks.get(tank.id()).cloned())
}

pub(crate) fn add_fluid(
    place: Place,
    tank: &Tank,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    known(fluid)?;
    world(|world| {
        let (about, held) = world.own(place)?;
        let about = about.tanks.get(tank.id()).ok_or(WorldError::NotYours)?;
        if held.room(tank.id(), about, fluid) < amount {
            return Err(WorldError::NoRoom);
        }
        held.pour(tank.id(), about, fluid, amount);
        Ok(())
    })
}

pub(crate) fn use_fluid(
    place: Place,
    tank: &Tank,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    known(fluid)?;
    world(|world| {
        let (about, held) = world.own(place)?;
        about.tanks.get(tank.id()).ok_or(WorldError::NotYours)?;
        if held.there(tank.id(), fluid) < amount {
            return Err(WorldError::NotEnough);
        }
        held.draw(tank.id(), fluid, amount);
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
impl<M: Mod> Game<M> {
    /// The player with buckets, or a pipe, puts a fluid in a tank of one of the
    /// mod's blocks, as much as fits and may go there. Gives how much that was,
    /// in thousandths of a [`BUCKET`](crate::BUCKET).
    pub fn pour(&mut self, place: Place, tank: &Tank, fluid: &Fluid, amount: u32) -> u32 {
        let poured = world(|world| {
            let (about, held) = world.own(place).ok()?;
            let about = about.tanks.get(tank.id())?;
            let may = about.rules.is_for(fluid.id());
            may.then(|| held.pour(tank.id(), about, fluid, amount))
        });
        self.moved(place, poured.unwrap_or(0))
    }

    /// The player with buckets, or a pipe, takes a fluid out of a tank of one of
    /// the mod's blocks. Gives how much that was.
    pub fn draw(&mut self, place: Place, tank: &Tank, fluid: &Fluid, amount: u32) -> u32 {
        let drawn = world(|world| {
            let (_, held) = world.own(place).ok()?;
            Some(held.draw(tank.id(), fluid, amount))
        });
        self.moved(place, drawn.unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::Game;
    use crate::{BUCKET, Block, ContentsChange, Fluid, Mod, Place, Tank, WorldError};

    const FUEL: Tank = Tank::named("fuel");

    struct Pumps(u32);

    impl Mod for Pumps {
        fn start() -> Self {
            Self(0)
        }

        fn contents_changed(&mut self, _: ContentsChange) {
            self.0 += 1;
        }
    }

    #[test]
    fn a_tank_holds_one_fluid_that_it_takes() {
        let mut game = Game::<Pumps>::with_manifest(
            "id = \"pumps\"\n[blocks.pump]\n\
             tanks.fuel = { at = [8, 8], holds = 2500, takes = [\"minecraft:lava\"] }",
        );
        let place = Place { x: 0, y: 64, z: 0 };
        game.place_block(place, &Block::named("pumps:pump"));
        assert_eq!(game.pour(place, &FUEL, &Fluid::WATER, BUCKET), 0);
        assert_eq!(game.pour(place, &FUEL, &Fluid::LAVA, 3 * BUCKET), 2500);
        assert_eq!(game.made().0, 1);
        assert_eq!(
            place.add_fluid(&FUEL, &Fluid::LAVA, 1),
            Err(WorldError::NoRoom)
        );
        assert_eq!(place.use_fluid(&FUEL, &Fluid::LAVA, 2500), Ok(()));
        assert_eq!(place.fluid(&FUEL), None);
        // The mod itself may put in what players may not.
        assert_eq!(place.add_fluid(&FUEL, &Fluid::WATER, 10), Ok(()));
        assert_eq!(game.draw(place, &FUEL, &Fluid::WATER, BUCKET), 10);
    }
}
