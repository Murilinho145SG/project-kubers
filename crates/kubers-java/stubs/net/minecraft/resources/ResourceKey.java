package net.minecraft.resources;

import net.minecraft.core.Registry;

public class ResourceKey<T> {
    public static <T> ResourceKey<T> create(ResourceKey<? extends Registry<T>> registry, Identifier id) {
        return null;
    }

    public Identifier identifier() {
        return null;
    }
}
