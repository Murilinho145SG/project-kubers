package net.neoforged.neoforge.capabilities;

import net.minecraft.world.item.ItemStack;

public final class ItemCapability<T, C> {
    public T getCapability(ItemStack stack, C context) {
        return null;
    }
}
