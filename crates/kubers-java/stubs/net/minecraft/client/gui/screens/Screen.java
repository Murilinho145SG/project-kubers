package net.minecraft.client.gui.screens;

import java.util.List;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Renderable;
import net.minecraft.client.gui.components.events.GuiEventListener;
import net.minecraft.client.gui.narration.NarratableEntry;
import net.minecraft.network.chat.Component;

public abstract class Screen {
    protected final Minecraft minecraft;
    protected final Font font;
    public int width;
    public int height;

    protected Screen(Component title) {
        minecraft = null;
        font = null;
    }

    protected <T extends GuiEventListener & Renderable & NarratableEntry> T addRenderableWidget(T widget) {
        return null;
    }

    protected void init() {}

    protected void setInitialFocus() {}

    protected void setInitialFocus(GuiEventListener widget) {}

    protected void removeWidget(GuiEventListener widget) {}

    public List<? extends GuiEventListener> children() {
        return null;
    }

    public void onClose() {}

    public void extractBackground(GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {}
}
