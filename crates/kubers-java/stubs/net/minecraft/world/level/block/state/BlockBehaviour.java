package net.minecraft.world.level.block.state;

import java.util.function.ToIntFunction;
import net.minecraft.core.BlockPos;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.phys.BlockHitResult;

public abstract class BlockBehaviour {
    public BlockBehaviour(Properties properties) {}

    protected InteractionResult useWithoutItem(
            BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
        return null;
    }

    public static class Properties {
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

        public Properties strength(float hardness) {
            return null;
        }
    }
}
