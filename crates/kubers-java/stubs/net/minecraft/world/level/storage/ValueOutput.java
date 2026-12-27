package net.minecraft.world.level.storage;

import com.mojang.serialization.Codec;

public interface ValueOutput {
    <T> void store(String key, Codec<T> codec, T value);

    void putInt(String key, int value);

    ValueOutput child(String text);
}
