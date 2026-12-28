package net.minecraft.world.level.block;

import com.google.common.collect.ImmutableList;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.phys.shapes.VoxelShape;

public class Block {
    public final String mod;
    public String lootTable;
    public int shapes;
    private final StateDefinition states = new StateDefinition(ImmutableList.of(new BlockStateBase(this), new BlockStateBase(this)));

    public Block(String mod) {
        this.mod = mod;
    }

    public VoxelShape getBlockSupportShape(BlockStateBase state, Object level, Object pos) {
        return new VoxelShape(++shapes);
    }

    public String getLootTable() {
        lootTable = mod;
        return lootTable;
    }

    public StateDefinition getStateDefinition() {
        return states;
    }
}
