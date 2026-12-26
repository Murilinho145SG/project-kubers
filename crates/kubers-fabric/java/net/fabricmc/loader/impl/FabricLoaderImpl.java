package net.fabricmc.loader.impl;

import java.io.File;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.Set;
import java.util.function.Consumer;
import kubers.fabric.Entrypoints;
import kubers.fabric.LoadedMod;
import kubers.fabric.Manifest;
import kubers.fabric.OwnNames;
import kubers.fabric.Plan;
import kubers.fabric.SharedObjects;
import net.fabricmc.api.EnvType;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.MappingResolver;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.api.ObjectShare;
import net.fabricmc.loader.api.entrypoint.EntrypointContainer;

/**
 * The loader as mods see it.
 *
 * <p>Fabric's own API looks for it under this very name, which is why it does not sit with the rest
 * of kubers.
 */
public final class FabricLoaderImpl implements FabricLoader {
    /** What must not end up in a log or a report. */
    private static final Set<String> SECRETS =
            Set.of("--accessToken", "--clientId", "--profileProperties", "--proxyPass", "--proxyUser", "--username",
                    "--userProperties", "--uuid", "--xuid");

    /** The one there is, or null before {@link #start}. Fabric's API reads this field. */
    public static volatile FabricLoaderImpl INSTANCE;

    private final Plan plan;
    private final ClassLoader loader;
    private final String[] arguments;
    private final Path folder;
    private final List<LoadedMod> mods = new ArrayList<>();
    private final Map<String, LoadedMod> byId = new HashMap<>();
    private final ObjectShare shared = new SharedObjects();
    private final MappingResolver names = new OwnNames();
    private Entrypoints entrypoints;
    private volatile Object game;

    private FabricLoaderImpl(Plan plan, ClassLoader loader, String[] arguments) {
        this.plan = plan;
        this.loader = loader;
        this.arguments = arguments;
        this.folder = Path.of(option("--gameDir").orElse(".")).toAbsolutePath().normalize();
    }

    /** Opens the mods. They can be asked about from then on, but are not started yet. */
    public static FabricLoaderImpl start(Plan plan, ClassLoader loader, String[] arguments) {
        FabricLoaderImpl fabric = new FabricLoaderImpl(plan, loader, arguments);
        INSTANCE = fabric;
        fabric.open();
        // Languages may ask the loader about the mods, so it has to be there first.
        fabric.entrypoints = new Entrypoints(fabric.mods, loader);
        return fabric;
    }

    private void open() {
        add(LoadedMod.builtin(Manifest.builtin("minecraft", "Minecraft", plan.minecraft()), gameRoots()));
        String java = System.getProperty("java.specification.version");
        add(LoadedMod.builtin(
                Manifest.builtin("java", System.getProperty("java.vm.name"), java),
                List.of(Path.of(System.getProperty("java.home")))));
        add(LoadedMod.builtin(Manifest.builtin("fabricloader", "Fabric Loader", plan.loader()), List.of()));

        // In parallel, for most of the time goes to opening files.
        List<LoadedMod> opened =
                plan.mods().parallelStream().map(LoadedMod::open).toList();
        opened.forEach(this::add);
        for (int i = 0; i < opened.size(); i++) {
            LoadedMod parent = byId.get(plan.mods().get(i).parent());
            if (parent != null) {
                opened.get(i).cameWith(parent);
            }
        }
    }

    private void add(LoadedMod mod) {
        mods.add(mod);
        byId.put(mod.id(), mod);
        mod.getMetadata().getProvides().forEach(id -> byId.putIfAbsent(id, mod));
    }

    private List<Path> gameRoots() {
        try {
            java.net.URL version = loader.getResource("version.json");
            if (version != null && version.openConnection() instanceof java.net.JarURLConnection inJar) {
                Path jar = Path.of(inJar.getJarFileURL().toURI());
                return List.of(java.nio.file.FileSystems.newFileSystem(jar)
                        .getRootDirectories()
                        .iterator()
                        .next());
            }
            return List.of();
        } catch (IOException | java.net.URISyntaxException error) {
            throw new IllegalStateException("cannot open the game's jar", error);
        }
    }

    /** All mods, those that only pass for one included. */
    public List<LoadedMod> mods() {
        return Collections.unmodifiableList(mods);
    }

    /** What the mods' classes come from. */
    public ClassLoader loader() {
        return loader;
    }

    /** Notes the game's main object, for the mods that ask for it. */
    public void gameIs(Object game) {
        this.game = game;
    }

    private Optional<String> option(String name) {
        for (int i = 0; i + 1 < arguments.length; i++) {
            if (arguments[i].equals(name)) {
                return Optional.of(arguments[i + 1]);
            }
        }
        return Optional.empty();
    }

    @Override
    public <T> List<T> getEntrypoints(String key, Class<T> type) {
        return entrypoints.of(key, type).stream()
                .map(EntrypointContainer::getEntrypoint)
                .toList();
    }

    @Override
    public <T> List<EntrypointContainer<T>> getEntrypointContainers(String key, Class<T> type) {
        return entrypoints.of(key, type);
    }

    @Override
    public <T> void invokeEntrypoints(String key, Class<T> type, Consumer<? super T> invoker) {
        // All get their turn, so that every mod that fails is known at once.
        RuntimeException failure = null;
        for (EntrypointContainer<T> each : entrypoints.of(key, type)) {
            try {
                invoker.accept(each.getEntrypoint());
            } catch (Throwable error) {
                // Worded as Fabric does: it is what tools look for in a crash report.
                RuntimeException named = new RuntimeException(
                        String.format(
                                "Could not execute entrypoint stage '%s' due to errors, provided by '%s' at '%s'!",
                                key, each.getProvider().getMetadata().getId(), each.getDefinition()),
                        error);
                if (failure == null) {
                    failure = named;
                } else {
                    failure.addSuppressed(named);
                }
            }
        }
        if (failure != null) {
            throw failure;
        }
    }

    @Override
    public ObjectShare getObjectShare() {
        return shared;
    }

    @Override
    public MappingResolver getMappingResolver() {
        return names;
    }

    @Override
    public Optional<ModContainer> getModContainer(String id) {
        return Optional.ofNullable(byId.get(id));
    }

    @Override
    public Collection<ModContainer> getAllMods() {
        return Collections.unmodifiableList(mods);
    }

    @Override
    public boolean isModLoaded(String id) {
        return byId.containsKey(id);
    }

    @Override
    public boolean isDevelopmentEnvironment() {
        return false;
    }

    @Override
    public EnvType getEnvironmentType() {
        return plan.side();
    }

    @Override
    public String getRawGameVersion() {
        return plan.minecraft();
    }

    @Deprecated
    @Override
    public Object getGameInstance() {
        return game;
    }

    @Override
    public Path getGameDir() {
        return folder;
    }

    @Deprecated
    @Override
    public File getGameDirectory() {
        return folder.toFile();
    }

    @Override
    public Path getConfigDir() {
        Path config = folder.resolve("config");
        try {
            // One that is a link to a folder is fine, but creating it over would fail.
            if (!Files.exists(config)) {
                Files.createDirectories(config);
            }
        } catch (IOException error) {
            throw new UncheckedIOException("Creating config directory", error);
        }
        return config;
    }

    @Deprecated
    @Override
    public File getConfigDirectory() {
        return getConfigDir().toFile();
    }

    @Override
    public String[] getLaunchArguments(boolean sanitize) {
        List<String> given = new ArrayList<>();
        for (int i = 0; i < arguments.length; i++) {
            if (sanitize && SECRETS.contains(arguments[i])) {
                i++;
            } else {
                given.add(arguments[i]);
            }
        }
        return given.toArray(String[]::new);
    }
}
