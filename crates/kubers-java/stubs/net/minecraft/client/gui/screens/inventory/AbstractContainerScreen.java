package net.minecraft.client.gui.screens.inventory;

import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.inventory.AbstractContainerMenu;

public abstract class AbstractContainerScreen<T extends AbstractContainerMenu> extends Screen
        implements MenuAccess<T> {
    protected int inventoryLabelY;
    protected final T menu;
    protected int leftPos;
    protected int topPos;

    public AbstractContainerScreen(T menu, Inventory inventory, Component title, int width, int height) {
        super(title);
        this.menu = menu;
    }

    protected void extractLabels(GuiGraphicsExtractor graphics, int mouseX, int mouseY) {}

    protected void extractTooltip(GuiGraphicsExtractor graphics, int mouseX, int mouseY) {}

    protected boolean isHovering(int x, int y, int width, int height, double mouseX, double mouseY) {
        return false;
    }
}
