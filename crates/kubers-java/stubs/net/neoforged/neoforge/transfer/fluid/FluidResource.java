package net.neoforged.neoforge.transfer.fluid;

import net.minecraft.core.Holder;
import net.neoforged.neoforge.transfer.resource.Resource;
import net.minecraft.world.level.material.Fluid;
import net.neoforged.neoforge.fluids.FluidStack;
import net.neoforged.neoforge.fluids.FluidStackTemplate;

public final class FluidResource implements Resource {
    public static FluidResource of(FluidStack fluidStack) {
        return null;
    }

    public static FluidResource of(FluidStackTemplate fluidStackTemplate) {
        return null;
    }

    public static FluidResource of(Fluid fluid) {
        return null;
    }

    public static FluidResource of(Holder<Fluid> holder) {
        return null;
    }

    public Fluid getFluid() {
        return null;
    }

    public boolean isEmpty() {
        return false;
    }

    public static final FluidResource EMPTY = null;

    public FluidStack toStack(int number) {
        return null;
    }
}
