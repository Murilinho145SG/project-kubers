package kubers.bridge;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * What kubers decided to load, before Java started.
 *
 * @param wideners the files that open up what the game keeps to itself
 * @param mixins the packages that their mixins are in
 * @param fabricIds what mods call themselves, by what NeoForge knows them as, where that differs
 */
record Plan(List<Widener> wideners, List<String> mixins, Map<String, String> fabricIds) {
    record Widener(Path jar, String file) {}

    static Plan read(Path file) throws IOException {
        Path jar = null;
        List<Widener> wideners = new ArrayList<>();
        List<String> mixins = new ArrayList<>();
        Map<String, String> fabricIds = new HashMap<>();
        for (String line : Files.readAllLines(file)) {
            int space = line.indexOf(' ');
            String value = line.substring(space + 1);
            switch (line.substring(0, space)) {
                case "jar" -> jar = Path.of(value);
                case "open" -> wideners.add(new Widener(jar, value));
                case "mixins" -> mixins.add(value + ".");
                case "call" -> {
                    String[] ids = value.split(" ");
                    fabricIds.put(ids[0], ids[1]);
                }
                default -> throw new IOException("unknown instruction: " + line);
            }
        }
        return new Plan(wideners, mixins, fabricIds);
    }
}
