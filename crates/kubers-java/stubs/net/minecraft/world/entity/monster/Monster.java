package net.minecraft.world.entity.monster;

import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.PathfinderMob;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.ServerLevelAccessor;

public abstract class Monster extends PathfinderMob {
    protected Monster(EntityType<? extends Monster> type, Level level) {
        super(type, level);
    }

    public static boolean checkMonsterSpawnRules(
            EntityType<? extends Mob> type,
            ServerLevelAccessor level,
            EntitySpawnReason why,
            BlockPos pos,
            RandomSource random) {
        return false;
    }
}
