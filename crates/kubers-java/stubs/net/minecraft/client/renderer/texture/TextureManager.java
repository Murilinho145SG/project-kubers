package net.minecraft.client.renderer.texture;

import net.minecraft.resources.Identifier;

public class TextureManager {
    public <R extends TextureProvider.IntermediaryResources, H extends TextureHandle> void registerProvider(
            Identifier id, TextureProvider<R, H> provider) {}

    public void registerAndLoad(Identifier id, ReloadableTexture texture) {}
}
