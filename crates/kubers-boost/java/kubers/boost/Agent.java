package kubers.boost;

import java.io.File;
import java.lang.instrument.Instrumentation;
import java.util.jar.JarFile;

/**
 * Where the JVM starts the agent. Nothing here may stop the game from opening.
 *
 * <p>This class alone is compiled for old versions of Java, which could not even load the others.
 */
public final class Agent {
    private Agent() {}

    /** The first Java with the class file API, which the edits are made with. */
    private static final int OLDEST_JAVA = 24;

    public static void premain(String arguments, Instrumentation instrumentation) {
        try {
            String version = System.getProperty("java.specification.version");
            if (version.startsWith("1.") || Integer.parseInt(version) < OLDEST_JAVA) {
                return;
            }
            // The loaders give each mod, and the game, a class loader of their own. The only
            // classes that all of them can see are the ones Java itself starts with.
            File jar = new File(Agent.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            instrumentation.appendToBootstrapClassLoaderSearch(new JarFile(jar));
            Class.forName("kubers.boost.GameEdits", true, null)
                    .getMethod("install", Instrumentation.class)
                    .invoke(null, instrumentation);
        } catch (Throwable error) {
            System.err.println("kubers: the game runs without its speedups: " + error);
        }
    }
}
