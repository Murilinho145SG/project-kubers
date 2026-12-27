package net.minecraft.client.gui.screens;

import com.mojang.blaze3d.platform.NativeImage;
import java.io.IOException;
import java.io.InputStream;
import net.minecraft.client.renderer.texture.MipmapStrategy;
import net.minecraft.client.renderer.texture.ReloadableTexture;
import net.minecraft.client.renderer.texture.TextureContents;
import net.minecraft.client.resources.metadata.texture.TextureMetadataSection;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.resources.ResourceManager;

/** One of the pictures of the window before the game, which is loaded before any resource pack. */
final class KubersPicture extends ReloadableTexture {
    private static final String FOLDER = "net/neoforged/fml/earlydisplay/theme/kubers/";

    private final String file;

    KubersPicture(Identifier id, String file) {
        super(id);
        this.file = FOLDER + file;
    }

    @Override
    public TextureContents loadContents(ResourceManager resources) throws IOException {
        try (InputStream stream = ClassLoader.getSystemResourceAsStream(file)) {
            if (stream == null) {
                throw new IOException(file + " is missing");
            }
            return new TextureContents(
                    NativeImage.read(stream), new TextureMetadataSection(true, true, MipmapStrategy.MEAN, 0));
        }
    }
}
