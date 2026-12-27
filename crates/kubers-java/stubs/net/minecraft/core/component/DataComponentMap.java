package net.minecraft.core.component;

public interface DataComponentMap extends Iterable<TypedDataComponent<?>>, DataComponentGetter {
    public static class Builder {
        public <T> Builder set(DataComponentType<T> dataComponentType, T what) {
            return null;
        }
    }
}
