package net.minecraft.client.renderer.entity;

import net.minecraft.client.renderer.entity.state.HumanoidRenderState;
import net.minecraft.client.renderer.item.ItemModelResolver;
import net.minecraft.world.entity.LivingEntity;

public abstract class HumanoidMobRenderer {
    public static void extractHumanoidRenderState(
            LivingEntity entity, HumanoidRenderState state, float partial, ItemModelResolver items) {}
}
