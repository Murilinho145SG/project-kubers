package kubers.boost;

import java.util.ArrayList;
import java.util.List;
import java.util.Queue;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.concurrent.atomic.AtomicReference;

/**
 * Threads that share out work which the game would do in one.
 *
 * <p>Mods are written for a single thread, so the work comes in groups: groups run side by side, but
 * what is in one runs in order, never alongside itself.
 */
final class Workers {
    /** More than this only gets in the way of what else is loading. */
    private static final int MOST = 8;

    private Workers() {}

    /**
     * Runs every group and waits for them all. The groups given first start first.
     *
     * @return what went wrong first, or null; the groups that had not started are then skipped
     */
    static Throwable run(List<Runnable> groups) throws InterruptedException {
        Queue<Runnable> waiting = new ConcurrentLinkedQueue<>(groups);
        AtomicReference<Throwable> failure = new AtomicReference<>();
        ClassLoader loader = Thread.currentThread().getContextClassLoader();
        List<Thread> threads = new ArrayList<>();
        for (int i = 0; i < count(groups.size()); i++) {
            Thread thread = new Thread(() -> work(waiting, failure), "kubers-worker-" + i);
            thread.setDaemon(true);
            thread.setContextClassLoader(loader);
            thread.start();
            threads.add(thread);
        }
        for (Thread thread : threads) {
            thread.join();
        }
        return failure.get();
    }

    private static int count(int groups) {
        return Math.min(groups, Math.clamp(Runtime.getRuntime().availableProcessors() - 1, 1, MOST));
    }

    private static void work(Queue<Runnable> waiting, AtomicReference<Throwable> failure) {
        Runnable group;
        while (failure.get() == null && (group = waiting.poll()) != null) {
            try {
                group.run();
            } catch (Throwable error) {
                failure.compareAndSet(null, error);
            }
        }
    }
}
