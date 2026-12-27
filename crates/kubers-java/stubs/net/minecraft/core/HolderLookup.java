package net.minecraft.core;

public interface HolderLookup<T> extends HolderGetter<T> {
    public interface RegistryLookup<T> extends HolderLookup<T>, HolderOwner<T> {}
}
