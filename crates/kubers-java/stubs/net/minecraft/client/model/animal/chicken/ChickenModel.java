package net.minecraft.client.model.animal.chicken;

import net.minecraft.client.model.EntityModel;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.renderer.entity.state.ChickenRenderState;

public abstract class ChickenModel extends EntityModel<ChickenRenderState> {
    protected ChickenModel(ModelPart root) {
        super(root);
    }
}
