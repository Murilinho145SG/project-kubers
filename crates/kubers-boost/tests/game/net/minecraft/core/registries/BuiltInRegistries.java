package net.minecraft.core.registries;

import net.minecraft.core.Registry;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.block.Block;

public class BuiltInRegistries {
    public static final Registry<Block> BLOCK = new Registry<>() {
        @Override
        public Identifier getKey(Block block) {
            return new Identifier(block.mod);
        }
    };
}
