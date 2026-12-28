package net.minecraft.client.gui;

import com.mojang.blaze3d.pipeline.RenderPipeline;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.world.item.ItemStack;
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

    public void blit(
            Identifier texture, int left, int top, int right, int bottom, float u0, float u1, float v0, float v1) {}

    public void text(Font font, String text, int x, int y, int color) {}

    public void fill(int left, int top, int right, int bottom, int color) {}

    public void text(Font font, Component text, int x, int y, int color, boolean shadow) {}

    public void item(ItemStack stack, int x, int y) {}

    public void setTooltipForNextFrame(Font font, Component text, int x, int y) {}

    public void enableScissor(int number, int number2, int number3, int number4) {}

    public void disableScissor() {}

    public void blitSprite(
            RenderPipeline renderPipeline, Identifier identifier, int number, int number2, int number3, int number4, float number5) {}

    public void blitSprite(
            RenderPipeline renderPipeline, Identifier identifier, int number, int number2, int number3, int number4, int number5) {}

    public void blitSprite(
            RenderPipeline renderPipeline, TextureAtlasSprite textureAtlasSprite, int number, int number2, int number3, int number4, int number5) {}

    public ActiveTextCollector textRendererForWidget(AbstractWidget widget, HoveredTextEffects effects) {
        return null;
    }

    public enum HoveredTextEffects {
        NONE
    }
}
