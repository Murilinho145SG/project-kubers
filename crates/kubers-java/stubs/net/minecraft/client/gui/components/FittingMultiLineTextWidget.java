package net.minecraft.client.gui.components;

import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

public class FittingMultiLineTextWidget extends AbstractWidget {
    public FittingMultiLineTextWidget(int x, int y, int width, int height, Component text, Font font) {
        super(x, y, width, height, text);
    }

    protected void extractBackground(GuiGraphicsExtractor graphics) {}

    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {}
}
