package net.neoforged.neoforge.event.entity.living;

import net.minecraft.world.entity.Mob;
import net.neoforged.neoforge.event.entity.EntityEvent;

public abstract class MobSpawnEvent extends EntityEvent {
    public double getX() {
        return 0;
    }

    public double getY() {
        return 0;
    }

    public double getZ() {
        return 0;
    }

    public Mob getEntity() {
        return null;
    }
}
