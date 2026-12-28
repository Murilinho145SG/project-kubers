package net.minecraft.client.gui.screens;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.ObjectSelectionList;
import net.minecraft.network.chat.Component;

/** A mod in the list. */
final class KubersRow extends ObjectSelectionList.Entry<KubersRow> {
    static final int HEIGHT = 30;
    private static final int ICON = 24;

    final KubersMod mod;

    KubersRow(KubersMod mod) {
        this.mod = mod;
    }

    @Override
    public Component getNarration() {
        return Component.literal(mod.name());
    }

    @Override
    public void extractContent(
            GuiGraphicsExtractor graphics, int mouseX, int mouseY, boolean isHovered, float partialTick) {
        draw(graphics);
    }

    @Override
    public void extractContent(GuiGraphicsExtractor graphics, boolean isHovered) {
        draw(graphics);
    }

    private void draw(GuiGraphicsExtractor graphics) {
        int x = getContentX();
        int y = getContentY() + (getContentHeight() - ICON) / 2;
        KubersIcons.draw(graphics, mod, x, y, ICON);
        int left = x + ICON + 5;
        line(graphics, mod.name(), left, y + 3, getContentRight() - left, 0xFFFFFFFF);
        line(graphics, mod.version(), left, y + 14, getContentRight() - left, 0xFF9AA7B4);
    }

    /** Writes as much of a line as there is room for. */
    static void line(GuiGraphicsExtractor graphics, String text, int x, int y, int width, int color) {
        Font font = Minecraft.getInstance().font;
        String shown = text;
        if (font.width(text) > width) {
            shown = font.plainSubstrByWidth(text, width - font.width("...")).stripTrailing() + "...";
        }
        graphics.text(font, shown, x, y, color);
    }
}
