package net.minecraft.client.gui.screens;

import com.mojang.blaze3d.platform.NativeImage;
import java.io.IOException;
import java.io.InputStream;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentHashMap;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.renderer.texture.TextureContents;
import net.minecraft.client.renderer.texture.TextureManager;
import net.minecraft.client.renderer.texture.MipmapStrategy;
import net.minecraft.client.resources.metadata.texture.TextureMetadataSection;
import net.minecraft.resources.Identifier;

/**
 * The mods' icons. Some are bigger than the screen, so each is read and made small away from the
 * game's thread, once it is first in sight.
 */
final class KubersIcons {
    static final String PREFIX = "mod/";

    private static final int SIDE = 64;
    private static final int[] NONE = {};

    /** The dots of those that were read, by the name of their picture. */
    private static final Map<Identifier, int[]> READ = new ConcurrentHashMap<>();

    /** Whether the game has the picture already, for each that was asked for. */
    private static final Map<Identifier, Boolean> ASKED = new HashMap<>();

    private KubersIcons() {}

    /** Draws a mod's icon, or the first letter of its name while or when there is none. */
    static void draw(GuiGraphicsExtractor graphics, KubersMod mod, int x, int y, int side) {
        Identifier id = Identifier.fromNamespaceAndPath("kubers", PREFIX + mod.id().replaceAll("[^a-z0-9_.-]", "_"));
        if (isReady(id, mod)) {
            graphics.blit(id, x, y, x + side, y + side, 0, 1, 0, 1);
            return;
        }
        graphics.fill(x, y, x + side, y + side, 0xFF1C2630);
        String letter = mod.name().isBlank() ? "?" : mod.name().strip().substring(0, 1);
        var font = Minecraft.getInstance().font;
        graphics.text(font, letter, x + (side - font.width(letter)) / 2 + 1, y + side / 2 - 4, 0xFF7FF0E4);
    }

    private static boolean isReady(Identifier id, KubersMod mod) {
        Boolean isThere = ASKED.get(id);
        if (isThere == null) {
            ASKED.put(id, false);
            CompletableFuture.runAsync(() -> READ.put(id, read(mod)));
            return false;
        }
        if (!isThere && READ.getOrDefault(id, NONE).length > 0) {
            register(Minecraft.getInstance().getTextureManager(), id);
            ASKED.put(id, true);
            return true;
        }
        return isThere;
    }

    /** Only the one that this version of the game takes was brought along. */
    private static void register(TextureManager textures, Identifier id) {
        try {
            KubersPicture.register(textures, id);
        } catch (NoClassDefFoundError since) {
            KubersPictures.register(textures, id);
        }
    }

    /** Called when the game wants a picture, also once more after it has loaded its resources again. */
    static TextureContents contents(Identifier id) {
        int[] dots = READ.get(id);
        NativeImage image = new NativeImage(SIDE, SIDE, false);
        for (int i = 0; i < dots.length; i++) {
            image.setPixel(i % SIDE, i / SIDE, dots[i]);
        }
        return new TextureContents(image, new TextureMetadataSection(false, true, MipmapStrategy.MEAN, 0));
    }

    private static int[] read(KubersMod mod) {
        try (InputStream stream = mod.icon().open()) {
            if (stream == null) {
                return NONE;
            }
            try (NativeImage image = NativeImage.read(stream)) {
                return small(image.getPixels(), image.getWidth(), image.getHeight());
            }
        } catch (IOException | RuntimeException error) {
            System.err.println("kubers: the icon of " + mod.id() + " cannot be shown: " + error);
            return NONE;
        }
    }

    /** Fits a picture of any size into a square, by the mean of the dots that fall on each new one. */
    private static int[] small(int[] dots, int width, int height) {
        int longest = Math.max(width, height);
        int left = (longest - width) / 2;
        int top = (longest - height) / 2;
        int[] small = new int[SIDE * SIDE];
        for (int i = 0; i < small.length; i++) {
            int fromX = i % SIDE * longest / SIDE;
            int fromY = i / SIDE * longest / SIDE;
            int toX = Math.max(fromX + 1, (i % SIDE + 1) * longest / SIDE);
            int toY = Math.max(fromY + 1, (i / SIDE + 1) * longest / SIDE);
            long alpha = 0;
            long red = 0;
            long green = 0;
            long blue = 0;
            for (int y = Math.max(fromY - top, 0); y < Math.min(toY - top, height); y++) {
                for (int x = Math.max(fromX - left, 0); x < Math.min(toX - left, width); x++) {
                    int dot = dots[y * width + x];
                    int weight = dot >>> 24;
                    alpha += weight;
                    red += (long) weight * (dot >> 16 & 255);
                    green += (long) weight * (dot >> 8 & 255);
                    blue += (long) weight * (dot & 255);
                }
            }
            if (alpha > 0) {
                long all = (long) (toX - fromX) * (toY - fromY);
                small[i] = (int) (alpha / all << 24 | red / alpha << 16 | green / alpha << 8 | blue / alpha);
            }
        }
        return small;
    }
}
