package net.neoforged.neoforge.registries;

import java.util.Iterator;
import java.util.LinkedHashSet;
import java.util.Set;
import net.minecraft.core.Registry;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockBehaviour.BlockStateBase;

public class NeoForgeRegistryCallbacks {
    public static class BlockCallbacks {
        public final Set<Block> addedBlocks = new LinkedHashSet<>();

        public void onBake(Registry<Block> registry) {
            // Minecraft 26.3 does it from a lambda, 26.1 did not.
            Runnable work = () -> {
                Iterator<Block> blocks = addedBlocks.iterator();
                while (blocks.hasNext()) {
                    Block block = blocks.next();
                    block.getStateDefinition().getPossibleStates().forEach(BlockStateBase::initCache);
                    // Only Minecraft 1.21.1 has this one.
                    block.getLootTable();
                }
                addedBlocks.clear();
            };
            work.run();
        }
    }
}
