package net.minecraft.client.renderer.entity;

import net.minecraft.client.model.geom.ModelLayerLocation;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.server.packs.resources.ResourceManager;
import net.minecraft.world.entity.Entity;

public interface EntityRendererProvider<T extends Entity> {
    EntityRenderer<T, ?> create(Context context);

    class Context {
        public ModelPart bakeLayer(ModelLayerLocation layer) {
            return null;
        }

        public ResourceManager getResourceManager() {
            return null;
        }
    }
}
