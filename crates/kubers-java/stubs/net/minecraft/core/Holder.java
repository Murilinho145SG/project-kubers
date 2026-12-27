package net.minecraft.core;

import net.minecraft.tags.TagKey;

public interface Holder<T> {
    class Reference<T> implements Holder<T> {}

    default boolean is(TagKey<T> tag) {
        return false;
    }

    default String getRegisteredName() {
        return null;
    }
}
