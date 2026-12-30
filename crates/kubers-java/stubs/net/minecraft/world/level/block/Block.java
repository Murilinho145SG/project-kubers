package net.minecraft.world.level.block;

import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.StateDefinition;
import net.minecraft.world.phys.shapes.VoxelShape;

public class Block extends BlockBehaviour implements ItemLike {
    public Block(BlockBehaviour.Properties properties) {
        super(properties);
    }

    public void setPlacedBy(Level level, BlockPos pos, BlockState state, LivingEntity by, ItemStack stack) {}

    public BlockState playerWillDestroy(Level level, BlockPos pos, BlockState state, Player player) {
        return null;
    }

    public float getExplosionResistance() {
        return 0;
    }

    public final BlockState defaultBlockState() {
        return null;
    }

    protected void createBlockStateDefinition(StateDefinition.Builder<Block, BlockState> builder) {}

    protected final void registerDefaultState(BlockState state) {}

    public BlockState getStateForPlacement(BlockPlaceContext context) {
        return null;
    }

    public void stepOn(Level level, BlockPos pos, BlockState state, Entity entity) {}

    public static VoxelShape box(double x, double y, double z, double right, double top, double back) {
        return null;
    }

    public StateDefinition<Block, BlockState> getStateDefinition() {
        return null;
    }
}
