package net.minecraft.world.entity;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.Level;

public abstract class AgeableMob extends PathfinderMob {
    protected AgeableMob(EntityType<? extends AgeableMob> type, Level level) {
        super(type, level);
    }

    public abstract AgeableMob getBreedOffspring(ServerLevel level, AgeableMob other);
}
