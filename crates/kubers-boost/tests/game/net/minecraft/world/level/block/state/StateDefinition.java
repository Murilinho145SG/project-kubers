package net.minecraft.world.level.block.state;

import java.util.List;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;

public record StateDefinition(List<BlockStateBase> states) {
    public List<BlockStateBase> getPossibleStates() {
        return states;
    }
}
