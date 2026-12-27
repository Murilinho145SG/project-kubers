package net.minecraft.world.level.material;

import net.minecraft.tags.TagKey;

public abstract class Fluid {
    public final FluidState defaultFluidState() {
        return null;
    }

    public boolean is(TagKey<Fluid> tagKey) {
        return false;
    }
}
