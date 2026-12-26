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
 * @param hidden the files in the mods folder that NeoForge must leave alone
 * @param guests the jars to load beside its own mods
 * @param mixins the packages that their mixins are in
 * @param fabricIds what mods call themselves, by what NeoForge knows them as, where that differs
 */
record Plan(List<String> hidden, List<Guest> guests, List<String> mixins, Map<String, String> fabricIds) {
    /**
     * A jar to load.
     *
     * @param accessWidener the file in it that opens up what the game keeps to itself, or null
     */
    record Guest(Path jar, String accessWidener) {}

    static Plan read(Path file) throws IOException {
        List<String> hidden = new ArrayList<>();
        List<Guest> guests = new ArrayList<>();
        List<String> mixins = new ArrayList<>();
        Map<String, String> fabricIds = new HashMap<>();
        for (String line : Files.readAllLines(file)) {
            int space = line.indexOf(' ');
            String value = line.substring(space + 1);
            switch (line.substring(0, space)) {
                case "hide" -> hidden.add(value);
                case "load" -> guests.add(new Guest(Path.of(value).toAbsolutePath(), null));
                case "open" -> guests.add(new Guest(guests.removeLast().jar(), value));
                case "mixins" -> mixins.add(value + ".");
                case "call" -> {
                    String[] ids = value.split(" ");
                    fabricIds.put(ids[0], ids[1]);
                }
                default -> throw new IOException("unknown instruction: " + line);
            }
        }
        return new Plan(hidden, guests, mixins, fabricIds);
    }
}
