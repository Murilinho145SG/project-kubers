package net.neoforged.neoforge.network;

import net.minecraft.network.RegistryFriendlyByteBuf;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.inventory.AbstractContainerMenu;

public interface IContainerFactory<T extends AbstractContainerMenu> {
    T create(int id, Inventory inventory, RegistryFriendlyByteBuf about);
}
