package net.minecraft.world.entity;

import net.minecraft.server.level.ServerLevel;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.ai.attributes.AttributeSupplier;
import net.minecraft.world.entity.ai.goal.GoalSelector;
import net.minecraft.world.entity.ai.navigation.PathNavigation;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;

public abstract class Mob extends LivingEntity {
    public final GoalSelector goalSelector;
    public final GoalSelector targetSelector;

    protected Mob(EntityType<? extends Mob> type, Level level) {
        goalSelector = null;
        targetSelector = null;
    }

    public static AttributeSupplier.Builder createMobAttributes() {
        return null;
    }

    public PathNavigation getNavigation() {
        return null;
    }

    public void setTarget(LivingEntity target) {}

    public void setPersistenceRequired() {}

    protected SoundEvent getAmbientSound() {
        return null;
    }

    protected void customServerAiStep(ServerLevel level) {}

    protected InteractionResult mobInteract(Player player, InteractionHand hand) {
        return null;
    }

    public boolean doHurtTarget(ServerLevel serverLevel, Entity entity) {
        return false;
    }
}
