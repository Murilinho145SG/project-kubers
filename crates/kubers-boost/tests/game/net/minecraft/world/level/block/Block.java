package net.minecraft.world.level.block;

import com.google.common.collect.ImmutableList;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;
import net.minecraft.world.level.block.state.StateDefinition;

public class Block {
    public final String mod;
    public String lootTable;
    private final StateDefinition states = new StateDefinition(ImmutableList.of(new BlockStateBase(this), new BlockStateBase(this)));

    public Block(String mod) {
        this.mod = mod;
    }

    public String getLootTable() {
        lootTable = mod;
        return lootTable;
    }

    public StateDefinition getStateDefinition() {
        return states;
    }
}
