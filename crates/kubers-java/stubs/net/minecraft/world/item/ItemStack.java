package net.minecraft.world.item;

import net.minecraft.world.level.ItemLike;

public final class ItemStack {
    public ItemStack(ItemLike item) {}

    public ItemStack(ItemLike item, int count) {}

    public boolean isEmpty() {
        return false;
    }

    public Item getItem() {
        return null;
    }

    public int getMaxStackSize() {
        return 0;
    }
}
