package net.fabricmc.loader.impl.game.minecraft;

import java.io.File;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.api.DedicatedServerModInitializer;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.loader.impl.FabricLoaderImpl;

/**
 * What the game calls to start the mods. It goes by the name it has in Fabric Loader, for mods
 * wait for this very call to know that all others have started.
 */
public final class Hooks {
    private Hooks() {}

    /** Called by the game once it knows its folder, and before it has made anything of its own. */
    public static void startClient(File folder, Object game) {
        FabricLoaderImpl fabric = FabricLoaderImpl.INSTANCE;
        fabric.gameIs(game);
        fabric.invokeEntrypoints("main", ModInitializer.class, ModInitializer::onInitialize);
        fabric.invokeEntrypoints("client", ClientModInitializer.class, ClientModInitializer::onInitializeClient);
    }

    /** Called by a dedicated server before it reads its settings. There is no game to tell of yet. */
    public static void startServer() {
        FabricLoaderImpl fabric = FabricLoaderImpl.INSTANCE;
        fabric.invokeEntrypoints("main", ModInitializer.class, ModInitializer::onInitialize);
        fabric.invokeEntrypoints(
                "server", DedicatedServerModInitializer.class, DedicatedServerModInitializer::onInitializeServer);
    }
}
