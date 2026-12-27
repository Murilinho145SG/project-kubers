package kubers.neoforge.locator;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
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
                    case "load" -> pipeline.addPath(
                            Path.of(value), ModFileDiscoveryAttributes.DEFAULT, IncompatibleFileReporting.ERROR);
                    default -> throw new IOException("unknown instruction: " + line);
                }
            }
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    @Override
    public String toString() {
        return "kubers";
    }
}
