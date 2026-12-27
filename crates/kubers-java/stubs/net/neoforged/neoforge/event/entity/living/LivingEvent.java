package net.neoforged.neoforge.event.entity.living;

import net.minecraft.world.entity.LivingEntity;
import net.neoforged.neoforge.event.entity.EntityEvent;

public abstract class LivingEvent extends EntityEvent {
    public LivingEntity getEntity() {
        return null;
    }
}
