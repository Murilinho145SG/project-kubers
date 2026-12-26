package net.fabricmc.fabric.api.lookup.v1.block;

import net.minecraft.core.BlockPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.state.BlockState;

public interface BlockApiLookup<A, C> {
    A find(Level level, BlockPos pos, BlockState state, BlockEntity entity, C context);
    void registerFallback(BlockApiProvider<A, C> provider);
    interface BlockApiProvider<A, C> {
        A find(Level level, BlockPos pos, BlockState state, BlockEntity entity, C context);
    }
}
