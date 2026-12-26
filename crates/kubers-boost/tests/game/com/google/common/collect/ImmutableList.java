package com.google.common.collect;

import java.util.AbstractList;
import java.util.List;
import java.util.function.Consumer;

public final class ImmutableList<T> extends AbstractList<T> {
    private final List<T> items;

    private ImmutableList(List<T> items) {
        this.items = items;
    }

    @SafeVarargs
    public static <T> ImmutableList<T> of(T... items) {
        return new ImmutableList<>(List.of(items));
    }

    @Override
    public T get(int index) {
        return items.get(index);
    }

    @Override
    public int size() {
        return items.size();
    }

    @Override
    public void forEach(Consumer<? super T> action) {
        items.forEach(action);
    }
}
