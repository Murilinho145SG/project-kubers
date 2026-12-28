package kubers.fabric;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.FileSystem;
import java.nio.file.FileSystems;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Optional;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.api.metadata.ModOrigin;
import net.fabricmc.loader.impl.ModContainerImpl;

/** A mod as others see it. The game, Java and the loader itself pass for mods too. */
public final class LoadedMod extends ModContainerImpl {
    private final Manifest manifest;
    private final List<Path> roots;
    private final ModOrigin origin;
    private final String mixin;
    private LoadedMod parent;
    private final List<ModContainer> children = new ArrayList<>();

    private LoadedMod(Manifest manifest, List<Path> roots, ModOrigin origin, String mixin) {
        this.manifest = manifest;
        this.roots = roots;
        this.origin = origin;
        this.mixin = mixin;
    }

    /** Opens a mod's jar, which stays open for as long as the game runs. */
    public static LoadedMod open(Plan.PlannedMod planned) {
        try {
            FileSystem jar = FileSystems.newFileSystem(planned.path());
            Path root = jar.getRootDirectories().iterator().next();
            Manifest manifest = Manifest.parse(Files.readString(root.resolve("fabric.mod.json")));
            return new LoadedMod(manifest, List.of(root), new Origin(planned), planned.mixin());
        } catch (IOException error) {
            throw new UncheckedIOException("cannot open " + planned.jar(), error);
        }
    }

    /** Something that is there without a jar of its own. */
    public static LoadedMod builtin(Manifest manifest, List<Path> roots) {
        return new LoadedMod(manifest, roots, new Origin(new Plan.PlannedMod(null, null, null, null)), null);
    }

    /** Notes that this mod came inside another. */
    public void cameWith(LoadedMod other) {
        parent = other;
        other.children.add(this);
    }

    /** The version of Mixin whose ways it was made for. */
    public String mixin() {
        return mixin;
    }

    /** Its identifier. */
    public String id() {
        return manifest.getId();
    }

    @Override
    public Manifest getMetadata() {
        return manifest;
    }

    @Override
    public List<Path> getRootPaths() {
        return roots;
    }

    @Override
    public ModOrigin getOrigin() {
        return origin;
    }

    @Override
    public Optional<ModContainer> getContainingMod() {
        return Optional.ofNullable(parent);
    }

    @Override
    public Collection<ModContainer> getContainedMods() {
        return Collections.unmodifiableList(children);
    }

    @Deprecated
    @Override
    public Path getRootPath() {
        return roots.getFirst();
    }

    @Deprecated
    @Override
    public Path getPath(String file) {
        return findPath(file).orElseGet(() -> roots.getFirst().resolve(file));
    }

    @Override
    public String toString() {
        return id() + " " + manifest.getVersion();
    }

    private record Origin(Plan.PlannedMod planned) implements ModOrigin {
        @Override
        public Kind getKind() {
            if (planned.parent() != null) {
                return Kind.NESTED;
            }
            return planned.jar() == null ? Kind.UNKNOWN : Kind.PATH;
        }

        @Override
        public List<Path> getPaths() {
            if (getKind() != Kind.PATH) {
                throw new UnsupportedOperationException("kind " + getKind().name() + " doesn't have paths");
            }
            return List.of(planned.path());
        }

        @Override
        public String getParentModId() {
            return nested(planned.parent());
        }

        @Override
        public String getParentSubLocation() {
            return nested(planned.location());
        }

        private String nested(String value) {
            if (getKind() != Kind.NESTED) {
                throw new UnsupportedOperationException("kind " + getKind().name() + " doesn't have a parent");
            }
            return value;
        }
    }
}
