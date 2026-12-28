package kubers.boost;

/**
 * Remembers the shape that a block state holds others up with, while the game works out what to
 * keep about that state.
 *
 * <p>The game asks for it once for each side and each kind of support, 18 times in all, and many
 * mods put the shape together anew each time.
 */
public final class SupportShape {
    private static final ThreadLocal<SupportShape> CURRENT = ThreadLocal.withInitial(SupportShape::new);

    private Object state;
    private Object level;
    private Object pos;
    private Object shape;

    private SupportShape() {}

    /** Begins with a state, which this thread is asked about until {@link #end}. */
    public static void begin(Object state) {
        SupportShape current = CURRENT.get();
        current.state = state;
        current.shape = null;
    }

    public static void end() {
        begin(null);
    }

    /** Gives the shape if it was found for the very same question, and otherwise null. */
    public static Object known(Object state, Object level, Object pos) {
        SupportShape current = CURRENT.get();
        return current.state == state && current.level == level && current.pos == pos ? current.shape : null;
    }

    public static void found(Object shape, Object state, Object level, Object pos) {
        SupportShape current = CURRENT.get();
        if (current.state == state) {
            current.shape = shape;
            current.level = level;
            current.pos = pos;
        }
    }
}
