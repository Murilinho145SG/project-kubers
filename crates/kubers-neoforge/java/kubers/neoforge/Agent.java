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
import java.util.Map;
import java.util.jar.JarFile;

/**
 * Where the JVM starts kubers: before the launcher, which knows nothing of NeoForge and may tell
 * which class to run only later. So the game's main class is made to start NeoForge instead.
 */
public final class Agent {
    private static final String CLIENT = "net/minecraft/client/main/Main";
    private static final String SERVER = "net/minecraft/server/Main";

    private static List<String> neoForgeArguments = List.of();

    private static Path extraMods;

    private Agent() {}

    /**
     * @param files where {@link Install} put NeoForge, and when there are mods to show it, also the
     *     list of them and the jar that does so, with commas between
     */
    public static void premain(String files, Instrumentation instrumentation) throws IOException {
        String[] each = files.split(",");
        Path installed = Path.of(each[0]);
        if (each.length > 1) {
            extraMods = Path.of(each[1]);
            instrumentation.appendToSystemClassLoaderSearch(new JarFile(each[2]));
        }
        for (String library : Files.readAllLines(installed.resolve(Install.CLASS_PATH))) {
            Path jar = installed.resolve(Install.LIBRARIES).resolve(library);
            instrumentation.appendToSystemClassLoaderSearch(new JarFile(jar.toFile()));
        }
        neoForgeArguments = Files.readAllLines(installed.resolve(Install.ARGUMENTS));

        Map<String, byte[]> mains = Map.of(CLIENT, read("client-main"), SERVER, read("server-main"));
        instrumentation.addTransformer(new OldMods());
        instrumentation.addTransformer(new ClassFileTransformer() {
            @Override
            public byte[] transform(
                    ClassLoader loader, String name, Class<?> redefined, ProtectionDomain domain, byte[] bytes) {
                // The one that NeoForge loads itself is the real thing.
                return name != null && loader == ClassLoader.getSystemClassLoader() ? mains.get(name) : null;
            }
        });
    }

    private static byte[] read(String name) throws IOException {
        try (InputStream stream = Agent.class.getResourceAsStream(name)) {
            return stream.readAllBytes();
        }
    }

    /** The list of mods to show NeoForge, for the class that does so. */
    public static Path extraMods() {
        return extraMods;
    }

    /**
     * Called by the classes that took the place of the game's.
     *
     * @param side the class of NeoForge that starts this side of the game
     */
    public static void launch(String side, String[] arguments) throws Throwable {
        List<String> all = new ArrayList<>(List.of(arguments));
        all.addAll(neoForgeArguments);
        try {
            Class.forName("net.neoforged.fml.startup." + side)
                    .getMethod("main", String[].class)
                    .invoke(null, (Object) all.toArray(String[]::new));
        } catch (InvocationTargetException failure) {
            throw failure.getCause();
        }
    }
}
