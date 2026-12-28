package net.fabricmc.loader.api;

import java.nio.file.Path;
import java.util.Optional;
import net.fabricmc.loader.api.metadata.ModMetadata;
import net.fabricmc.loader.api.metadata.ModOrigin;

public interface ModContainer {
    ModOrigin getOrigin();

    ModMetadata getMetadata();

    Optional<Path> findPath(String file);
}
