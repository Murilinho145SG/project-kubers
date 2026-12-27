package kubers.krs;

import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;

/**
 * Interrupts the thread that made it, unless it is closed in time. Programs stop when their thread
 * is interrupted. The game does not take that well, so not while the program has it do something.
 */
final class TimeLimit implements AutoCloseable {
    private static final ScheduledExecutorService CLOCK = Executors.newSingleThreadScheduledExecutor(
            task -> Thread.ofPlatform().daemon().name("kubers time limit").unstarted(task));

    private final Thread thread = Thread.currentThread();
    private final ScheduledFuture<?> alarm;
    private boolean over;
    private boolean inGame;
    private boolean passed;

    TimeLimit(long milliseconds) {
        alarm = CLOCK.schedule(this::pass, milliseconds, TimeUnit.MILLISECONDS);
    }

    private synchronized void pass() {
        if (!over) {
            passed = true;
            if (!inGame) {
                thread.interrupt();
            }
        }
    }

    synchronized void enterGame() {
        inGame = true;
    }

    /** Has the program stop now if its time was over meanwhile. */
    synchronized void leaveGame() {
        inGame = false;
        if (passed) {
            thread.interrupt();
        }
    }

    synchronized boolean passed() {
        return passed;
    }

    /** From here on the thread is not interrupted, and what came of an interruption is undone. */
    @Override
    public synchronized void close() {
        over = true;
        alarm.cancel(false);
        if (passed) {
            Thread.interrupted();
        }
    }
}
