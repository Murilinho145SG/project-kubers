package net.minecraft.core;

import java.util.Optional;
import java.util.stream.Stream;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;

public interface Registry<T> extends IdMap<T> {
    ResourceKey<? extends Registry<T>> key();

    Identifier getKey(T value);

    boolean containsKey(Identifier id);

    T getValue(Identifier id);

    default Optional<T> getOptional(Identifier id) {
        return null;
    }

    Optional<Holder.Reference<T>> get(Identifier id);

    Stream<Holder.Reference<T>> listElements();
}
