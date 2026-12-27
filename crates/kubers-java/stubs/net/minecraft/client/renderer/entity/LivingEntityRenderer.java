package net.minecraft.client.renderer.entity;

import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.model.EntityModel;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;
import net.minecraft.client.renderer.item.ItemModelResolver;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.LivingEntity;

public abstract class LivingEntityRenderer<
                T extends LivingEntity, S extends LivingEntityRenderState, M extends EntityModel<? super S>>
        extends EntityRenderer<T, S> {
    protected final ItemModelResolver itemModelResolver;

    protected LivingEntityRenderer() {
        itemModelResolver = null;
    }

    public abstract Identifier getTextureLocation(S state);

    protected void scale(S state, PoseStack pose) {}

    public void extractRenderState(T entity, S state, float partial) {}
}
