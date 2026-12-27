package net.neoforged.neoforge.capabilities;

import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.ItemLike;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.neoforged.bus.api.Event;

public class RegisterCapabilitiesEvent extends Event {
    public <T, C> void registerBlock(BlockCapability<T, C> capability, IBlockCapabilityProvider<T, C> provider, Block... blocks) {}
    public <T, C> void registerItem(ItemCapability<T, C> capability, ICapabilityProvider<ItemStack, C, T> provider, ItemLike... items) {}

    public <T, C, E extends BlockEntity> void registerBlockEntity(
            BlockCapability<T, C> capability,
            BlockEntityType<E> type,
            ICapabilityProvider<? super E, C, T> provider) {}
}
