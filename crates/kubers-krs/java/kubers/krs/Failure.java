package kubers.krs;

/** A mod's program had an error, and has been stopped. */
public final class Failure extends Exception {
    private static final long serialVersionUID = 1;

    /** What went wrong. */
    public enum Kind {
        /** It does not even start. */
        CANNOT_START,
        /** It broke off. */
        ERROR,
        /** It took longer than the game can wait. */
        TOO_SLOW
    }

    private final Kind kind;

    Failure(Kind kind, String message, Throwable cause) {
        super(message, cause);
        this.kind = kind;
    }

    public Kind kind() {
        return kind;
    }
}
