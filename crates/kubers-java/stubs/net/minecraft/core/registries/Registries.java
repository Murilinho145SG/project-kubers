package net.minecraft.core.registries;

import net.minecraft.core.Registry;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.item.CreativeModeTab;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.Block;

public class Registries {
    public static final ResourceKey<Registry<Block>> BLOCK = absent();
    public static final ResourceKey<Registry<Item>> ITEM = absent();
    public static final ResourceKey<Registry<CreativeModeTab>> CREATIVE_MODE_TAB = absent();

    private static <T> T absent() {
        return null;
    }
}
