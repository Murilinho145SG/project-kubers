package net.minecraft.core.registries;

import net.minecraft.commands.synchronization.ArgumentTypeInfo;
import net.minecraft.core.DefaultedRegistry;
import net.minecraft.core.Registry;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntityType;

public class BuiltInRegistries {
    public static final DefaultedRegistry<Block> BLOCK = absent();
    public static final DefaultedRegistry<Item> ITEM = absent();
    public static final Registry<BlockEntityType<?>> BLOCK_ENTITY_TYPE = absent();
    public static final Registry<ArgumentTypeInfo<?, ?>> COMMAND_ARGUMENT_TYPE = absent();

    private static <T> T absent() {
        return null;
    }
}
