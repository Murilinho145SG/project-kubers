package net.minecraft.client.gui;

import com.mojang.blaze3d.pipeline.RenderPipeline;
import net.minecraft.resources.Identifier;
import org.joml.Matrix3x2fStack;

public class GuiGraphicsExtractor {
    public int guiWidth() {
        return 0;
    }

    public int guiHeight() {
        return 0;
    }

    public Matrix3x2fStack pose() {
        return null;
    }

    public void blit(
            RenderPipeline pipeline,
            Identifier texture,
            int x,
            int y,
            float u,
            float v,
            int width,
            int height,
            int partWidth,
            int partHeight,
            int textureWidth,
            int textureHeight,
            int color) {}
}
