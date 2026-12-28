package net.minecraft.world.level.block;

import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;

public enum SupportType {
    FULL,
    CENTER,
    RIGID;

    public boolean isSupporting(BlockStateBase state, Object level, Object pos, int side) {
        return state.getBlockSupportShape(level, pos) != null;
    }
}
