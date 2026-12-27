package net.minecraft.world;

import java.util.List;
import net.minecraft.core.NonNullList;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.storage.ValueInput;
import net.minecraft.world.level.storage.ValueOutput;

public class ContainerHelper {
    public static ItemStack removeItem(List<ItemStack> items, int slot, int count) {
        return null;
    }

    public static ItemStack takeItem(List<ItemStack> items, int slot) {
        return null;
    }

    public static void saveAllItems(ValueOutput output, NonNullList<ItemStack> items) {}

    public static void loadAllItems(ValueInput input, NonNullList<ItemStack> items) {}
}
