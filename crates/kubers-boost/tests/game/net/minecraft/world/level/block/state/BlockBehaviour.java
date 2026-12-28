package net.minecraft.world.level.block.state;

import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import malte0811.ferritecore.impl.BlockStateCacheImpl;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.SupportType;
import net.minecraft.world.phys.shapes.VoxelShape;

public class BlockBehaviour {
    /** The mods at work right now, and those caught working twice at once. */
    private static final Set<String> BUSY = ConcurrentHashMap.newKeySet();
    public static final Set<String> CLASHES = ConcurrentHashMap.newKeySet();
    public static final Map<String, Boolean> THREADS = new ConcurrentHashMap<>();

    public static class BlockStateBase {
        private final Block block;
        public volatile boolean ready;

        public BlockStateBase(Block block) {
            this.block = block;
        }

        public VoxelShape getBlockSupportShape(Object level, Object pos) {
            return block.getBlockSupportShape(this, level, pos);
        }

        /** What the game keeps about a state. */
        public static class Cache {
            public int supporting;

            public Cache(BlockStateBase state) {
                for (int side = 0; side < 6; side++) {
                    for (SupportType type : SupportType.values()) {
                        if (type.isSupporting(state, "nowhere", "zero", side)) {
                            supporting++;
                        }
                    }
                }
            }
        }

        public void initCache() {
            boolean isMod = !block.mod.equals("minecraft");
            if (isMod && !BUSY.add(block.mod)) {
                CLASHES.add(block.mod);
            }
            THREADS.put(Thread.currentThread().getName(), true);
            try {
                Thread.sleep(1);
            } catch (InterruptedException error) {
                throw new IllegalStateException(error);
            }
            BlockStateCacheImpl.deduplicateCachePost();
            if (block.mod.equals("broken")) {
                throw new IllegalStateException("broken on " + Thread.currentThread().getName());
            }
            BUSY.remove(block.mod);
            ready = true;
        }
    }
}
