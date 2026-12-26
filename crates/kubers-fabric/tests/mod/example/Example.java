package example;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;

public class Example implements ModInitializer {
    @Override
    public void onInitialize() {
        FabricLoader loader = FabricLoader.getInstance();
        System.out.println("main folder=" + loader.getGameDir().getFileName());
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
