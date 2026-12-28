package kubers.skins;

import java.io.File;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.net.URL;
import java.net.URLClassLoader;

/**
 * Where the JVM starts the agent. Nothing here may stop the game from opening.
 *
 * <p>Compiled for old versions of Java, which could not even load what does the work.
 */
public final class Agent {
    private Agent() {}

    /** The one of Minecraft 1.20.2, the first that asks for textures the way that is edited. */
    private static final int OLDEST_JAVA = 17;

    /** Takes the player's UUID and what the game is to be told of their skin, with a colon between. */
    public static void premain(String arguments, Instrumentation instrumentation) {
        try {
            String version = System.getProperty("java.specification.version");
            if (version.startsWith("1.") || Integer.parseInt(version) < OLDEST_JAVA) {
                return;
            }
            String[] parts = arguments.split(":", 2);
            File own = new File(
                    Agent.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            URL editor = new File(own.getParentFile(), "editor.jar").toURI().toURL();
            // Apart from the game, which brings an ASM of its own. It has to stay open for as long
            // as the game runs.
            @SuppressWarnings("resource")
            ClassLoader loader = new URLClassLoader(
                    new URL[] {editor}, ClassLoader.getSystemClassLoader().getParent());
            Object edit = loader.loadClass("kubers.skins.edit.SkinEdit")
                    .getConstructor(String.class, String.class)
                    .newInstance(parts[0], parts[1]);
            instrumentation.addTransformer((ClassFileTransformer) edit);
        } catch (Throwable error) {
            System.err.println("kubers: the game runs without the player's skin: " + error);
        }
    }
}
