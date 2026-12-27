package kubers.krs.game;

import kubers.krs.Fluids;
import kubers.krs.World;
import kubers.krs.World.Place;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.material.Fluid;
import net.neoforged.neoforge.capabilities.Capabilities;
import net.neoforged.neoforge.transfer.ResourceHandler;
import net.neoforged.neoforge.transfer.ResourceHandlerUtil;
import net.neoforged.neoforge.transfer.fluid.FluidResource;
import net.neoforged.neoforge.transfer.transaction.Transaction;

/** The fluids in the blocks of a world, for one of the mods. */
record GameFluids(GameStores stores) implements Fluids {
    @Override
    public Amount inTank(Place place, String tank) {
        Storage storage = stores.find(place);
        int index = storage == null ? -1 : storage.about().tank(tank);
        if (index < 0) {
            return null;
        }
        int amount = storage.tanks().amount(index);
        String fluid = amount == 0
                ? ""
                : BuiltInRegistries.FLUID.getKey(storage.tanks().fluid(index)).toString();
        return new Amount(fluid, amount);
    }

    @Override
    public int fill(Place place, String tank, String fluid, int amount) {
        return withTank(place, tank, fluid, (tanks, index, what) -> tanks.fill(index, what, amount));
    }

    @Override
    public int drain(Place place, String tank, String fluid, int amount) {
        return withTank(place, tank, fluid, (tanks, index, what) -> tanks.drain(index, what, amount));
    }

    private interface WithTank {
        int does(Tanks tanks, int index, Fluid fluid);
    }

    private int withTank(Place place, String tank, String name, WithTank with) {
        Fluid fluid = GameWorld.find(BuiltInRegistries.FLUID, name);
        if (fluid == null) {
            return World.UNKNOWN_NAME;
        }
        return stores.with(place, storage -> {
            int index = storage.about().tank(tank);
            return index < 0 ? World.NOT_YOURS : with.does(storage.tanks(), index, fluid);
        });
    }

    @Override
    public int offer(Place place, int side, String fluid, int amount) {
        return withPipe(
                place, side, fluid, (there, what, moving) ->
                        ResourceHandlerUtil.insertStacking(there, what, amount, moving));
    }

    @Override
    public int request(Place place, int side, String fluid, int amount) {
        return withPipe(place, side, fluid, (there, what, moving) -> there.extract(what, amount, moving));
    }

    private interface Moves {
        int does(ResourceHandler<FluidResource> there, FluidResource what, Transaction moving);
    }

    private int withPipe(Place place, int side, String name, Moves moves) {
        Fluid fluid = GameWorld.find(BuiltInRegistries.FLUID, name);
        if (fluid == null) {
            return -World.UNKNOWN_NAME;
        }
        return stores.withOthers(
                Capabilities.Fluid.BLOCK,
                place,
                side,
                (there, moving) -> moves.does(there, FluidResource.of(fluid), moving));
    }
}
