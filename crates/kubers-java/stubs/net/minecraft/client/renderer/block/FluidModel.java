package net.minecraft.client.renderer.block;

import net.minecraft.client.color.block.BlockTintSource;
import net.minecraft.client.resources.model.sprite.Material.Baked;
import net.minecraft.client.resources.model.sprite.Material;
import net.neoforged.neoforge.client.fluid.FluidTintSource;

public final class FluidModel {
    public Baked stillMaterial() {
        return null;
    }

    public FluidTintSource fluidTintSource() {
        return null;
    }

    public static final class Unbaked {
        public Unbaked(Material material, Material material2, Material material3, FluidTintSource fluidTintSource) {}

        public Unbaked(Material material, Material material2, Material material3, BlockTintSource blockTintSource) {}
    }
}
