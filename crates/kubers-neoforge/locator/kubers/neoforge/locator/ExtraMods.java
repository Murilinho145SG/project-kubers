package kubers.neoforge.locator;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;
import kubers.neoforge.Agent;
import net.neoforged.neoforgespi.ILaunchContext;
import net.neoforged.neoforgespi.locating.IDiscoveryPipeline;
import net.neoforged.neoforgespi.locating.IModFileCandidateLocator;
import net.neoforged.neoforgespi.locating.IncompatibleFileReporting;
import net.neoforged.neoforgespi.locating.ModFileDiscoveryAttributes;

/** Shows NeoForge mods that are not in the mods folder, and keeps it from files there that it cannot load. */
public final class ExtraMods implements IModFileCandidateLocator {
    /** Before the mods folder is looked through, for what is known by then is passed over. */
    @Override
    public int getPriority() {
        return HIGHEST_SYSTEM_PRIORITY + 1;
    }

    @Override
    public void findCandidates(ILaunchContext context, IDiscoveryPipeline pipeline) {
        Path mods = context.gameDirectory().resolve("mods");
        try {
            for (String line : Files.readAllLines(Agent.extraMods())) {
                int space = line.indexOf(' ');
                String value = line.substring(space + 1);
                switch (line.substring(0, space)) {
                    case "hide" -> context.addLocated(mods.resolve(value));
                    case "load" -> {
                        Path jar = Path.of(value);
                        if (!isThereAlready(jar)) {
                            pipeline.addPath(
                                    jar, ModFileDiscoveryAttributes.DEFAULT, IncompatibleFileReporting.ERROR);
                        }
                    }
                    default -> throw new IOException("unknown instruction: " + line);
                }
            }
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    /**
     * Whether a jar is a library that the game or NeoForge itself runs on. Mods bring their own
     * copies, and Java does not go on when the same class comes from two places.
     */
    private static boolean isThereAlready(Path jar) throws IOException {
        try (ZipFile file = new ZipFile(jar.toFile())) {
            List<String> classes = file.stream()
                    .map(ZipEntry::getName)
                    .filter(name -> name.endsWith(".class")
                            && !name.startsWith("META-INF/")
                            && !name.endsWith("-info.class"))
                    .toList();
            // Most are told apart by a single one. A mod may hold some of a library, though, and
            // another version of a library a few more classes.
            return !classes.isEmpty()
                    && isThere(classes.get(0))
                    && classes.stream().filter(ExtraMods::isThere).count() * 2 > classes.size();
        }
    }

    private static boolean isThere(String name) {
        return ClassLoader.getSystemResource(name) != null;
    }

    @Override
    public String toString() {
        return "kubers";
    }
}
