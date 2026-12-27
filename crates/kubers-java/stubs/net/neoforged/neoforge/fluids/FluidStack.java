package net.neoforged.neoforge.fluids;

import net.minecraft.core.Holder;
import net.minecraft.network.chat.Component;
import net.minecraft.world.level.material.Fluid;

public final class FluidStack {
    public static final FluidStack EMPTY = null;

    public FluidStack(Fluid fluid, int number) {}

    public FluidStack(Holder<Fluid> holder, int number) {}

    public Fluid getFluid() {
        return null;
    }

    public int getAmount() {
        return 0;
    }

    public boolean isEmpty() {
        return false;
    }

    public Component getHoverName() {
        return null;
    }
}
