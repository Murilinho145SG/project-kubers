package net.minecraft.world.entity.player;

import java.util.function.Predicate;
import net.minecraft.world.Container;
import net.minecraft.world.item.ItemStack;

public class Inventory implements Container {
    public int clearOrCountMatchingItems(Predicate<ItemStack> which, int count, Container beside) {
        return 0;
    }

    public void placeItemBackInInventory(ItemStack stack) {}
}
