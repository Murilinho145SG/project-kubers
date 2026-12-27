package net.minecraft.server.packs;

import java.nio.file.Path;
import net.minecraft.server.packs.repository.Pack;

public class PathPackResources {
    public static class PathResourcesSupplier implements Pack.ResourcesSupplier {
        public PathResourcesSupplier(Path folder) {}
    }
}
