package net.minecraft.world.inventory;

import net.minecraft.core.NonNullList;
import net.minecraft.world.Container;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;

public abstract class AbstractContainerMenu {
    public final NonNullList<Slot> slots;
    public final int containerId;

    protected AbstractContainerMenu(MenuType<?> type, int id) {
        slots = null;
        containerId = id;
    }

    protected Slot addSlot(Slot slot) {
        return null;
    }

    protected void addStandardInventorySlots(Container inventory, int x, int y) {}

    protected void addDataSlots(ContainerData data) {}

    protected boolean moveItemStackTo(ItemStack stack, int from, int to, boolean backwards) {
        return false;
    }

    public void broadcastChanges() {}

    public boolean clickMenuButton(Player player, int button) {
        return false;
    }

    public abstract ItemStack quickMoveStack(Player player, int slot);

    public abstract boolean stillValid(Player player);

    public static int getRedstoneSignalFromContainer(Container container) {
        return 0;
    }
}
