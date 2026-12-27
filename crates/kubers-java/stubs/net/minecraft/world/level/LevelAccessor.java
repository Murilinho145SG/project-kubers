package net.minecraft.world.level;

import net.minecraft.core.BlockPos;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.block.Block;

public interface LevelAccessor {
    default void scheduleTick(BlockPos pos, Block block, int ticks) {}

    void playSound(Entity except, BlockPos pos, SoundEvent sound, SoundSource source, float volume, float pitch);
}
