package net.minecraft.world.level.block;

import net.minecraft.core.BlockPos;
import net.minecraft.world.Container;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;

public class ChestBlock extends Block {
    private ChestBlock() {
        super(null);
    }

    public static Container getContainer(
            ChestBlock chest, BlockState state, Level level, BlockPos pos, boolean evenWhenBlocked) {
        return null;
    }
}
