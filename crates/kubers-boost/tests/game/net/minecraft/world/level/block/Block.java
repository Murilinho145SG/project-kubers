package net.minecraft.world.level.block;

import java.util.List;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;
import net.minecraft.world.level.block.state.StateDefinition;

public class Block {
    public final String mod;
    private final StateDefinition states = new StateDefinition(List.of(new BlockStateBase(this), new BlockStateBase(this)));

    public Block(String mod) {
        this.mod = mod;
    }

    public StateDefinition getStateDefinition() {
        return states;
    }
}
