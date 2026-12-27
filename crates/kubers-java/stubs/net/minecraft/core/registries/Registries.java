package net.minecraft.core.registries;

import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.inventory.MenuType;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.entity.BlockEntityType;
import net.minecraft.world.level.material.Fluid;

public class Registries {
    public static final ResourceKey<Registry<Block>> BLOCK = absent();
    public static final ResourceKey<Registry<Item>> ITEM = absent();
    public static final ResourceKey<Registry<CreativeModeTab>> CREATIVE_MODE_TAB = absent();

    private static <T> T absent() {
        return null;
    }

    public static final ResourceKey<Registry<BlockEntityType<?>>> BLOCK_ENTITY_TYPE = absent();
    public static final ResourceKey<Registry<MenuType<?>>> MENU = absent();

    public static final ResourceKey<Registry<EntityType<?>>> ENTITY_TYPE = absent();

    public static final ResourceKey<Registry<Fluid>> FLUID = null;
}
