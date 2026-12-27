package net.neoforged.neoforge.event.entity.living;

import net.minecraft.world.damagesource.DamageSource;

public abstract class LivingDamageEvent extends LivingEvent {
    public static class Post extends LivingDamageEvent {
        public DamageSource getSource() {
            return null;
        }

        public float getHealthDamage() {
            return 0;
        }
    }
}
