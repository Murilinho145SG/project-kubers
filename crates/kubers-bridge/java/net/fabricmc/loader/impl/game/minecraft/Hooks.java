package net.fabricmc.loader.impl.game.minecraft;

import java.io.File;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.loader.api.FabricLoader;
import net.neoforged.neoforge.registries.GameData;

/**
 * What the game calls to start the client part of Fabric's mods. It goes by the name it has in
 * Fabric Loader, for mods wait for this very call to know that all others have started.
 */
public final class Hooks {
    private Hooks() {}

    public static void startClient(File gameFolder, Object game) {
        // Fabric closes the registries only after this, and NeoForge before the game is there.
        GameData.unfreezeData();
        FabricLoader.getInstance()
                .invokeEntrypoints("client", ClientModInitializer.class, ClientModInitializer::onInitializeClient);
        GameData.freezeData();
    }
}
