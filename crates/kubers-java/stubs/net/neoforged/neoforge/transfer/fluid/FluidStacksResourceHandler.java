package net.neoforged.neoforge.transfer.fluid;

import net.minecraft.core.NonNullList;
import net.neoforged.neoforge.fluids.FluidStack;
import net.neoforged.neoforge.transfer.StacksResourceHandler;

public class FluidStacksResourceHandler extends StacksResourceHandler<FluidStack, FluidResource> {
    public FluidStacksResourceHandler(int number, int number2) {}

    public FluidStacksResourceHandler(NonNullList<FluidStack> nonNullList, int number) {}

    protected int getCapacity(int number, FluidResource fluidResource) {
        return 0;
    }
}
