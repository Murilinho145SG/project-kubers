package net.minecraft.client.gui.screens;

import java.io.IOException;
import net.minecraft.client.renderer.texture.TextureContents;
import net.minecraft.client.renderer.texture.TextureManager;
import net.minecraft.client.renderer.texture.TextureProvider2d;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;

/** Gives the pictures to the game since 26.4, which asks one object for all of them. */
final class KubersPictures extends TextureProvider2d {
    static void register(TextureManager textures) {
        KubersPictures all = new KubersPictures();
        for (Identifier id : KubersScreen.PICTURES) {
            textures.registerProvider(id, all);
        }
    }

    static void register(TextureManager textures, Identifier id) {
        textures.registerProvider(id, new KubersPictures());
    }

    @Override
    public TextureContents prepareState(ResourceManager resources, Identifier id) throws IOException {
        return KubersScreen.read(id);
    }
}
