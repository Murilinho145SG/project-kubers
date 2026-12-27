package net.minecraft.core;

import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;

public interface Registry<T> extends Iterable<T> {
    ResourceKey<? extends Registry<T>> key();

    Identifier getKey(T value);

    boolean containsKey(Identifier id);

    T getValue(Identifier id);
}
