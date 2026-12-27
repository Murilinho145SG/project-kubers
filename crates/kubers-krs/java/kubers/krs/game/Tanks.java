package kubers.krs.game;

import java.util.List;
import kubers.krs.World;
import net.minecraft.core.NonNullList;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.level.storage.ValueInput;
import net.neoforged.neoforge.fluids.FluidStack;
import net.neoforged.neoforge.transfer.ResourceHandler;
import net.neoforged.neoforge.transfer.fluid.FluidResource;
import net.neoforged.neoforge.transfer.fluid.FluidStacksResourceHandler;
import net.neoforged.neoforge.transfer.transaction.TransactionContext;

/** The fluids that a block holds. This is what players with buckets see of them. */
final class Tanks extends FluidStacksResourceHandler {
    private final List<Content.TankAbout> tanks;
    private final Runnable changed;

    Tanks(List<Content.TankAbout> tanks, Runnable changed) {
        super(tanks.size(), 0);
        this.tanks = tanks;
        this.changed = changed;
    }

    @Override
    protected int getCapacity(int tank, FluidResource what) {
        return tanks.get(tank).holds();
    }

    @Override
    public boolean isValid(int tank, FluidResource what) {
        return tanks.get(tank).isFor(what.getFluid());
    }

    @Override
    protected void onContentsChanged(int tank, FluidStack before) {
        changed.run();
    }

    int amount(int tank) {
        return getAmountAsInt(tank);
    }

    /** What is in one, which is the game's empty fluid when there is nothing. */
    Fluid fluid(int tank) {
        return getResource(tank).getFluid();
    }

    /** For the program, which may put in what players may not. */
    int fill(int tank, Fluid fluid, int amount) {
        if (amount(tank) > 0 && fluid(tank) != fluid || amount > tanks.get(tank).holds() - amount(tank)) {
            return World.NO_ROOM;
        }
        set(tank, FluidResource.of(fluid), amount(tank) + amount);
        return World.DONE;
    }

    int drain(int tank, Fluid fluid, int amount) {
        if (fluid(tank) != fluid || amount(tank) < amount) {
            return World.NOT_ENOUGH;
        }
        int left = amount(tank) - amount;
        set(tank, left == 0 ? FluidResource.EMPTY : FluidResource.of(fluid), left);
        return World.DONE;
    }

    /** What was written down may be of a version with other tanks. */
    void read(ValueInput input) {
        NonNullList<FluidStack> now = NonNullList.withSize(tanks.size(), FluidStack.EMPTY);
        deserialize(input);
        for (int tank = 0; tank < Math.min(size(), now.size()); tank++) {
            now.set(tank, stacks.get(tank));
        }
        setStacks(now);
    }

    /** What pipes see, which not all tanks are open to. */
    ResourceHandler<FluidResource> forPipes() {
        return new ForPipes(this);
    }

    private record ForPipes(Tanks all) implements ResourceHandler<FluidResource> {
        @Override
        public int size() {
            return all.size();
        }

        @Override
        public FluidResource getResource(int tank) {
            return all.getResource(tank);
        }

        @Override
        public long getAmountAsLong(int tank) {
            return all.getAmountAsLong(tank);
        }

        @Override
        public long getCapacityAsLong(int tank, FluidResource what) {
            return all.getCapacityAsLong(tank, what);
        }

        @Override
        public boolean isValid(int tank, FluidResource what) {
            return all.tanks.get(tank).letsPipesIn() && all.isValid(tank, what);
        }

        @Override
        public int insert(int tank, FluidResource what, int amount, TransactionContext moving) {
            return all.tanks.get(tank).letsPipesIn() ? all.insert(tank, what, amount, moving) : 0;
        }

        @Override
        public int extract(int tank, FluidResource what, int amount, TransactionContext moving) {
            return all.tanks.get(tank).letsPipesOut() ? all.extract(tank, what, amount, moving) : 0;
        }
    }
}
