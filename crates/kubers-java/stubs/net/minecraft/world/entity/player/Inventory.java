package net.minecraft.world.entity.player;

import java.util.function.Predicate;
import net.minecraft.world.Container;
import net.minecraft.world.item.ItemStack;

public class Inventory implements Container {
    public int clearOrCountMatchingItems(Predicate<ItemStack> which, int count, Container beside) {
        return 0;
    }

    public void placeItemBackInInventory(ItemStack stack) {}

    // Given by the constructor in the game.
    public final Player player;

    Inventory(Player player) {
        this.player = player;
    }

    @Override
    public int getContainerSize() {
        return 0;
    }

    @Override
    public boolean isEmpty() {
        return false;
    }

    @Override
    public ItemStack getItem(int slot) {
        return null;
    }

    @Override
    public ItemStack removeItem(int slot, int count) {
        return null;
    }

    @Override
    public ItemStack removeItemNoUpdate(int slot) {
        return null;
    }

    @Override
    public void setItem(int slot, ItemStack stack) {}

    @Override
    public void setChanged() {}

    @Override
    public boolean stillValid(Player player) {
        return false;
    }

    @Override
    public void clearContent() {}
}
