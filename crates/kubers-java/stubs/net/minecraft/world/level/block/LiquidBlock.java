package net.minecraft.world.level.block;

import net.minecraft.world.level.block.state.BlockBehaviour.Properties;
import net.minecraft.world.level.material.FlowingFluid;

public class LiquidBlock extends Block {
    public LiquidBlock(FlowingFluid flowingFluid, Properties properties) {
        super(properties);
    }
}
