package example;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import net.fabricmc.loader.api.ModContainer;
import net.fabricmc.loader.impl.ModContainerImpl;
import net.minecraft.client.Minecraft;
import org.apache.logging.log4j.LogManager;

public class Example implements ModInitializer {
    @Override
    public void onInitialize() {
        FabricLoader loader = FabricLoader.getInstance();
        System.out.println("main folder=" + loader.getGameDir().getFileName());
        // Otherwise it could not use classes that mods extend it with.
        System.out.println("log is among the mods: "
                + (LogManager.class.getClassLoader() == Example.class.getClassLoader()));
        // Fabric Loader's own classes, which some mods use.
        for (ModContainer mod : loader.getAllMods()) {
            if (mod instanceof ModContainerImpl known && known.getMetadata().getId().equals("inner")) {
                System.out.println("inner is known by Fabric's class");
            }
        }
        loader.getModContainer("inner").ifPresent(inner -> System.out.println("inner "
                + inner.getMetadata().getVersion() + " in "
                + inner.getContainingMod().orElseThrow().getMetadata().getId() + " says "
                + inner.findPath("words.txt").isPresent()));
    }

    /** Named by the manifest as a method, not a class. */
    public static void client() throws ReflectiveOperationException {
        Minecraft game = (Minecraft) FabricLoader.getInstance().getGameInstance();
        // Only finds it when it is public.
        System.out.println("client secret=" + Minecraft.class.getMethod("secret").invoke(game));
    }

    public static void broken() {
        throw new IllegalStateException("on purpose");
    }
}
