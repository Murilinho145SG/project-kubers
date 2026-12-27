package net.minecraft.world.level.block.state.properties;

import java.util.List;
import java.util.Optional;
import net.minecraft.util.StringRepresentable;

public final class EnumProperty<T extends Enum<T> & StringRepresentable> extends Property<T> {
    private EnumProperty(String name, Class<T> type) {
        super(name, type);
    }

    @Override
    public List<T> getPossibleValues() {
        return null;
    }

    @Override
    public String getName(T value) {
        return null;
    }

    @Override
    public Optional<T> getValue(String name) {
        return null;
    }

    @Override
    public int getInternalIndex(T value) {
        return 0;
    }
}
