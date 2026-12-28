package net.minecraft.client.renderer.texture;

import java.io.IOException;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;

/** Since 26.4, in the place of {@link ReloadableTexture}. */
public class TextureProvider2d implements TextureProvider<TextureContents, TextureResources> {
    public TextureContents prepareState(ResourceManager resources, Identifier id) throws IOException {
        return null;
    }
}
