package net.minecraft.world.entity;

import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.item.ItemStack;

public abstract class LivingEntity extends Entity {
    public ItemStack getMainHandItem() {
        return null;
    }

    public final boolean addEffect(MobEffectInstance effect) {
        return false;
    }

    public void heal(float amount) {}

    public float getHealth() {
        return 0;
    }
}
