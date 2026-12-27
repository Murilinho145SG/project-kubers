package net.minecraft.client;

import java.util.concurrent.CompletableFuture;
import net.minecraft.client.multiplayer.MultiPlayerGameMode;
import net.minecraft.client.resources.model.ModelManager;
import net.minecraft.server.packs.resources.ResourceManager;
import net.minecraft.util.thread.BlockableEventLoop;
import net.minecraft.util.thread.ReentrantBlockableEventLoop;

public class Minecraft extends BlockableEventLoop<Runnable> {
    public static Minecraft getInstance() {
        return null;
    }

    public CompletableFuture<Void> reloadResourcePacks() {
        return null;
    }

    public MultiPlayerGameMode gameMode;

    public ResourceManager getResourceManager() {
        return null;
    }

    public ModelManager getModelManager() {
        return null;
    }
}
