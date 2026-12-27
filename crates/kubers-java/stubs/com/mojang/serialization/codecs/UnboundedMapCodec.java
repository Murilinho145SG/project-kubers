package com.mojang.serialization.codecs;

import com.mojang.serialization.Codec;
import java.util.Map;

public abstract class UnboundedMapCodec<K, V> implements Codec<Map<K, V>> {}
