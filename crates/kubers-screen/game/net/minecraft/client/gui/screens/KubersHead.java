package net.minecraft.client.gui.screens;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.AbstractWidget;
import net.minecraft.client.gui.narration.NarrationElementOutput;
import net.minecraft.network.chat.Component;

/** What stands above a mod's description: its icon, its name and who made it. */
final class KubersHead extends AbstractWidget {
    static final int HEIGHT = 36;

    private final KubersMod mod;

    KubersHead(int x, int y, int width, KubersMod mod) {
        super(x, y, width, HEIGHT, Component.literal(mod.name()));
        this.mod = mod;
        // Nothing happens at a click.
        active = false;
    }

    @Override
    protected void extractWidgetRenderState(
            GuiGraphicsExtractor graphics, int mouseX, int mouseY, float partialTick) {
        draw(graphics);
    }

    @Override
    protected void extractWidgetRenderState(GuiGraphicsExtractor graphics) {
        draw(graphics);
    }

    /** The list reads the name out already. */
    @Override
    protected void updateWidgetNarration(NarrationElementOutput output) {}

    private void draw(GuiGraphicsExtractor graphics) {
        KubersIcons.draw(graphics, mod, getX(), getY(), HEIGHT);
        int left = getX() + HEIGHT + 6;
        int width = getRight() - left;
        KubersRow.line(graphics, mod.name(), left, getY() + 3, width, 0xFF7FF0E4);
        KubersRow.line(graphics, mod.about(), left, getY() + 15, width, 0xFF9AA7B4);
        if (!mod.authors().isEmpty()) {
            String authors = Component.translatable("book.byAuthor", mod.authors()).getString();
            KubersRow.line(graphics, authors, left, getY() + 26, width, 0xFF9AA7B4);
        }
    }
}
