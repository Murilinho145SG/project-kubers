package net.minecraft.client.gui.screens;

import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.FittingMultiLineTextWidget;
import net.minecraft.network.chat.Component;

/** A mod's description, which can be scrolled when it is long. */
final class KubersText extends FittingMultiLineTextWidget {
    KubersText(int x, int y, int width, int height, Component text, Font font) {
        super(x, y, width, height, text, font);
    }

    /** As dark as the list beside it, where the game would have a black box. */
    @Override
    protected void extractBackground(GuiGraphicsExtractor graphics) {
        graphics.fill(getX(), getY(), getRight(), getBottom(), 0x70000000);
    }
}
