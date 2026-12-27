package net.minecraft.world.entity;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.damagesource.DamageSource;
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

    protected boolean dead;

    protected SoundEvent getHurtSound(DamageSource source) {
        return null;
    }

    protected SoundEvent getDeathSound() {
        return null;
    }

    protected int getBaseExperienceReward(ServerLevel level) {
        return 0;
    }

    public boolean hurtServer(ServerLevel level, DamageSource source, float amount) {
        return false;
    }

    public ItemStack getItemBySlot(EquipmentSlot slot) {
        return null;
    }

    public void die(DamageSource source) {}

    public boolean isBaby() {
        return false;
    }
}
