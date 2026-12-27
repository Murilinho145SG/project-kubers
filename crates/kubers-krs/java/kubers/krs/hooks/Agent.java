package kubers.krs.hooks;

import java.io.IOException;
import java.lang.instrument.Instrumentation;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/**
 * Gets {@link HookEdits} into the game. Being an agent is what makes Java add this jar to its class
 * path, and it is there that NeoForge finds it.
 */
public final class Agent {
    private static List<Hook> hooks = List.of();

    /**
     * Where a mod wants to be asked. {@code hooks.rs} writes them down.
     *
     * @param name with that of its mod
     * @param type the class, with its package
     * @param takes the short names of what the method takes, or null when that is not told
     */
    record Hook(String name, String type, String method, boolean isAtEnd, List<String> takes) {
        static Hook read(String line) {
            String[] parts = line.split("\t", -1);
            List<String> takes = parts[4].isEmpty() ? List.of() : List.of(parts[4].split(","));
            return new Hook(
                    parts[0], parts[1], parts[2], parts[3].equals("end"), parts[4].equals("?") ? null : takes);
        }
    }

    private Agent() {}

    /** @param plan the file with the hooks */
    public static void premain(String plan, Instrumentation java) throws IOException {
        hooks = Files.readAllLines(Path.of(plan)).stream().map(Hook::read).toList();
    }

    static List<Hook> hooks() {
        return hooks;
    }
}
