package net.minecraft.world.level.block.state;

import net.minecraft.world.level.block.state.properties.Property;

public class StateDefinition<O, S extends StateHolder<O, S>> {
    public static class Builder<O, S extends StateHolder<O, S>> {
        public Builder<O, S> add(Property<?>... properties) {
            return null;
        }
    }
}
