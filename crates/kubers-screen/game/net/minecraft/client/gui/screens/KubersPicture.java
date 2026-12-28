package net.minecraft.client.gui.screens;

import java.io.IOException;
import net.minecraft.client.renderer.texture.ReloadableTexture;
import net.minecraft.client.renderer.texture.TextureContents;
import net.minecraft.client.renderer.texture.TextureManager;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;

/** One of the pictures, for the game until 26.3. */
final class KubersPicture extends ReloadableTexture {
    private final Identifier id;

    private KubersPicture(Identifier id) {
        super(id);
        this.id = id;
    }

    static void register(TextureManager textures) {
        for (Identifier id : KubersScreen.PICTURES) {
            register(textures, id);
        }
    }

    static void register(TextureManager textures, Identifier id) {
        textures.registerAndLoad(id, new KubersPicture(id));
    }

    @Override
    public TextureContents loadContents(ResourceManager resources) throws IOException {
        return KubersScreen.read(id);
    }
}
