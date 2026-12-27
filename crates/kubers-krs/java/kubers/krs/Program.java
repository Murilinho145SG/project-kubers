package kubers.krs;

import java.util.function.Consumer;

/**
 * A mod's program. One that has an error is stopped, and starts afresh the next time it is needed,
 * from what it last gave to be kept.
 */
public final class Program {
    private static final byte[] NOTHING = {};

    private final Consumer<String> log;
    private final byte[] bytes;
    private Code code;
    private Running running;
    private byte[] kept = NOTHING;

    /** @param log takes what the program has to say to those who look into it */
    public Program(byte[] bytes, Consumer<String> log) {
        this.bytes = bytes;
        this.log = log;
    }

    /** Starts the program, unless it runs already. */
    public synchronized void start() throws Failure {
        if (code == null) {
            code = Code.compile(bytes);
        }
        if (running == null) {
            running = new Running(code, kept, log);
        }
    }

    /**
     * Starts the program anew, for another world.
     *
     * @param saved what {@link #save} gave when the world was last open, or null
     */
    public synchronized void open(byte[] saved) throws Failure {
        running = null;
        kept = saved == null ? NOTHING : saved;
        start();
    }

    /**
     * What is to be kept with the world, or null when there is nothing newer than what was given
     * last.
     */
    public synchronized byte[] save() throws Failure {
        if (running == null) {
            return null;
        }
        try {
            kept = running.save();
            return kept;
        } catch (Failure failure) {
            running = null;
            throw failure;
        }
    }

    /**
     * Has another version of the program take over, which gets what this one wants to have kept. When
     * the new one cannot start with that, this one goes on.
     */
    public void replace(byte[] by) throws Failure {
        // Takes a while, in which the game can go on.
        Code next = Code.compile(by);
        synchronized (this) {
            byte[] state = kept;
            if (running != null) {
                try {
                    state = running.save();
                } catch (Failure failure) {
                    // Likely what the new version is to mend.
                    running = null;
                }
            }
            running = new Running(next, state, log);
            code = next;
            kept = state;
        }
    }

    /**
     * Tells the program what happened.
     *
     * @return whether it did anything
     */
    public boolean tell(World world, Event event) throws Failure {
        return with(running -> running.tell(world, event));
    }

    /**
     * Asks the program about something that is about to happen.
     *
     * @return what it has to say, or null when all is to go on
     */
    public Answer ask(World world, Event event) throws Failure {
        return with(running -> running.ask(world, event));
    }

    private interface Use<T> {
        T of(Running running) throws Failure;
    }

    private synchronized <T> T with(Use<T> use) throws Failure {
        start();
        try {
            return use.of(running);
        } catch (Failure failure) {
            running = null;
            throw failure;
        }
    }
}
