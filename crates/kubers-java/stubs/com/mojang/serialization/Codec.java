package com.mojang.serialization;

import com.mojang.serialization.codecs.PrimitiveCodec;
import com.mojang.serialization.codecs.UnboundedMapCodec;

public interface Codec<A> {
    // In place of a value that the game's own class gives.
    PrimitiveCodec<Integer> INT = absent();
    PrimitiveCodec<String> STRING = absent();

    static <K, V> UnboundedMapCodec<K, V> unboundedMap(Codec<K> keys, Codec<V> values) {
        return null;
    }

    private static <T> T absent() {
        return null;
    }
}
