package net.minecraft.network.chat;

public interface Component extends FormattedText {
    static MutableComponent literal(String text) {
        return null;
    }

    static MutableComponent translatable(String key) {
        return null;
    }

    static MutableComponent translatable(String key, Object... values) {
        return null;
    }

    static MutableComponent translatableWithFallback(String key, String fallback) {
        return null;
    }

    default String getString() {
        return null;
    }

    default String getString(int number) {
        return null;
    }
}
