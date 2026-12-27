//! The calls for fluids.

use super::{at, reply, whole};
use crate::wire::Reader;
use crate::{Direction, Fluid, FluidAmount, Place, Tank, WorldError};

calls! {
    in_tank_ fill_tank_ drain_tank_ offer_fluid_ request_fluid_
}

pub(crate) fn fluid(place: Place, tank: &Tank) -> Option<FluidAmount> {
    let bytes = reply(in_tank_(at(place).text(tank.id())))?;
    let mut there = Reader(&bytes);
    let fluid = there.text()?.into();
    let amount = u32::try_from(there.number()?).ok()?;
    (amount > 0).then_some(FluidAmount { fluid, amount })
}

pub(crate) fn add_fluid(
    place: Place,
    tank: &Tank,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    let request = at(place).text(tank.id()).text(fluid.id());
    WorldError::check(fill_tank_(request.number(whole(amount))))
}

pub(crate) fn use_fluid(
    place: Place,
    tank: &Tank,
    fluid: &Fluid,
    amount: u32,
) -> Result<(), WorldError> {
    let request = at(place).text(tank.id()).text(fluid.id());
    WorldError::check(drain_tank_(request.number(whole(amount))))
}

pub(crate) fn offer_fluid(
    place: Place,
    side: Direction,
    fluid: &Fluid,
    amount: u32,
) -> Result<u32, WorldError> {
    let request = at(place).number(side.number()).text(fluid.id());
    WorldError::check_amount(offer_fluid_(request.number(whole(amount))))
}

pub(crate) fn request_fluid(
    place: Place,
    side: Direction,
    fluid: &Fluid,
    amount: u32,
) -> Result<u32, WorldError> {
    let request = at(place).number(side.number()).text(fluid.id());
    WorldError::check_amount(request_fluid_(request.number(whole(amount))))
}
