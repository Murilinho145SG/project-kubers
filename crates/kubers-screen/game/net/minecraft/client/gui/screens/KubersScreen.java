package net.minecraft.client.gui.screens;

import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.platform.NativeImage;
import java.io.IOException;
import java.io.InputStream;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.renderer.texture.MipmapStrategy;
import net.minecraft.client.renderer.texture.TextureContents;
import net.minecraft.client.resources.metadata.texture.TextureMetadataSection;
import net.minecraft.resources.Identifier;

/**
 * What the game's loading screen calls instead of drawing Mojang's. It goes on from the window before
 * it, so places and colors are those of {@code theme-default.json}, on a canvas as wide and high.
 */
final class KubersScreen {
    private static final float WIDTH = 854;
    private static final float HEIGHT = 480;

    private static final int LOGO_FRAMES = 32;
    private static final int LOGO_SIDE = 256;
    private static final int FRAME_MILLIS = 50;

    private static final int BAR_LEFT = 247;
    private static final int BAR_TOP = 322;
    private static final int BAR_WIDTH = 360;
    private static final int BAR_HEIGHT = 10;
    /** The round part at either end. */
    private static final int BAR_END = 5;

    /** Mojang's logo is added to what is behind it, which would make the colors of ours lighter. */
    private static final RenderPipeline OURS = RenderPipelines.GUI_TEXTURED;

    private static final String FOLDER = "net/neoforged/fml/earlydisplay/theme/kubers/";
    private static final String PREFIX = "screen/";

    private static final Identifier LOGO = id("logo");
    private static final Identifier NAME = id("name");
    private static final Identifier BAR = id("bar");
    private static final Identifier TRACK = id("track");
    static final Identifier[] PICTURES = {LOGO, NAME, BAR, TRACK};

    private KubersScreen() {}

    private static Identifier id(String name) {
        return Identifier.fromNamespaceAndPath("kubers", PREFIX + name);
    }

    /** Reads a picture of the window before the game, which is there before any resource pack. */
    static TextureContents read(Identifier picture) throws IOException {
        if (picture.getPath().startsWith(KubersIcons.PREFIX)) {
            return KubersIcons.contents(picture);
        }
        String file = FOLDER + picture.getPath().substring(PREFIX.length()) + ".png";
        try (InputStream stream = ClassLoader.getSystemResourceAsStream(file)) {
            if (stream == null) {
                throw new IOException(file + " is missing");
            }
            return new TextureContents(
                    NativeImage.read(stream), new TextureMetadataSection(true, true, MipmapStrategy.MEAN, 0));
        }
    }

    /** Called for each half of Mojang's logo, which stays, but small and at the bottom. */
    static void logo(
            GuiGraphicsExtractor graphics,
            RenderPipeline pipeline,
            Identifier theirs,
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
            int color) {
        boolean isFirst = v == 0;
        begin(graphics);
        if (isFirst) {
            long frame = System.currentTimeMillis() / FRAME_MILLIS % LOGO_FRAMES;
            float top = frame * LOGO_SIDE;
            int all = LOGO_FRAMES * LOGO_SIDE;
            graphics.blit(
                    OURS, LOGO, 355, 48, 0, top, 144, 144, LOGO_SIDE, LOGO_SIDE, LOGO_SIDE, all, color);
            graphics.blit(OURS, NAME, 299, 200, 0, 0, 256, 64, 512, 128, 512, 128, color);
        }
        int left = isFirst ? 355 : 427;
        graphics.blit(
                pipeline, theirs, left, 428, u, v, 72, 36, partWidth, partHeight, textureWidth, textureHeight, color);
        end(graphics);
    }

    static void bar(
            LoadingOverlay screen,
            GuiGraphicsExtractor graphics,
            int left,
            int top,
            int right,
            int bottom,
            float alpha) {
        int color = Math.round(alpha * 255) << 24 | 0xFFFFFF;
        int done = Math.round(BAR_WIDTH * Math.clamp(screen.currentProgress, 0, 1));
        begin(graphics);
        // Side by side, for what is drawn over another shines through.
        part(graphics, BAR, 0, done, color);
        part(graphics, TRACK, done, BAR_WIDTH, color);
        end(graphics);
    }

    /** Draws a stretch of a bar, with a round end only where the whole bar ends. */
    private static void part(GuiGraphicsExtractor graphics, Identifier picture, int from, int to, int color) {
        int last = BAR_WIDTH - BAR_END;
        piece(graphics, picture, from, Math.min(to, BAR_END), from, color);
        for (int at = Math.max(from, BAR_END); at < Math.min(to, last); ) {
            // The middle is all the same, so it is laid out over and over.
            int next = Math.min(Math.min(to, last), at + 4 * BAR_HEIGHT - 2 * BAR_END);
            piece(graphics, picture, at, next, BAR_END, color);
            at = next;
        }
        int start = Math.max(from, last);
        piece(graphics, picture, start, to, start - last + 4 * BAR_HEIGHT - BAR_END, color);
    }

    private static void piece(GuiGraphicsExtractor graphics, Identifier picture, int from, int to, int at, int color) {
        if (from < to) {
            int width = to - from;
            graphics.blit(
                    OURS,
                    picture,
                    BAR_LEFT + from,
                    BAR_TOP,
                    at,
                    0,
                    width,
                    BAR_HEIGHT,
                    width,
                    BAR_HEIGHT,
                    4 * BAR_HEIGHT,
                    BAR_HEIGHT,
                    color);
        }
    }

    /** Has the canvas in the middle, as large as fits. */
    private static void begin(GuiGraphicsExtractor graphics) {
        float width = graphics.guiWidth();
        float height = graphics.guiHeight();
        float scale = Math.min(width / WIDTH, height / HEIGHT);
        graphics.pose().pushMatrix();
        graphics.pose().translate((width - WIDTH * scale) / 2, (height - HEIGHT * scale) / 2);
        graphics.pose().scale(scale, scale);
    }

    private static void end(GuiGraphicsExtractor graphics) {
        graphics.pose().popMatrix();
    }
}
