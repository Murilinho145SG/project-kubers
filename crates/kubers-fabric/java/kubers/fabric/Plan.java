package kubers.fabric;

import com.google.gson.Gson;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import net.fabricmc.api.EnvType;

/**
 * What kubers decided to load, before Java started.
 *
 * @param loader the version of Fabric Loader to pass for
 */
public record Plan(String minecraft, String loader, EnvType side, List<PlannedMod> mods) {
    /**
     * One mod's jar.
     *
     * @param mixin the version of Mixin whose ways it was made for
     * @param parent the mod that brought it inside its own jar, or null
     * @param location where it was in there, or null
     */
    public record PlannedMod(String jar, String mixin, String parent, String location) {
        /** The jar's path. */
        public Path path() {
            return Path.of(jar);
        }
    }

    /** Reads what the Rust side wrote. */
    static Plan read(Path file) throws IOException {
        return new Gson().fromJson(Files.readString(file), Plan.class);
    }
}
