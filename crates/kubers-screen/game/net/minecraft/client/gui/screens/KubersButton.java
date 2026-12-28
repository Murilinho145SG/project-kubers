package net.minecraft.client.gui.screens;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.network.chat.Component;

/** Opens the list of mods. It has kubers' logo, which is drawn dot by dot and needs no picture. */
final class KubersButton extends Button {
    /** Each letter is one of {@link #COLORS}, by its place in {@link #LETTERS}. */
    private static final String[] ROWS = {
        "......TT......",
        "....TTTTTT....",
        "..TTTTTTTTTT..",
        "TTTTTTTTTTTTTT",
        "llTTTTTTTTTTdd",
        "llllTTTTTTdddd",
        "CCllllTTddddCC",
        "ccCCllldddCCss",
        "ccccCCldCCssss",
        "OOccccCCssssOO",
        "ooOOcccsssOObb",
        "ooooOOcsOObbbb",
        "..ooooOObbbb..",
        "....ooobbb....",
        "......ob......",
    };

    private static final String LETTERS = "TldCcsOob";
    private static final int[] COLORS = {
        0x7FF0E4, 0x34CBBB, 0x1F9C90, 0xF6E9CB, 0xDCC69C, 0xB8A37C, 0xF29A5E, 0xE5742F, 0xBD5518,
    };

    /**
     * NeoForge's own words. Mods that lay out menus anew, such as FancyMenu, tell buttons by them, and
     * modpacks hide or move the one for the mods that way.
     */
    static final String KEY = "fml.menu.mods";

    /** Without NeoForge nobody has the words for it. */
    private static final Component NAME = Component.translatableWithFallback(KEY, "Mods");

    /** @param screen the one that it is on */
    KubersButton(int x, int y, int width, int height, Screen screen) {
        super(x, y, width, height, NAME, button -> KubersMenu.open(new KubersMods(screen)), DEFAULT_NARRATION);
        if (!hasRoomForName()) {
            setTooltip(Tooltip.create(NAME));
        }
    }

    private boolean hasRoomForName() {
        return getWidth() >= 60;
    }

    @Override
    protected void extractContents(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {
        draw(graphics);
    }

    @Override
    protected void extractContents(GuiGraphicsExtractor graphics) {
        draw(graphics);
    }

    /**
     * The game writes the name, so that mods can change how it looks. Once a modpack gives the button
     * other words, or none for a picture that has them, our logo would only be in the way.
     */
    private void draw(GuiGraphicsExtractor graphics) {
        extractDefaultSprite(graphics);
        boolean isOurs = getMessage().equals(NAME);
        if (hasRoomForName() || !isOurs) {
            extractDefaultLabel(graphics.textRendererForWidget(this, GuiGraphicsExtractor.HoveredTextEffects.NONE));
        }
        if (isOurs) {
            int width = ROWS[0].length();
            int left = getX() + (getWidth() - width) / 2;
            if (hasRoomForName()) {
                left -= (Minecraft.getInstance().font.width(NAME) + width) / 2 + 5;
            }
            logo(graphics, left, getY() + (getHeight() - ROWS.length) / 2, Math.round(getAlpha() * 255) << 24);
        }
    }

    private static void logo(GuiGraphicsExtractor graphics, int left, int top, int alpha) {
        for (int y = 0; y < ROWS.length; y++) {
            String row = ROWS[y];
            for (int from = 0, to; from < row.length(); from = to) {
                char letter = row.charAt(from);
                to = from + 1;
                while (to < row.length() && row.charAt(to) == letter) {
                    to++;
                }
                int color = LETTERS.indexOf(letter);
                if (color >= 0) {
                    graphics.fill(left + from, top + y, left + to, top + y + 1, alpha | COLORS[color]);
                }
            }
        }
    }
}
