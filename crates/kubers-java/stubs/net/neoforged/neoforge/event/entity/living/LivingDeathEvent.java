package net.neoforged.neoforge.event.entity.living;

import net.minecraft.world.damagesource.DamageSource;

public abstract class LivingDeathEvent extends LivingEvent {
    public DamageSource getSource() {
        return null;
    }
}
