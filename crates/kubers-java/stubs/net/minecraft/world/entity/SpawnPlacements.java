package net.minecraft.world.entity;

import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.level.ServerLevelAccessor;

public class SpawnPlacements {
    public interface SpawnPredicate<T extends Entity> {
        boolean test(
                EntityType<T> type,
                ServerLevelAccessor level,
                EntitySpawnReason why,
                BlockPos pos,
                RandomSource random);
    }
}
