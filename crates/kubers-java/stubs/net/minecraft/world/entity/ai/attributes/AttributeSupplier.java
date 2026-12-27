package net.minecraft.world.entity.ai.attributes;

import net.minecraft.core.Holder;

public class AttributeSupplier {
    public boolean hasAttribute(Holder<Attribute> attribute) {
        return false;
    }

    public double getBaseValue(Holder<Attribute> attribute) {
        return 0;
    }

    public static class Builder {
        public Builder() {}

        public Builder(AttributeSupplier from) {}

        public Builder add(Holder<Attribute> attribute, double value) {
            return null;
        }

        public AttributeSupplier build() {
            return null;
        }
    }
}
