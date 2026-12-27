package net.minecraft.client.model;

import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.LivingEntityRenderState;

public class QuadrupedModel<T extends LivingEntityRenderState> extends EntityModel<T> {
    protected QuadrupedModel(ModelPart root) {
        super(root);
    }
}
