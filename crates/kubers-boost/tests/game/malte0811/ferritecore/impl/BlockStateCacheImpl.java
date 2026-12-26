package malte0811.ferritecore.impl;

import java.util.concurrent.atomic.AtomicInteger;

public class BlockStateCacheImpl {
    private static final AtomicInteger INSIDE = new AtomicInteger();
    public static volatile boolean clashed;

    public static void deduplicateCachePost() {
        if (INSIDE.incrementAndGet() > 1) {
            clashed = true;
        }
        Thread.onSpinWait();
        INSIDE.decrementAndGet();
    }
}
