package net.neoforged.neoforge.client.fluid;

import net.minecraft.client.color.block.BlockTintSource;
import net.neoforged.neoforge.fluids.FluidStack;

public interface FluidTintSource extends BlockTintSource {
    default int colorAsStack(FluidStack fluidStack) {
        return 0;
    }
}
