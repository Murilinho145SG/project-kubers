package kubers.screen;

import java.lang.invoke.MethodHandles;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.IntSupplier;

/**
 * Where classes of the game and of NeoForge let kubers' in. It is in a jar of its own, among the classes that
 * Java itself starts with, for those are the only ones that the game sees with every loader.
 */
public final class Door {
    /** That of the window before the game, in {@code theme-default.json}. */
    private static final int BACKGROUND = 0xFF0C1117;

    private static final Map<String, byte[][]> CLASSES = new ConcurrentHashMap<>();

    private Door() {}

    /** Keeps the classes that are to go beside this one. */
    public static void prepare(String host, byte[]... classes) {
        CLASSES.put(host, classes);
    }

    /**
     * Called by such a class before anything else of it runs.
     *
     * @param host what only the class itself can give
     */
    public static void open(MethodHandles.Lookup host) throws IllegalAccessException {
        for (byte[] each : CLASSES.get(host.lookupClass().getName())) {
            host.defineClass(each);
        }
    }

    /** Called for the color of the screen, instead of what would tell Mojang's. */
    public static int background(IntSupplier theirs) {
        return BACKGROUND;
    }
}
