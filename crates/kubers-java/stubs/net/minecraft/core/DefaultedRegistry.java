package net.minecraft.core;

import net.minecraft.resources.Identifier;

public interface DefaultedRegistry<T> extends Registry<T> {
    @Override
    Identifier getKey(T value);

    @Override
    T getValue(Identifier id);
}
