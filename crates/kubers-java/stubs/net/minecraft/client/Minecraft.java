package net.minecraft.client;

import java.util.concurrent.CompletableFuture;
import net.minecraft.util.thread.BlockableEventLoop;

public class Minecraft extends BlockableEventLoop<Runnable> {
    public static Minecraft getInstance() {
        return null;
    }

    public CompletableFuture<Void> reloadResourcePacks() {
        return null;
    }
}
