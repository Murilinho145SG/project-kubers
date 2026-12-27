package kubers.krs.game;

import java.util.ArrayDeque;
import java.util.Queue;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;

/**
 * Has one program run at a time. What a mod does in the world can bring about more for mods to know,
 * even for itself: that waits until the end of the tick. So mods that set each other off again and
 * again do not have the game stand still.
 */
final class Turns {
    private static final Logger LOG = LogManager.getLogger("kubers");
    private static final int MOST = 10_000;

    private final Queue<Runnable> waiting = new ArrayDeque<>();
    private boolean isTaken;

    boolean isTaken() {
        return isTaken;
    }

    void take() {
        isTaken = true;
    }

    void free() {
        isTaken = false;
    }

    void later(Runnable task) {
        if (waiting.size() < MOST) {
            waiting.add(task);
        } else if (waiting.size() == MOST) {
            LOG.warn("Mods have brought about too much in one tick, so they do not get to know all of it");
            // Tells it once, for one more is there now.
            waiting.add(() -> {});
        }
    }

    /** What comes up meanwhile is for the next tick. */
    void endTick() {
        for (int left = waiting.size(); left > 0; left--) {
            waiting.remove().run();
        }
    }

    void clear() {
        waiting.clear();
    }
}
