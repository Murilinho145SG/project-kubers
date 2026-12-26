package net.minecraft.core;

import net.minecraft.resources.ResourceKey;
public interface Registry<T> extends Iterable<T> {
    ResourceKey<? extends Registry<T>> key();
}
