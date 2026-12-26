package net.minecraft.world.level.block.state;

import com.google.common.collect.ImmutableList;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;

public record StateDefinition(ImmutableList<BlockStateBase> states) {
    public ImmutableList<BlockStateBase> getPossibleStates() {
        return states;
    }
}
