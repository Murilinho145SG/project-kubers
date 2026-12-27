package kubers.screen;

import java.lang.invoke.MethodHandles;
import java.util.function.IntSupplier;

/**
 * Where the game's loading screen lets kubers' in. It is in a jar of its own, among the classes that
 * Java itself starts with, for those are the only ones that the game sees with every loader.
 */
public final class Door {
    /** That of the window before the game, in {@code theme-default.json}. */
    private static final int BACKGROUND = 0xFF0C1117;

    private static byte[][] classes = {};

    private Door() {}

    /** Keeps the classes that are to go beside the game's own. */
    public static void prepare(byte[]... all) {
        classes = all;
    }

    /**
     * Called by the loading screen before anything else of it runs.
     *
     * @param screen what only the class itself can give
     */
    public static void open(MethodHandles.Lookup screen) throws IllegalAccessException {
        for (byte[] each : classes) {
            screen.defineClass(each);
        }
    }

    /** Called for the color of the screen, instead of what would tell Mojang's. */
    public static int background(IntSupplier theirs) {
        return BACKGROUND;
    }
}
