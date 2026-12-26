package net.fabricmc.fabric.api.lookup.v1.item;

import net.minecraft.world.item.ItemStack;

public interface ItemApiLookup<A, C> {
    A find(ItemStack stack, C context);
    void registerFallback(ItemApiProvider<A, C> provider);
    interface ItemApiProvider<A, C> {
        A find(ItemStack stack, C context);
    }
}
