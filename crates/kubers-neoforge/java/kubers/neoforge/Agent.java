package kubers.neoforge;

import java.io.IOException;
import java.io.InputStream;
import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.lang.reflect.InvocationTargetException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.ProtectionDomain;
import java.util.ArrayList;
import java.util.List;
import java.util.jar.JarFile;

/**
 * Where the JVM starts kubers: before the launcher, which knows nothing of NeoForge and may tell
 * which class to run only later. So the game's main class is made to start NeoForge instead.
 */
public final class Agent {
    private static final String MAIN = "net/minecraft/client/main/Main";

    private static List<String> neoForgeArguments = List.of();

    private Agent() {}

    /** @param folder where {@link Install} put NeoForge */
    public static void premain(String folder, Instrumentation instrumentation) throws IOException {
        Path installed = Path.of(folder);
        for (String library : Files.readAllLines(installed.resolve(Install.CLASS_PATH))) {
            Path jar = installed.resolve(Install.LIBRARIES).resolve(library);
            instrumentation.appendToSystemClassLoaderSearch(new JarFile(jar.toFile()));
        }
        neoForgeArguments = Files.readAllLines(installed.resolve(Install.ARGUMENTS));

        byte[] main;
        try (InputStream stream = Agent.class.getResourceAsStream("client-main")) {
            main = stream.readAllBytes();
        }
        instrumentation.addTransformer(new ClassFileTransformer() {
            @Override
            public byte[] transform(
                    ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
                // The one that NeoForge loads itself is the real thing.
                return MAIN.equals(name) && loader == ClassLoader.getSystemClassLoader() ? main : null;
            }
        });
    }

    /** Called by the class that took the place of the game's. */
    public static void launch(String[] arguments) throws Throwable {
        List<String> all = new ArrayList<>(List.of(arguments));
        all.addAll(neoForgeArguments);
        try {
            Class.forName("net.neoforged.fml.startup.Client")
                    .getMethod("main", String[].class)
                    .invoke(null, (Object) all.toArray(String[]::new));
        } catch (InvocationTargetException failure) {
            throw failure.getCause();
        }
    }
}
