package net.minecraft.client.model;

import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.HumanoidRenderState;

public class HumanoidModel<T extends HumanoidRenderState> extends EntityModel<T> {
    public HumanoidModel(ModelPart root) {
        super(root);
    }
}
