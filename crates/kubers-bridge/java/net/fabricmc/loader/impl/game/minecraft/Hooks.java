package net.fabricmc.loader.impl.game.minecraft;

import java.io.File;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.loader.api.FabricLoader;

/**
 * What the game calls to start the client part of Fabric's mods. It goes by the name it has in
 * Fabric Loader, for mods wait for this very call to know that all others have started.
 */
public final class Hooks {
    private Hooks() {}

    public static void startClient(File gameFolder, Object game) {
        FabricLoader.getInstance()
                .invokeEntrypoints("client", ClientModInitializer.class, ClientModInitializer::onInitializeClient);
    }
}
