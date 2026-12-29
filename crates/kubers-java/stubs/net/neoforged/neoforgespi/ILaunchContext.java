package net.neoforged.neoforgespi;

import java.nio.file.Path;
import net.neoforged.api.distmarker.Dist;

public interface ILaunchContext {
    Path gameDirectory();
    boolean addLocated(Path path);

    Dist getRequiredDistribution();
}
