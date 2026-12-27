package net.minecraft.world.level.block.entity;

import net.minecraft.core.BlockPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;

public abstract class BlockEntity {
    protected Level level;

    public BlockEntity(BlockEntityType<?> type, BlockPos pos, BlockState state) {}

    public BlockPos getBlockPos() {
        return null;
    }

    protected void loadAdditional(ValueInput input) {}

    protected void saveAdditional(ValueOutput output) {}

    public void setChanged() {}
}
