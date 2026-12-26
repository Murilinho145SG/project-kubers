package net.neoforged.neoforgespi;

import java.nio.file.Path;

public interface ILaunchContext {
    Path gameDirectory();
    boolean addLocated(Path path);
}
