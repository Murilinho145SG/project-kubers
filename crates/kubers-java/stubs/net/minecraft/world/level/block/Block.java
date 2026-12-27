package net.minecraft.world.level.block;

import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;

public class Block extends BlockBehaviour implements ItemLike {
    public Block(BlockBehaviour.Properties properties) {
        super(properties);
    }

    public final BlockState defaultBlockState() {
        return null;
    }
}
