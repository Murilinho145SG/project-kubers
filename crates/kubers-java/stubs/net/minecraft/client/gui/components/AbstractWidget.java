package net.minecraft.client.gui.components;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.narration.NarratableEntry;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

public abstract class AbstractWidget implements Renderable, GuiEventListener, NarratableEntry {
    public boolean active;

    public AbstractWidget(int x, int y, int width, int height, Component message) {}

    /** Until 26.3. */
    protected void extractWidgetRenderState(
            GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {}

    /** Since 26.4. */
    protected void extractWidgetRenderState(GuiGraphicsExtractor graphics) {}

    protected abstract void updateWidgetNarration(NarrationElementOutput output);

    public int getX() {
        return 0;
    }

    public int getY() {
        return 0;
    }

    public void setX(int x) {}

    public void setY(int y) {}

    public int getRight() {
        return 0;
    }

    public int getBottom() {
        return 0;
    }

    public int getWidth() {
        return 0;
    }

    public int getHeight() {
        return 0;
    }

    public float getAlpha() {
        return 0;
    }

    public Component getMessage() {
        return null;
    }

    public void setTooltip(Tooltip tooltip) {}
}
