package net.minecraft.world.level;

import net.minecraft.core.BlockPos;
import net.minecraft.world.level.block.state.BlockState;

public abstract class Level implements LevelAccessor {
    public boolean isClientSide() {
        return false;
    }

    public boolean isInWorldBounds(BlockPos pos) {
        return false;
    }

    public boolean isLoaded(BlockPos pos) {
        return false;
    }

    public BlockState getBlockState(BlockPos pos) {
        return null;
    }

    public boolean setBlockAndUpdate(BlockPos pos, BlockState state) {
        return false;
    }
}
