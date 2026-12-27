package net.minecraft.world;

import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.entity.BlockEntity;

public interface Container {
    int getContainerSize();

    boolean isEmpty();

    ItemStack getItem(int slot);

    ItemStack removeItem(int slot, int count);

    ItemStack removeItemNoUpdate(int slot);

    void setItem(int slot, ItemStack stack);

    void setChanged();

    boolean stillValid(Player player);

    void clearContent();

    default boolean canPlaceItem(int slot, ItemStack stack) {
        return false;
    }

    static boolean stillValidBlockEntity(BlockEntity entity, Player player) {
        return false;
    }
}
