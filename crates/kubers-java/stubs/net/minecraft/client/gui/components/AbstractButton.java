package net.minecraft.client.gui.components;

import net.minecraft.client.gui.ActiveTextCollector;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.input.InputWithModifiers;
import net.minecraft.network.chat.Component;

public abstract class AbstractButton extends AbstractWidget {
    public AbstractButton(int x, int y, int width, int height, Component message) {
        super(x, y, width, height, message);
    }

    public abstract void onPress(InputWithModifiers input);

    protected void extractDefaultLabel(ActiveTextCollector texts) {}

    protected final void extractDefaultSprite(GuiGraphicsExtractor graphics) {}

    /** Until 26.3. */
    protected void extractContents(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {}

    /** Since 26.4. */
    protected void extractContents(GuiGraphicsExtractor graphics) {}
}
