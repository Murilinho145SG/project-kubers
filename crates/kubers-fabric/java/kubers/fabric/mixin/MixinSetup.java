package kubers.fabric.mixin;

import java.lang.reflect.Method;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import kubers.fabric.ClassChange;
import kubers.fabric.GameClassLoader;
import kubers.fabric.LoadedMod;
import net.fabricmc.api.EnvType;
import org.spongepowered.asm.launch.MixinBootstrap;
import org.spongepowered.asm.mixin.FabricUtil;
import org.spongepowered.asm.mixin.MixinEnvironment;
import org.spongepowered.asm.mixin.Mixins;
import org.spongepowered.asm.mixin.extensibility.IMixinConfig;
import org.spongepowered.asm.mixin.transformer.Config;
import org.spongepowered.asm.mixin.transformer.IMixinTransformer;

/** Gets Mixin going, which lets mods change the game's code. */
public final class MixinSetup {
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

    /** Mixin counts its versions so: 0.17.5 is 17005. */
    private static int waysOf(LoadedMod mod) {
        int number = 0;
        for (String part : mod.mixin().split("\\.")) {
            number = number * 1000 + Integer.parseInt(part);
        }
        return number;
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
