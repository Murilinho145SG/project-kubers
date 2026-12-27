package net.minecraft.network.chat;

public interface Component {
    static MutableComponent literal(String text) {
        return null;
    }

    static MutableComponent translatable(String key) {
        return null;
    }

    static MutableComponent translatable(String key, Object... values) {
        return null;
    }

    default String getString() {
        return null;
    }
}
