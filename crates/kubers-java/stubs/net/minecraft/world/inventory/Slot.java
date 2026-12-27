package net.minecraft.world.inventory;

import net.minecraft.world.Container;
import net.minecraft.world.item.ItemStack;

public class Slot {
    // In place of the value that the constructor gives in the game.
    public final int x;
    public final int y;

    public Slot(Container container, int slot, int x, int y) {
        this.x = x;
        this.y = y;
    }

    public boolean mayPlace(ItemStack stack) {
        return false;
    }

    public ItemStack getItem() {
        return null;
    }

    public boolean hasItem() {
        return false;
    }

    public void setByPlayer(ItemStack stack) {}

    public void setChanged() {}
}
