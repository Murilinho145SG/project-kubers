package kubers.screen;

import java.lang.instrument.Instrumentation;
import java.util.jar.JarFile;

/** Where the JVM starts the agent. Nothing here may stop the game from opening. */
public final class Agent {
    private Agent() {}

    /** @param door the jar with {@link Door} */
    public static void premain(String door, Instrumentation instrumentation) {
        try {
            instrumentation.appendToBootstrapClassLoaderSearch(new JarFile(door));
            instrumentation.addTransformer(new Edits(Agent.class.getPackage().getImplementationVersion()));
        } catch (Exception | LinkageError error) {
            System.err.println("kubers: the game loads without kubers' screen: " + error);
        }
    }
}
