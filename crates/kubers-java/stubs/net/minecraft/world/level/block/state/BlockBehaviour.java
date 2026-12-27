package net.minecraft.world.level.block.state;

import java.util.function.ToIntFunction;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.util.RandomSource;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Mirror;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.material.PushReaction;
import net.minecraft.world.level.redstone.Orientation;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.VoxelShape;

public abstract class BlockBehaviour {
    /** The mods' changes are written to it: see {@code accesstransformer.cfg}. */
    public float explosionResistance;

    public BlockBehaviour(Properties properties) {}

    protected InteractionResult useWithoutItem(
            BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
        return null;
    }

    protected void tick(BlockState state, ServerLevel level, BlockPos pos, RandomSource random) {}

    protected void neighborChanged(
            BlockState state, Level level, BlockPos pos, Block by, Orientation orientation, boolean moved) {}

    protected void affectNeighborsAfterRemoval(
            BlockState state, ServerLevel level, BlockPos pos, boolean moved) {}

    protected BlockState rotate(BlockState state, Rotation rotation) {
        return null;
    }

    protected BlockState mirror(BlockState state, Mirror mirror) {
        return null;
    }

    public static class Properties {
        public Properties requiresCorrectToolForDrops() {
            return null;
        }

        public static Properties of() {
            return null;
        }

        public Properties setId(ResourceKey<Block> id) {
            return null;
        }

        public Properties sound(SoundType sound) {
            return null;
        }

        public Properties lightLevel(ToIntFunction<BlockState> light) {
            return null;
        }

        public Properties noOcclusion() {
            return null;
        }

        public Properties noCollision() {
            return null;
        }

        public Properties strength(float hardness) {
            return null;
        }

        public Properties replaceable() {
            return null;
        }

        public Properties liquid() {
            return null;
        }

        public Properties noLootTable() {
            return null;
        }

        public Properties pushReaction(PushReaction pushReaction) {
            return null;
        }
    }

    protected boolean hasAnalogOutputSignal(BlockState state) {
        return false;
    }

    protected int getAnalogOutputSignal(BlockState state, Level level, BlockPos pos, Direction side) {
        return 0;
    }

    protected VoxelShape getShape(BlockState state, BlockGetter level, BlockPos pos, CollisionContext context) {
        return null;
    }

    protected boolean skipRendering(BlockState state, BlockState beside, Direction side) {
        return false;
    }

    protected InteractionResult useItemOn(
            ItemStack itemStack, BlockState blockState, Level level, BlockPos blockPos, Player player, InteractionHand interactionHand, BlockHitResult blockHitResult) {
        return null;
    }

    public abstract static class BlockStateBase extends StateHolder<Block, BlockState> {
        public float destroySpeed;
        public int lightEmission;
    }
}
