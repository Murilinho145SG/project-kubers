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

    /** The one Minecraft 1.20.5 came with, the first that NeoForge has its own mods for. */
    private static final int OLDEST_JAVA = 21;

    public static void premain(String arguments, Instrumentation instrumentation) {
        try {
            String version = System.getProperty("java.specification.version");
            if (version.startsWith("1.") || Integer.parseInt(version) < OLDEST_JAVA) {
                return;
            }
            File file = new File(Agent.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            JarFile jar = new JarFile(file);
            // The loaders give each mod, and the game, a class loader of their own. The only
            // classes that all of them can see are the ones Java itself starts with.
            instrumentation.appendToBootstrapClassLoaderSearch(jar);
            ClassLoader editor = (ClassLoader) Class.forName("kubers.boost.EditorLoader", true, null)
                    .getMethod("open", JarFile.class)
                    .invoke(null, jar);
            editor.loadClass("kubers.boost.edit.GameEdits")
                    .getMethod("install", Instrumentation.class)
                    .invoke(null, instrumentation);
        } catch (Throwable error) {
            System.err.println("kubers: the game runs without its speedups: " + error);
        }
    }
}
