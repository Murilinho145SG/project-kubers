package net.minecraft.world.level.block.state;

import com.google.common.collect.ImmutableList;
import net.minecraft.world.level.block.state.properties.Property;

public class StateDefinition<O, S extends StateHolder<O, S>> {
    public static class Builder<O, S extends StateHolder<O, S>> {
        public Builder<O, S> add(Property<?>... properties) {
            return null;
        }
    }

    public ImmutableList<S> getPossibleStates() {
        return null;
    }
}
