package kubers.fabric.mixin;

import java.lang.reflect.Method;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import kubers.fabric.ClassChange;
import kubers.fabric.GameClassLoader;
import kubers.fabric.LoadedMod;
import net.fabricmc.api.EnvType;
import net.fabricmc.loader.api.Version;
import net.fabricmc.loader.api.VersionParsingException;
import net.fabricmc.loader.api.metadata.ModDependency;
import net.fabricmc.loader.api.metadata.version.VersionInterval;
import org.spongepowered.asm.launch.MixinBootstrap;
import org.spongepowered.asm.mixin.FabricUtil;
import org.spongepowered.asm.mixin.MixinEnvironment;
import org.spongepowered.asm.mixin.Mixins;
import org.spongepowered.asm.mixin.extensibility.IMixinConfig;
import org.spongepowered.asm.mixin.transformer.Config;
import org.spongepowered.asm.mixin.transformer.IMixinTransformer;

/** Gets Mixin going, which lets mods change the game's code. */
public final class MixinSetup {
    /**
     * Mixin has changed its ways over time, and goes on with the old ones for mods made back then.
     * How old a mod is shows in the Fabric Loader it asks for.
     */
    private static final Map<String, Integer> WAYS_SINCE = Map.of(
            "0.12.0-", FabricUtil.COMPATIBILITY_0_10_0,
            "0.16.0", FabricUtil.COMPATIBILITY_0_14_0,
            "0.17.3", FabricUtil.COMPATIBILITY_0_16_5,
            "0.18.4", FabricUtil.COMPATIBILITY_0_17_0,
            "0.19.0", FabricUtil.COMPATIBILITY_0_17_1,
            "0.19.4", FabricUtil.COMPATIBILITY_0_17_4,
            "0.20.0", FabricUtil.COMPATIBILITY_0_17_5);

    private MixinSetup() {}

    /** Reads the mods' mixins, and gives what applies them to a class. */
    public static ClassChange start(GameClassLoader loader, EnvType side, List<LoadedMod> mods) {
        MixinService.start(loader, side);
        System.setProperty("mixin.bootstrapService", MixinServiceBootstrap.class.getName());
        System.setProperty("mixin.service", MixinService.class.getName());
        MixinBootstrap.init();

        Map<String, LoadedMod> owners = new HashMap<>();
        for (LoadedMod mod : mods) {
            for (String config : mod.getMetadata().mixinConfigs(side)) {
                LoadedMod other = owners.putIfAbsent(config, mod);
                if (other != null) {
                    throw new IllegalStateException(String.format(
                            "Non-unique Mixin config name %s used by the mods %s and %s",
                            config, other.id(), mod.id()));
                }
                try {
                    Mixins.addConfiguration(config);
                } catch (RuntimeException | LinkageError error) {
                    throw new IllegalStateException(
                            String.format("Error parsing or using Mixin config %s for mod %s", config, mod.id()),
                            error);
                }
            }
        }
        for (Config each : Mixins.getConfigs()) {
            LoadedMod mod = owners.get(each.getName());
            if (mod != null) {
                // Shows up in the names of the methods Mixin adds, and so in crash reports.
                IMixinConfig config = each.getConfig();
                config.decorate(FabricUtil.KEY_MOD_ID, mod.id());
                config.decorate(FabricUtil.KEY_COMPATIBILITY, waysOf(mod));
            }
        }

        goTo(MixinEnvironment.Phase.INIT);
        goTo(MixinEnvironment.Phase.DEFAULT);
        IMixinTransformer transformer = MixinService.transformer();
        return (name, bytes) -> {
            try {
                return transformer.transformClassBytes(name, name, bytes);
            } catch (RuntimeException | LinkageError error) {
                throw new IllegalStateException("Mixin transformation of " + name + " failed", error);
            }
        };
    }

    private static int waysOf(LoadedMod mod) {
        List<VersionInterval> loaders = List.of(VersionInterval.INFINITE);
        for (ModDependency named : mod.getMetadata().getDependencies()) {
            if (named.getModId().equals("fabricloader") || named.getModId().equals("fabric-loader")) {
                if (named.getKind() == ModDependency.Kind.DEPENDS) {
                    loaders = VersionInterval.and(loaders, named.getVersionIntervals());
                } else if (named.getKind() == ModDependency.Kind.BREAKS) {
                    loaders = VersionInterval.and(loaders, VersionInterval.not(named.getVersionIntervals()));
                }
            }
        }
        Version oldest = loaders.isEmpty() ? null : loaders.getFirst().getMin();
        if (oldest == null) {
            return FabricUtil.COMPATIBILITY_0_9_2;
        }
        TreeMap<Version, Integer> since = new TreeMap<>();
        WAYS_SINCE.forEach((version, ways) -> since.put(parse(version), ways));
        Map.Entry<Version, Integer> ways = since.floorEntry(oldest);
        return ways == null ? FabricUtil.COMPATIBILITY_0_9_2 : ways.getValue();
    }

    private static Version parse(String version) {
        try {
            return Version.parse(version);
        } catch (VersionParsingException error) {
            throw new IllegalArgumentException(error);
        }
    }

    /** Mixin leaves this to the loader, but not in its public API. */
    private static void goTo(MixinEnvironment.Phase phase) {
        try {
            Method go = MixinEnvironment.class.getDeclaredMethod("gotoPhase", MixinEnvironment.Phase.class);
            go.setAccessible(true);
            go.invoke(null, phase);
        } catch (ReflectiveOperationException error) {
            throw new IllegalStateException(error);
        }
    }
}
