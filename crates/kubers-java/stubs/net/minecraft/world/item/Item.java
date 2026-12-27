package net.minecraft.world.item;

import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.ItemLike;

public class Item implements ItemLike {
    public static class Properties {
        public Properties setId(ResourceKey<Item> id) {
            return null;
        }

        public Properties useBlockDescriptionPrefix() {
            return null;
        }
    }
}
