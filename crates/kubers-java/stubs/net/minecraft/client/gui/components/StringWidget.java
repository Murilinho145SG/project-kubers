package net.minecraft.client.gui.components;

import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

public class StringWidget extends AbstractWidget {
    public StringWidget(Component text, Font font) {
        super(0, 0, 0, 0, text);
    }

    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {}
}
