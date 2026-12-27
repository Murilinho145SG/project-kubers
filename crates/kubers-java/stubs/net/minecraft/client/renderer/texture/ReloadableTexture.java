package net.minecraft.client.renderer.texture;

import java.io.IOException;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;

public abstract class ReloadableTexture {
    public ReloadableTexture(Identifier id) {}

    public abstract TextureContents loadContents(ResourceManager resources) throws IOException;
}
