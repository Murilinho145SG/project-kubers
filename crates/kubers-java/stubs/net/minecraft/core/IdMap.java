package net.minecraft.core;

public interface IdMap<T> extends Iterable<T> {
    int getId(T value);

    T byId(int number);
}
