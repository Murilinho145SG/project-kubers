package net.minecraft.world.level.block.state.properties;

import java.util.List;
import java.util.Optional;

public abstract class Property<T extends Comparable<T>> {
    protected Property(String name, Class<T> type) {}

    public abstract List<T> getPossibleValues();

    public abstract String getName(T value);

    public abstract Optional<T> getValue(String name);

    public abstract int getInternalIndex(T value);
}
