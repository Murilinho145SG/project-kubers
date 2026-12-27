package net.neoforged.neoforge.client.event;

import java.util.function.Supplier;
import net.minecraft.client.renderer.block.FluidModel.Unbaked;
import net.minecraft.world.level.material.Fluid;
import net.neoforged.bus.api.Event;

public final class RegisterFluidModelsEvent extends Event {
    public void register(Unbaked unbaked, Supplier<? extends Fluid> supplier, Supplier<? extends Fluid> supplier2) {}

    public void register(Unbaked unbaked, Fluid fluid, Fluid fluid2) {}
}
